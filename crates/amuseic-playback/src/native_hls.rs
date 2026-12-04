use crate::eac3::{Eac3Decoder, extract_fmp4_audio_samples};
use crate::eq::{EqAudioProcessor, MuseicEqConfig, SharedEqEngine};
use crate::fairplay::{FairPlayCdmManager, FairPlayKeyProvider};
use crate::hls::{
    HlsFallbackStream, HlsStreamEncryption, PreparedAudioStream, PreparedSegment,
    ResolvedVideoPlayback, fetch_and_decrypt_hls_segment, fetch_playable_audio_with_cdm,
    fetch_playable_video_with_cdm,
    inspect_fmp4_segment, prepare_audio_stream_with_cdm, refresh_live_hls_segments,
};
use crate::resampler::StereoResampler;
use crate::sing::{DEMUCS_SAMPLE_RATE, DEMUCS_SEGMENT_SAMPLES, SharedSingEngine, SingModeEngine};
use crate::traits::{
    AudioFormat, BackendState, BoxFuture, CrossfadeConfig, CrossfadeCurve, CrossfadeMode,
    CrossfadePlan, LoadSource,
    MediaMetadata, PlaybackBackend, PlaybackError, PlaybackEvent,
};
use crate::widevine_cdm::WidevineCdmManager;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use reqwest::Client;
use std::collections::{HashMap, VecDeque};
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{
    CODEC_TYPE_AAC, CODEC_TYPE_ALAC, CODEC_TYPE_FLAC, CODEC_TYPE_MP3, DecoderOptions,
};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct DecodedAudioSummary {
    pub sample_rate: u32,
    pub channels: usize,
    pub decoded_frames: u64,
    pub duration_ms: u64,
    pub format: AudioFormat,
}

pub fn decode_audio_bytes(bytes: &[u8]) -> Result<DecodedAudioSummary, PlaybackError> {
    decode_audio_bytes_internal(bytes, false)
}

fn decode_audio_bytes_internal(
    bytes: &[u8],
    quick_probe: bool,
) -> Result<DecodedAudioSummary, PlaybackError> {
    if let Ok(info) = inspect_fmp4_segment(bytes) {
        if info.is_drm_encrypted {
            return Err(PlaybackError::DrmRequired(format!(
                "fMP4 fragment has encrypted samples (sample_count={})",
                info.sample_count
            )));
        }
        if info.is_fragment && !info.has_init {
            return Err(PlaybackError::Decode(
                "fMP4 media fragment lacks ftyp/moov initialization segment".into(),
            ));
        }
    }

    let cursor = Cursor::new(bytes.to_vec());
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
    let probed_res = symphonia::default::get_probe().format(
        &Hint::new(),
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    );

    let mut probed = match probed_res {
        Ok(p) => p,
        Err(e) => return decode_eac3_summary(bytes, quick_probe, &format!("symphonia probe: {e}")),
    };

    let Some(track) = probed.format.default_track() else {
        return decode_eac3_summary(bytes, quick_probe, "symphonia: no default track");
    };
    let track_id = track.id;
    let mut params = track.codec_params.clone();
    if params.codec == CODEC_TYPE_ALAC {
        if let Some(cfg) = crate::alac::extract_alac_config_from_init(bytes) {
            params.sample_rate = Some(cfg.sample_rate);
        }
    }
    let sample_rate = params.sample_rate.unwrap_or(44_100);
    let channels = params.channels.map(|c| c.count()).unwrap_or(2).max(1);
    let format = codec_to_audio_format(params.codec);
    let est_duration_ms = params
        .n_frames
        .map(|n| (n * 1000) / u64::from(sample_rate.max(1)))
        .unwrap_or(0);

    let mut decoder =
        match symphonia::default::get_codecs().make(&params, &DecoderOptions::default()) {
            Ok(d) => d,
            Err(e) => {
                return decode_eac3_summary(
                    bytes,
                    quick_probe,
                    &format!("symphonia codec {:?}: {e}", params.codec),
                );
            }
        };

    let mut decoded_frames = 0u64;
    let mut packets_decoded = 0u32;
    loop {
        let packet = match probed.format.next_packet() {
            Ok(pkt) => pkt,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        if let Ok(decoded) = decoder.decode(&packet) {
            decoded_frames += decoded.frames() as u64;
            packets_decoded += 1;
            if quick_probe && est_duration_ms > 0 && packets_decoded >= 4 {
                break;
            }
        }
    }

    let actual_duration_ms = if quick_probe && est_duration_ms > 0 {
        est_duration_ms
    } else if decoded_frames > 0 {
        (decoded_frames * 1000) / u64::from(sample_rate.max(1))
    } else {
        est_duration_ms
    };

    Ok(DecodedAudioSummary {
        sample_rate,
        channels,
        decoded_frames,
        duration_ms: actual_duration_ms,
        format,
    })
}

fn decode_eac3_summary(
    bytes: &[u8],
    quick_probe: bool,
    symphonia_err: &str,
) -> Result<DecodedAudioSummary, PlaybackError> {
    let mut dec = Eac3Decoder::new();
    let mut sample_rate = 48_000u32;
    let mut decoded_frames = 0u64;
    if let Ok(samples) = extract_fmp4_audio_samples(bytes) {
        let limit = if quick_probe { 2 } else { samples.len() };
        for s in samples.into_iter().take(limit) {
            if let Ok(frame) = dec.decode_sample(&s) {
                sample_rate = frame.sample_rate;
                decoded_frames += (frame.samples.len() / 2) as u64;
            }
        }
    } else if let Ok(frame) = dec.decode_sample(bytes) {
        sample_rate = frame.sample_rate;
        decoded_frames = (frame.samples.len() / 2) as u64;
    }
    if decoded_frames == 0 {
        return Err(PlaybackError::Decode(format!(
            "{symphonia_err}; E-AC-3 fallback also found no decodable frames"
        )));
    }
    Ok(DecodedAudioSummary {
        sample_rate,
        channels: 2,
        decoded_frames,
        duration_ms: (decoded_frames * 1000) / u64::from(sample_rate.max(1)),
        format: AudioFormat::Ec3,
    })
}

fn codec_to_audio_format(codec: symphonia::core::codecs::CodecType) -> AudioFormat {
    match codec {
        CODEC_TYPE_AAC => AudioFormat::Aac,
        CODEC_TYPE_ALAC => AudioFormat::Alac,
        CODEC_TYPE_FLAC => AudioFormat::Flac,
        CODEC_TYPE_MP3 => AudioFormat::Mp3,
        _ => AudioFormat::Pcm,
    }
}

fn state_to_u8(s: BackendState) -> u8 {
    match s {
        BackendState::Idle => 0,
        BackendState::Loading => 1,
        BackendState::Ready => 2,
        BackendState::Playing => 3,
        BackendState::Paused => 4,
        BackendState::Stopped => 5,
        BackendState::Ended => 6,
        BackendState::Error => 7,
    }
}

fn u8_to_state(v: u8) -> BackendState {
    match v {
        1 => BackendState::Loading,
        2 => BackendState::Ready,
        3 => BackendState::Playing,
        4 => BackendState::Paused,
        5 => BackendState::Stopped,
        6 => BackendState::Ended,
        7 => BackendState::Error,
        _ => BackendState::Idle,
    }
}

struct SegmentedFallbackState {
    init_plain: Arc<Vec<u8>>,
    segments: Vec<PreparedSegment>,
    encryption: Option<HlsStreamEncryption>,
    format: AudioFormat,
    cache: Mutex<HashMap<usize, Arc<Vec<u8>>>>,
}

struct FetchedHlsSegment {
    init_plain: Arc<Vec<u8>>,
    seg_bytes: Arc<Vec<u8>>,
    use_fallback: bool,
    seg_idx: usize,
    intra_seek_ms: u64,
    exact_skip_src_frames: Option<u64>,
}

struct SegmentedStreamState {
    http: Client,
    init_plain: Arc<Vec<u8>>,
    segments: Mutex<Vec<PreparedSegment>>,
    encryption: Option<HlsStreamEncryption>,
    bearer_token: Option<String>,
    user_token: Option<String>,
    media_playlist_url: String,
    is_live: AtomicBool,
    cache: Mutex<HashMap<usize, Arc<Vec<u8>>>>,
    fallback: Option<SegmentedFallbackState>,
    drm_cutoff_ms: AtomicU64,
}

fn segment_index_for_slice(segs: &[PreparedSegment], target_ms: u64) -> (usize, u64) {
    if segs.is_empty() {
        return (0, 0);
    }
    for (idx, seg) in segs.iter().enumerate() {
        let end_ms = seg.start_ms.saturating_add(seg.duration_ms);
        if target_ms < end_ms || idx + 1 == segs.len() {
            return (idx, target_ms.saturating_sub(seg.start_ms));
        }
    }
    (0, 0)
}

impl SegmentedStreamState {
    #[allow(clippy::too_many_arguments)]
    fn new(
        http: Client,
        init_plain: Vec<u8>,
        segments: Vec<PreparedSegment>,
        encryption: Option<HlsStreamEncryption>,
        bearer_token: Option<String>,
        user_token: Option<String>,
        media_playlist_url: String,
        is_live: bool,
        prefetched_seg0: Option<Vec<u8>>,
        fallback: Option<Box<HlsFallbackStream>>,
    ) -> Arc<Self> {
        let mut init_cache = HashMap::new();
        if let Some(seg0) = prefetched_seg0 {
            init_cache.insert(0, Arc::new(seg0));
        }
        let fb_state = fallback.map(|fb| SegmentedFallbackState {
            init_plain: Arc::new(fb.init_plain),
            segments: fb.segments,
            encryption: fb.encryption,
            format: fb.format,
            cache: Mutex::new(HashMap::new()),
        });
        Arc::new(Self {
            http,
            init_plain: Arc::new(init_plain),
            segments: Mutex::new(segments),
            encryption,
            bearer_token,
            user_token,
            media_playlist_url,
            is_live: AtomicBool::new(is_live),
            cache: Mutex::new(init_cache),
            fallback: fb_state,
            drm_cutoff_ms: AtomicU64::new(u64::MAX),
        })
    }

    fn active_segment_count(&self, use_fallback: bool) -> usize {
        if use_fallback {
            self.fallback.as_ref().map(|f| f.segments.len()).unwrap_or(0)
        } else {
            self.segment_count()
        }
    }

    fn segment_count(&self) -> usize {
        self.segments.lock().map(|s| s.len()).unwrap_or(0)
    }

    fn segment_index_for_cursor(&self, target_ms: u64) -> (bool, usize, u64) {
        if let Some(ref fb) = self.fallback {
            let cutoff = self.drm_cutoff_ms.load(Ordering::Relaxed);
            if target_ms >= cutoff {
                let (idx, intra) = segment_index_for_slice(&fb.segments, target_ms);
                return (true, idx, intra);
            }
        }
        let (idx, intra) = self.segment_index_for_ms(target_ms);
        (false, idx, intra)
    }

    fn segment_index_for_ms(&self, target_ms: u64) -> (usize, u64) {
        let Ok(segs) = self.segments.lock() else {
            return (0, 0);
        };
        segment_index_for_slice(&segs, target_ms)
    }

    async fn refresh_live_segments(&self) -> Result<usize, PlaybackError> {
        if !self.is_live.load(Ordering::Relaxed) || self.media_playlist_url.is_empty() {
            return Ok(0);
        }
        let next_start_ms = self
            .segments
            .lock()
            .ok()
            .and_then(|s| s.last().map(|l| l.start_ms.saturating_add(l.duration_ms)))
            .unwrap_or(0);
        let (latest, still_live) = refresh_live_hls_segments(
            &self.http,
            &self.media_playlist_url,
            next_start_ms,
            self.bearer_token.as_deref(),
            self.user_token.as_deref(),
        )
        .await?;
        self.is_live.store(still_live, Ordering::Relaxed);
        let mut added = 0usize;
        if let Ok(mut segs) = self.segments.lock() {
            for cand in latest {
                let already_present = segs.iter().rev().take(32).any(|existing| {
                    existing.uri == cand.uri && existing.byterange == cand.byterange
                });
                if !already_present {
                    segs.push(cand);
                    added += 1;
                }
            }
        }
        Ok(added)
    }

    async fn get_segment(&self, idx: usize) -> Result<Arc<Vec<u8>>, PlaybackError> {
        if let Ok(cache) = self.cache.lock() {
            if let Some(hit) = cache.get(&idx) {
                return Ok(Arc::clone(hit));
            }
        }
        let seg = self
            .segments
            .lock()
            .ok()
            .and_then(|s| s.get(idx).cloned())
            .ok_or_else(|| PlaybackError::Io(format!("segment index {idx} out of bounds")))?;
        let decrypted = fetch_and_decrypt_hls_segment(
            &self.http,
            &seg,
            self.encryption.as_ref(),
            self.bearer_token.as_deref(),
            self.user_token.as_deref(),
        )
        .await?;
        let arc = Arc::new(decrypted);
        if let Ok(mut cache) = self.cache.lock() {
            if cache.len() >= 24 {
                if let Some(&evict_key) = cache.keys().min() {
                    if evict_key != idx {
                        cache.remove(&evict_key);
                    }
                }
            }
            cache.insert(idx, Arc::clone(&arc));
        }
        Ok(arc)
    }

    async fn get_fallback_segment(
        &self,
        fb: &SegmentedFallbackState,
        idx: usize,
    ) -> Result<Arc<Vec<u8>>, PlaybackError> {
        if let Ok(cache) = fb.cache.lock() {
            if let Some(hit) = cache.get(&idx) {
                return Ok(Arc::clone(hit));
            }
        }
        let seg = fb
            .segments
            .get(idx)
            .ok_or_else(|| PlaybackError::Io(format!("fallback segment index {idx} out of bounds")))?;
        let decrypted = fetch_and_decrypt_hls_segment(
            &self.http,
            seg,
            fb.encryption.as_ref(),
            self.bearer_token.as_deref(),
            self.user_token.as_deref(),
        )
        .await?;
        let arc = Arc::new(decrypted);
        if let Ok(mut cache) = fb.cache.lock() {
            if cache.len() >= 24 {
                if let Some(&evict_key) = cache.keys().min() {
                    if evict_key != idx {
                        cache.remove(&evict_key);
                    }
                }
            }
            cache.insert(idx, Arc::clone(&arc));
        }
        Ok(arc)
    }

    async fn get_fallback_segment_by_idx(&self, idx: usize) -> Result<Arc<Vec<u8>>, PlaybackError> {
        let fb = self
            .fallback
            .as_ref()
            .ok_or_else(|| PlaybackError::Io("missing HLS fallback stream".into()))?;
        self.get_fallback_segment(fb, idx).await
    }

    async fn get_segment_with_fallback(
        &self,
        use_fallback: bool,
        idx: usize,
        intra_seek_ms: u64,
        exact_pos_us: Option<u64>,
    ) -> Result<FetchedHlsSegment, PlaybackError> {
        if use_fallback {
            let fb = self
                .fallback
                .as_ref()
                .ok_or_else(|| PlaybackError::Io("missing HLS fallback stream".into()))?;
            let seg_bytes = self.get_fallback_segment(fb, idx).await?;
            return Ok(FetchedHlsSegment {
                init_plain: Arc::clone(&fb.init_plain),
                seg_bytes,
                use_fallback: true,
                seg_idx: idx,
                intra_seek_ms,
                exact_skip_src_frames: None,
            });
        }

        match self.get_segment(idx).await {
            Ok(seg_bytes) => Ok(FetchedHlsSegment {
                init_plain: Arc::clone(&self.init_plain),
                seg_bytes,
                use_fallback: false,
                seg_idx: idx,
                intra_seek_ms,
                exact_skip_src_frames: None,
            }),
            Err(PlaybackError::DrmRequired(_)) if self.fallback.is_some() => {
                let fb = self.fallback.as_ref().unwrap();
                let seg_start_ms = self
                    .segments
                    .lock()
                    .ok()
                    .and_then(|s| s.get(idx).map(|x| x.start_ms))
                    .unwrap_or(0);
                let prev_cutoff = self.drm_cutoff_ms.fetch_min(seg_start_ms, Ordering::Relaxed);
                if prev_cutoff == u64::MAX {
                    eprintln!(
                        "[amuseic-drm] ALAC DRM reached at {}ms (seg {}); continuing on {:?}",
                        seg_start_ms, idx, fb.format
                    );
                }
                let switch_ms = if intra_seek_ms == 0 {
                    exact_pos_us
                        .map(|us| us / 1000)
                        .unwrap_or(seg_start_ms)
                } else {
                    seg_start_ms.saturating_add(intra_seek_ms)
                };
                let (mut fb_idx, fb_intra_ms) = segment_index_for_slice(&fb.segments, switch_ms);
                let mut seg_bytes = self.get_fallback_segment(fb, fb_idx).await?;
                let mut exact_skip_src_frames = None;
                if let Some(pos_us) = exact_pos_us.filter(|_| intra_seek_ms == 0) {
                    if let Some((timescale, elst_media_time, mut seg_tfdt)) =
                        crate::cenc::extract_fmp4_timing(&fb.init_plain, &seg_bytes)
                    {
                        let target_media_samples =
                            ((u128::from(pos_us) * u128::from(timescale)) / 1_000_000) as u64
                                + elst_media_time;
                        if target_media_samples < seg_tfdt && fb_idx > 0 {
                            fb_idx -= 1;
                            seg_bytes = self.get_fallback_segment(fb, fb_idx).await?;
                            if let Some((_, _, prev_tfdt)) =
                                crate::cenc::extract_fmp4_timing(&fb.init_plain, &seg_bytes)
                            {
                                seg_tfdt = prev_tfdt;
                            }
                        }
                        exact_skip_src_frames =
                            Some(target_media_samples.saturating_sub(seg_tfdt));
                    }
                }
                Ok(FetchedHlsSegment {
                    init_plain: Arc::clone(&fb.init_plain),
                    seg_bytes,
                    use_fallback: true,
                    seg_idx: fb_idx,
                    intra_seek_ms: fb_intra_ms,
                    exact_skip_src_frames,
                })
            }
            Err(err) => Err(err),
        }
    }

    async fn prefetch_segment(&self, use_fallback: bool, idx: usize) {
        if use_fallback {
            if let Some(ref fb) = self.fallback {
                let _ = self.get_fallback_segment(fb, idx).await;
            }
        } else {
            let seg_start_ms = self
                .segments
                .lock()
                .ok()
                .and_then(|s| s.get(idx).map(|seg| seg.start_ms));
            let Some(start_ms) = seg_start_ms else {
                return;
            };
            if start_ms >= self.drm_cutoff_ms.load(Ordering::Relaxed) {
                if let Some(ref fb) = self.fallback {
                    let (fb_idx, _) = segment_index_for_slice(&fb.segments, start_ms);
                    if fb_idx > 0 {
                        let _ = self.get_fallback_segment(fb, fb_idx - 1).await;
                    }
                    let _ = self.get_fallback_segment(fb, fb_idx).await;
                }
                return;
            }
            if let Err(PlaybackError::DrmRequired(_)) = self.get_segment(idx).await {
                if let Some(ref fb) = self.fallback {
                    self.drm_cutoff_ms.fetch_min(start_ms, Ordering::Relaxed);
                    let (fb_idx, _) = segment_index_for_slice(&fb.segments, start_ms);
                    if fb_idx > 0 {
                        let _ = self.get_fallback_segment(fb, fb_idx - 1).await;
                    }
                    let _ = self.get_fallback_segment(fb, fb_idx).await;
                    if fb_idx + 1 < fb.segments.len() {
                        let _ = self.get_fallback_segment(fb, fb_idx + 1).await;
                    }
                }
            }
        }
    }
}

impl crate::cast::CastHlsSource for SegmentedStreamState {
    fn init_plain(&self) -> Arc<Vec<u8>> {
        Arc::clone(&self.init_plain)
    }

    fn segment_durations_ms(&self) -> Vec<u64> {
        self.segments
            .lock()
            .map(|segs| segs.iter().map(|s| s.duration_ms).collect())
            .unwrap_or_default()
    }

    fn is_live(&self) -> bool {
        self.is_live.load(Ordering::Relaxed)
    }

    fn fetch_segment(&self, idx: usize) -> crate::cast::audio_server::BoxSegmentFuture<'_> {
        Box::pin(async move { self.get_segment(idx).await.ok() })
    }
}

#[derive(Clone)]
enum ActiveDecodeSource {
    Progressive(Arc<Vec<u8>>),
    Segmented(Arc<SegmentedStreamState>),
    LiveIcy {
        url: String,
        content_type: String,
        http: Client,
    },
}

const SING_OVERLAP_FRAMES: usize = (DEMUCS_SAMPLE_RATE as usize) / 2;
const SING_MAX_QUEUE_SAMPLES: usize = DEMUCS_SEGMENT_SAMPLES * 2 * 4;
const RING_CAPACITY_FRAMES: usize = 1_048_576;
const RING_PUSH_BATCH_FRAMES: usize = 2048;

#[derive(Clone, Copy, Default)]
struct StereoFrame {
    inst_l: f32,
    inst_r: f32,
    voc_l: f32,
    voc_r: f32,
}

#[repr(align(64))]
struct CachePadded<T>(T);

struct SpscFrameRing {
    buf: Box<[std::cell::UnsafeCell<StereoFrame>]>,
    mask: usize,
    read_pos: CachePadded<AtomicUsize>,
    write_pos: CachePadded<AtomicUsize>,
    flush_epoch: AtomicU64,
    flush_target: AtomicUsize,
    producer_lock: Mutex<()>,
}

unsafe impl Send for SpscFrameRing {}
unsafe impl Sync for SpscFrameRing {}

impl SpscFrameRing {
    fn with_capacity(min_frames: usize) -> Self {
        let cap = min_frames.max(4096).next_power_of_two();
        let mut v = Vec::with_capacity(cap);
        for _ in 0..cap {
            v.push(std::cell::UnsafeCell::new(StereoFrame::default()));
        }
        Self {
            buf: v.into_boxed_slice(),
            mask: cap - 1,
            read_pos: CachePadded(AtomicUsize::new(0)),
            write_pos: CachePadded(AtomicUsize::new(0)),
            flush_epoch: AtomicU64::new(0),
            flush_target: AtomicUsize::new(0),
            producer_lock: Mutex::new(()),
        }
    }

    #[inline]
    fn capacity(&self) -> usize {
        self.mask + 1
    }

    #[inline]
    fn len(&self) -> usize {
        let w = self.write_pos.0.load(Ordering::Acquire);
        let r = self.read_pos.0.load(Ordering::Acquire);
        let ft = self.flush_target.load(Ordering::Acquire);
        let raw = w.wrapping_sub(r);
        let after_flush = w.wrapping_sub(ft);
        if after_flush <= raw {
            after_flush
        } else {
            raw
        }
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn clear(&self) {
        let _guard = self.producer_lock.lock();
        let w = self.write_pos.0.load(Ordering::Relaxed);
        self.flush_target.store(w, Ordering::Release);
        self.flush_epoch.fetch_add(1, Ordering::Release);
    }

    fn push_stereo_interleaved(&self, stereo: &[f32]) -> usize {
        let total = stereo.len() / 2;
        if total == 0 {
            return 0;
        }
        let _guard = self.producer_lock.lock();
        let cap = self.capacity();
        let w = self.write_pos.0.load(Ordering::Relaxed);
        let r = self.read_pos.0.load(Ordering::Acquire);
        let used = w.wrapping_sub(r);
        let free = cap.saturating_sub(used);
        let take = total.min(free);
        if take == 0 {
            return 0;
        }
        let start = w & self.mask;
        let first = (cap - start).min(take);
        let base_ptr = self.buf.as_ptr() as *mut StereoFrame;
        // SAFETY: `[w, w + take)` is disjoint from consumer `[r, w)` and split at `cap`.
        unsafe {
            for i in 0..first {
                let idx = i * 2;
                *base_ptr.add(start + i) = StereoFrame {
                    inst_l: *stereo.get_unchecked(idx),
                    inst_r: *stereo.get_unchecked(idx + 1),
                    voc_l: 0.0,
                    voc_r: 0.0,
                };
            }
            let rem = take - first;
            for i in 0..rem {
                let idx = (first + i) * 2;
                *base_ptr.add(i) = StereoFrame {
                    inst_l: *stereo.get_unchecked(idx),
                    inst_r: *stereo.get_unchecked(idx + 1),
                    voc_l: 0.0,
                    voc_r: 0.0,
                };
            }
        }
        self.write_pos.0.store(w.wrapping_add(take), Ordering::Release);
        take
    }

    fn push_frames_slice(&self, frames: &[StereoFrame]) -> usize {
        if frames.is_empty() {
            return 0;
        }
        let _guard = self.producer_lock.lock();
        let cap = self.capacity();
        let w = self.write_pos.0.load(Ordering::Relaxed);
        let r = self.read_pos.0.load(Ordering::Acquire);
        let used = w.wrapping_sub(r);
        let free = cap.saturating_sub(used);
        let take = frames.len().min(free);
        if take == 0 {
            return 0;
        }
        let start = w & self.mask;
        let first = (cap - start).min(take);
        let rem = take - first;
        let base_ptr = self.buf.as_ptr() as *mut StereoFrame;
        // SAFETY: Contiguous slices in `[w, w + take)` are disjoint from consumer `[r, w)`.
        unsafe {
            std::ptr::copy_nonoverlapping(frames.as_ptr(), base_ptr.add(start), first);
            if rem > 0 {
                std::ptr::copy_nonoverlapping(frames.as_ptr().add(first), base_ptr, rem);
            }
        }
        self.write_pos.0.store(w.wrapping_add(take), Ordering::Release);
        take
    }

    #[inline]
    fn apply_flush(&self, local_flush_epoch: &mut u64) {
        let fe = self.flush_epoch.load(Ordering::Acquire);
        if fe != *local_flush_epoch {
            *local_flush_epoch = fe;
            let r = self.read_pos.0.load(Ordering::Relaxed);
            let w = self.write_pos.0.load(Ordering::Acquire);
            let target = self.flush_target.load(Ordering::Acquire);
            if target.wrapping_sub(r) <= w.wrapping_sub(r) {
                self.read_pos.0.store(target, Ordering::Release);
            }
        }
    }

    #[inline]
    fn pop_into(&self, dst: &mut [StereoFrame], local_flush_epoch: &mut u64) -> usize {
        self.apply_flush(local_flush_epoch);
        let r = self.read_pos.0.load(Ordering::Relaxed);
        let w = self.write_pos.0.load(Ordering::Acquire);
        let avail = w.wrapping_sub(r);
        let take = avail.min(dst.len());
        if take == 0 {
            return 0;
        }
        let cap = self.capacity();
        let start = r & self.mask;
        let first = (cap - start).min(take);
        let rem = take - first;
        let base_ptr = self.buf.as_ptr() as *const StereoFrame;
        // SAFETY: Contiguous slices in `[r, r + take)` were published with Release by producer.
        unsafe {
            std::ptr::copy_nonoverlapping(base_ptr.add(start), dst.as_mut_ptr(), first);
            if rem > 0 {
                std::ptr::copy_nonoverlapping(base_ptr, dst.as_mut_ptr().add(first), rem);
            }
        }
        self.read_pos.0.store(r.wrapping_add(take), Ordering::Release);
        take
    }

    #[inline]
    fn staged_bounds(&self) -> (usize, usize) {
        let w = self.write_pos.0.load(Ordering::Relaxed);
        let r = self.read_pos.0.load(Ordering::Acquire);
        let ft = self.flush_target.load(Ordering::Relaxed);
        let start = if w.wrapping_sub(ft) <= w.wrapping_sub(r) {
            ft
        } else {
            r
        };
        (start, w.wrapping_sub(start))
    }

    fn trim_leading_silence_staged(&self, max_frames: usize, threshold: f32) -> usize {
        let _guard = self.producer_lock.lock();
        let (start, avail) = self.staged_bounds();
        let limit = avail.min(max_frames);
        let mut trimmed = 0usize;
        while trimmed < limit {
            let slot = start.wrapping_add(trimmed) & self.mask;
            // SAFETY: Ring is inactive (`next_ready == false`) and `producer_lock` is held.
            let f = unsafe { *self.buf[slot].get() };
            if (f.inst_l + f.voc_l).abs() > threshold || (f.inst_r + f.voc_r).abs() > threshold {
                break;
            }
            trimmed += 1;
        }
        if trimmed > 0 {
            self.flush_target
                .store(start.wrapping_add(trimmed), Ordering::Release);
            self.flush_epoch.fetch_add(1, Ordering::Release);
        }
        trimmed
    }

    fn intro_rms_staged(&self, frames: usize) -> f32 {
        let _guard = self.producer_lock.lock();
        let (start, avail) = self.staged_bounds();
        let n = avail.min(frames);
        if n == 0 {
            return 0.0;
        }
        let mut sum = 0.0f64;
        for i in 0..n {
            let slot = start.wrapping_add(i) & self.mask;
            // SAFETY: Ring is inactive (`next_ready == false`) and `producer_lock` is held.
            let f = unsafe { *self.buf[slot].get() };
            let l = f64::from(f.inst_l + f.voc_l);
            let r = f64::from(f.inst_r + f.voc_r);
            sum += l * l + r * r;
        }
        (sum / ((n * 2) as f64)).sqrt() as f32
    }
}

struct SingPipeState {
    epoch: u64,
    pcm_44100: VecDeque<f32>,
    eof: bool,
}

#[inline]
fn soft_clip_crossfade(x: f32) -> f32 {
    let ax = x.abs();
    if ax <= 0.88 {
        x
    } else {
        let excess = ax - 0.88;
        let limited = 0.88 + 0.12 * (excess / 0.12).tanh();
        x.signum() * limited
    }
}

struct SharedAudio {
    state: AtomicU8,
    paused: AtomicBool,
    seeking: AtomicBool,
    decode_eof: AtomicBool,
    decoder_alive: AtomicBool,
    shutdown: AtomicBool,
    volume: AtomicU32,
    position_ms: AtomicU64,
    anchor_pos_ms: AtomicU64,
    played_frames: AtomicU64,
    duration_ms: AtomicU64,
    generation: AtomicU64,
    out_sample_rate: AtomicU32,
    src_sample_rate: AtomicU32,
    rings: [SpscFrameRing; 2],
    active_ring_idx: AtomicUsize,
    ring_frames: AtomicUsize,
    ring_epoch: AtomicU64,
    sing_pipe: Mutex<SingPipeState>,
    sing_pipe_cv: Condvar,
    sing_pipe_space_cv: Condvar,
    sing_epoch: AtomicU64,
    sing: SharedSingEngine,
    eq: Arc<SharedEqEngine>,
    events: broadcast::Sender<PlaybackEvent>,
    current_source: Mutex<Option<ActiveDecodeSource>>,
    rt_handle: Mutex<Option<tokio::runtime::Handle>>,
    current_format: Mutex<AudioFormat>,
    current_meta: Mutex<MediaMetadata>,
    seek_request_ms: Mutex<Option<u64>>,
    seek_seq: AtomicU64,
    headless_clock: AtomicBool,
    gapless_enabled: AtomicBool,
    crossfade_mode: AtomicU8,
    crossfade_manual_ms: AtomicU64,
    next_ring_frames: AtomicUsize,
    next_ready: AtomicBool,
    next_decode_eof: AtomicBool,
    promoted_next_gen: AtomicU64,
    next_gen: AtomicU64,
    next_crossfade_ms: AtomicU64,
    next_crossfade_start_ms: AtomicU64,
    next_crossfade_curve: AtomicU8,
    active_crossfade_curve: AtomicU8,
    next_cf_out_exp: AtomicU32,
    next_cf_in_exp: AtomicU32,
    next_cf_in_fade_ratio: AtomicU32,
    next_cf_bass_swap: AtomicU32,
    next_cf_rel_gain: AtomicU32,
    active_cf_out_exp: AtomicU32,
    active_cf_in_exp: AtomicU32,
    active_cf_in_fade_ratio: AtomicU32,
    active_cf_bass_swap: AtomicU32,
    active_cf_rel_gain: AtomicU32,
    next_allow_tail_overlap: AtomicBool,
    next_duration_ms: AtomicU64,
    next_src_sample_rate: AtomicU32,
    next_format: Mutex<AudioFormat>,
    next_meta: Mutex<MediaMetadata>,
    next_source: Mutex<Option<ActiveDecodeSource>>,
    crossfade_active: AtomicBool,
    crossfade_frame: AtomicU64,
    crossfade_total_frames: AtomicU64,
    next_elapsed_frames: AtomicU64,
    next_trimmed_frames: AtomicU64,
    next_intro_quiet: AtomicBool,
    natural_overlap: AtomicBool,
    transition_pending: AtomicBool,
    underrun_events: AtomicU64,
    sound_check_enabled: AtomicBool,
    passthrough_enabled: AtomicBool,
    passthrough_active: AtomicBool,
    current_loudness_db: AtomicU32,
    next_loudness_db: AtomicU32,
    sound_check_track_seq: AtomicU64,
    cast_tap: Arc<crate::cast::CastAudioTap>,
}

impl SharedAudio {
    fn set_state(&self, s: BackendState) {
        self.state.store(state_to_u8(s), Ordering::SeqCst);
        let _ = self.events.send(PlaybackEvent::StateChanged(s));
    }

    #[inline]
    fn active_ring(&self) -> &SpscFrameRing {
        &self.rings[self.active_ring_idx.load(Ordering::Acquire) & 1]
    }

    #[inline]
    fn inactive_ring(&self) -> &SpscFrameRing {
        &self.rings[(self.active_ring_idx.load(Ordering::Acquire) ^ 1) & 1]
    }

    fn clear_samples(&self) {
        self.ring_epoch.fetch_add(1, Ordering::SeqCst);
        let new_sing_epoch = self.sing_epoch.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
        self.active_ring().clear();
        self.ring_frames.store(0, Ordering::Release);
        if let Ok(mut pipe) = self.sing_pipe.lock() {
            pipe.epoch = new_sing_epoch;
            pipe.pcm_44100.clear();
            pipe.eof = false;
        }
        self.sing_pipe_cv.notify_all();
        self.sing_pipe_space_cv.notify_all();
    }

    fn clear_next_sync(&self) {
        self.next_gen.fetch_add(1, Ordering::SeqCst);
        self.next_ready.store(false, Ordering::SeqCst);
        self.next_decode_eof.store(false, Ordering::SeqCst);
        self.crossfade_active.store(false, Ordering::SeqCst);
        self.crossfade_frame.store(0, Ordering::SeqCst);
        self.crossfade_total_frames.store(0, Ordering::SeqCst);
        self.next_crossfade_start_ms.store(0, Ordering::SeqCst);
        self.next_crossfade_curve.store(0, Ordering::SeqCst);
        self.active_crossfade_curve.store(0, Ordering::SeqCst);
        self.next_cf_out_exp.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.next_cf_in_exp.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.next_cf_in_fade_ratio.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.next_cf_bass_swap.store(0.75f32.to_bits(), Ordering::SeqCst);
        self.next_cf_rel_gain.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.active_cf_out_exp.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.active_cf_in_exp.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.active_cf_in_fade_ratio.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.active_cf_bass_swap.store(0.75f32.to_bits(), Ordering::SeqCst);
        self.active_cf_rel_gain.store(1.0f32.to_bits(), Ordering::SeqCst);
        self.next_allow_tail_overlap.store(false, Ordering::SeqCst);
        self.next_elapsed_frames.store(0, Ordering::SeqCst);
        self.next_trimmed_frames.store(0, Ordering::SeqCst);
        self.next_intro_quiet.store(false, Ordering::SeqCst);
        self.natural_overlap.store(false, Ordering::SeqCst);
        self.transition_pending.store(false, Ordering::SeqCst);
        self.inactive_ring().clear();
        self.next_ring_frames.store(0, Ordering::Release);
        if let Ok(mut ns) = self.next_source.lock() {
            *ns = None;
        }
    }

    fn effective_crossfade_ms(&self) -> u64 {
        match self.crossfade_mode.load(Ordering::Relaxed) {
            0 => 0,
            2 => self
                .crossfade_manual_ms
                .load(Ordering::Relaxed)
                .clamp(1000, 12000),
            _ => self.next_crossfade_ms.load(Ordering::Relaxed),
        }
    }

    fn signal_decode_eof(&self) {
        if self.sing.is_enabled() {
            let cur_epoch = self.sing_epoch.load(Ordering::SeqCst);
            if let Ok(mut pipe) = self.sing_pipe.lock() {
                if pipe.epoch == cur_epoch {
                    pipe.eof = true;
                }
            }
            self.sing_pipe_cv.notify_all();
        } else {
            self.seeking.store(false, Ordering::SeqCst);
            self.decode_eof.store(true, Ordering::SeqCst);
        }
    }

    #[inline]
    fn is_primary_gen_active(&self, gen_id: u64) -> bool {
        self.generation.load(Ordering::SeqCst) == gen_id
            && self.promoted_next_gen.load(Ordering::Acquire) == 0
    }

    fn max_buffer_frames(&self, out_rate: u32) -> usize {
        let secs = if self.sing.is_enabled() { 20 } else { 14 };
        ((out_rate as usize) * secs).min(RING_CAPACITY_FRAMES - 16_384)
    }

    fn push_stereo_blocking(&self, stereo: &[f32], to_next: bool) {
        let start_epoch = self.ring_epoch.load(Ordering::Acquire);
        let start_ring_idx = self.active_ring_idx.load(Ordering::Acquire);
        let mut offset_frames = 0usize;
        let total_frames = stereo.len() / 2;
        while offset_frames < total_frames {
            if self.shutdown.load(Ordering::Relaxed) {
                return;
            }
            if !to_next
                && (self.sing.is_enabled()
                    || self.ring_epoch.load(Ordering::Acquire) != start_epoch
                    || self.active_ring_idx.load(Ordering::Acquire) != start_ring_idx)
            {
                return;
            }
            let ring = if to_next {
                self.inactive_ring()
            } else {
                self.active_ring()
            };
            let written = ring.push_stereo_interleaved(&stereo[offset_frames * 2..]);
            if written > 0 {
                offset_frames += written;
                if to_next {
                    self.next_ring_frames.store(ring.len(), Ordering::Release);
                } else {
                    self.ring_frames.store(ring.len(), Ordering::Release);
                }
            } else {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    fn push_separated_batched(
        &self,
        inst: &[f32],
        voc: &[f32],
        epoch_for_chunk: u64,
        batch_buf: &mut Vec<StereoFrame>,
    ) {
        let total = inst.len().min(voc.len()) / 2;
        if total == 0 {
            return;
        }
        let mut offset = 0usize;
        while offset < total {
            if self.sing_epoch.load(Ordering::SeqCst) != epoch_for_chunk
                || !self.sing.is_enabled()
                || self.shutdown.load(Ordering::Relaxed)
            {
                return;
            }
            let end = (offset + RING_PUSH_BATCH_FRAMES).min(total);
            batch_buf.clear();
            for i in offset..end {
                let idx = i * 2;
                batch_buf.push(StereoFrame {
                    inst_l: inst[idx],
                    inst_r: inst[idx + 1],
                    voc_l: voc[idx],
                    voc_r: voc[idx + 1],
                });
            }
            let mut batch_off = 0usize;
            while batch_off < batch_buf.len() {
                if self.sing_epoch.load(Ordering::SeqCst) != epoch_for_chunk
                    || !self.sing.is_enabled()
                    || self.shutdown.load(Ordering::Relaxed)
                {
                    return;
                }
                let ring = self.active_ring();
                let written = ring.push_frames_slice(&batch_buf[batch_off..]);
                if written > 0 {
                    batch_off += written;
                    self.ring_frames.store(ring.len(), Ordering::Release);
                } else {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            offset = end;
        }
    }

    fn wait_for_decoder_space(&self, out_rate: u32, gen_id: u64, local_seek_seq: u64) -> bool {
        if self.sing.is_enabled() {
            let Ok(mut pipe) = self.sing_pipe.lock() else {
                return false;
            };
            while pipe.pcm_44100.len() >= SING_MAX_QUEUE_SAMPLES && self.sing.is_enabled() {
                if !self.is_primary_gen_active(gen_id)
                    || self.shutdown.load(Ordering::Relaxed)
                {
                    return false;
                }
                if self.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                    return true;
                }
                let Ok((g, _)) = self
                    .sing_pipe_space_cv
                    .wait_timeout(pipe, Duration::from_millis(25))
                else {
                    return false;
                };
                pipe = g;
            }
            return true;
        }

        while self.active_ring().len() >= self.max_buffer_frames(out_rate)
            && !self.sing.is_enabled()
        {
            if !self.is_primary_gen_active(gen_id)
                || self.shutdown.load(Ordering::Relaxed)
            {
                return false;
            }
            if self.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        true
    }

    fn reset_clock(&self, pos_ms: u64) {
        self.anchor_pos_ms.store(pos_ms, Ordering::SeqCst);
        self.played_frames.store(0, Ordering::SeqCst);
        self.position_ms.store(pos_ms, Ordering::SeqCst);
    }

    fn current_clock_ms(&self) -> u64 {
        let rate = u64::from(self.out_sample_rate.load(Ordering::Relaxed).max(1));
        let frames = self.played_frames.load(Ordering::Relaxed);
        let anchor = self.anchor_pos_ms.load(Ordering::Relaxed);
        anchor.saturating_add((frames.saturating_mul(1000)) / rate)
    }
}

#[cfg(target_os = "windows")]
fn lower_sing_worker_priority() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
    }
    const THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

fn spawn_sing_worker(shared: Arc<SharedAudio>) {
    let _ = std::thread::Builder::new()
        .name("amuseic-sing-worker".into())
        .spawn(move || {
            #[cfg(target_os = "windows")]
            lower_sing_worker_priority();
            let mut local_epoch = 0u64;
            let mut prev_tail_inst: Vec<f32> = Vec::new();
            let mut prev_tail_voc: Vec<f32> = Vec::new();
            let mut resamp_inst = StereoResampler::new();
            let mut resamp_voc = StereoResampler::new();
            let mut emit_inst: Vec<f32> = Vec::new();
            let mut emit_voc: Vec<f32> = Vec::new();
            let mut out_inst: Vec<f32> = Vec::new();
            let mut out_voc: Vec<f32> = Vec::new();
            let mut flush_inst: Vec<f32> = Vec::new();
            let mut flush_voc: Vec<f32> = Vec::new();
            let mut batch_buf: Vec<StereoFrame> = Vec::with_capacity(RING_PUSH_BATCH_FRAMES);

            loop {
                if shared.shutdown.load(Ordering::Relaxed) {
                    return;
                }

                let (chunk, is_final, epoch_for_chunk) = {
                    let Ok(mut pipe) = shared.sing_pipe.lock() else {
                        return;
                    };
                    loop {
                        if shared.shutdown.load(Ordering::Relaxed) {
                            return;
                        }
                        let cur_epoch = shared.sing_epoch.load(Ordering::SeqCst);
                        if pipe.epoch != cur_epoch {
                            pipe.epoch = cur_epoch;
                            pipe.pcm_44100.clear();
                            pipe.eof = false;
                        }
                        if local_epoch != cur_epoch {
                            local_epoch = cur_epoch;
                            prev_tail_inst.clear();
                            prev_tail_voc.clear();
                            resamp_inst.reset();
                            resamp_voc.reset();
                        }

                        if !shared.sing.is_enabled() {
                            let Ok(g) = shared.sing_pipe_cv.wait(pipe) else {
                                return;
                            };
                            pipe = g;
                            continue;
                        }

                        let needed_samples = shared.sing.segment_samples() * 2;

                        if pipe.pcm_44100.len() < needed_samples && !pipe.eof {
                            let Ok((g, _)) = shared
                                .sing_pipe_cv
                                .wait_timeout(pipe, Duration::from_millis(50))
                            else {
                                return;
                            };
                            pipe = g;
                            continue;
                        }

                        if pipe.pcm_44100.len() < 2 && pipe.eof {
                            let out_rate = shared.out_sample_rate.load(Ordering::Relaxed).max(8_000);
                            if !prev_tail_inst.is_empty() {
                                resamp_inst.process_interleaved(
                                    &prev_tail_inst,
                                    2,
                                    DEMUCS_SAMPLE_RATE,
                                    out_rate,
                                    &mut out_inst,
                                );
                                resamp_voc.process_interleaved(
                                    &prev_tail_voc,
                                    2,
                                    DEMUCS_SAMPLE_RATE,
                                    out_rate,
                                    &mut out_voc,
                                );
                                resamp_inst.flush(&mut flush_inst);
                                resamp_voc.flush(&mut flush_voc);
                                out_inst.extend_from_slice(&flush_inst);
                                out_voc.extend_from_slice(&flush_voc);
                                prev_tail_inst.clear();
                                prev_tail_voc.clear();
                                drop(pipe);
                                if shared.sing_epoch.load(Ordering::SeqCst) == local_epoch {
                                    shared.push_separated_batched(
                                        &out_inst,
                                        &out_voc,
                                        local_epoch,
                                        &mut batch_buf,
                                    );
                                    if shared.sing_epoch.load(Ordering::SeqCst) == local_epoch {
                                        shared.seeking.store(false, Ordering::SeqCst);
                                        shared.decode_eof.store(true, Ordering::SeqCst);
                                    }
                                }
                                let Ok(g) = shared.sing_pipe.lock() else {
                                    return;
                                };
                                pipe = g;
                                pipe.eof = false;
                                continue;
                            }
                            pipe.eof = false;
                            if shared.sing_epoch.load(Ordering::SeqCst) == local_epoch {
                                shared.seeking.store(false, Ordering::SeqCst);
                                shared.decode_eof.store(true, Ordering::SeqCst);
                            }
                            continue;
                        }

                        let mut take_samples = pipe.pcm_44100.len().min(needed_samples);
                        take_samples -= take_samples % 2;
                        let is_final = pipe.eof && take_samples == pipe.pcm_44100.len();

                        let mut chunk = Vec::with_capacity(take_samples);
                        for i in 0..take_samples {
                            chunk.push(pipe.pcm_44100[i]);
                        }

                        let drain_samples = if is_final {
                            take_samples
                        } else {
                            let ov = (SING_OVERLAP_FRAMES * 2).min(take_samples / 2);
                            take_samples.saturating_sub(ov)
                        };
                        pipe.pcm_44100.drain(..drain_samples);
                        if is_final {
                            pipe.eof = false;
                        }
                        shared.sing_pipe_space_cv.notify_all();
                        break (chunk, is_final, local_epoch);
                    }
                };

                let out_rate = shared.out_sample_rate.load(Ordering::Relaxed).max(8_000);
                let max_ring = shared.max_buffer_frames(out_rate);
                while shared.active_ring().len() >= max_ring
                    && !shared.shutdown.load(Ordering::Relaxed)
                    && shared.sing_epoch.load(Ordering::SeqCst) == epoch_for_chunk
                {
                    std::thread::sleep(Duration::from_millis(10));
                }

                if shared.shutdown.load(Ordering::Relaxed)
                    || shared.sing_epoch.load(Ordering::SeqCst) != epoch_for_chunk
                {
                    continue;
                }

                let (voc_44100, inst_44100) = match shared.sing.separate_chunk_44100(&chunk) {
                    Ok((v, i)) => (v, i),
                    Err(err) => {
                        eprintln!("[amuseic-sing] separation error (passing original audio): {err}");
                        (vec![0.0f32; chunk.len()], chunk)
                    }
                };
                // Give the UI/GPU compositor and audio threads a brief scheduling window
                // between back-to-back inference chunks.
                #[cfg(not(target_os = "macos"))]
                std::thread::sleep(std::time::Duration::from_millis(8));

                if shared.sing_epoch.load(Ordering::SeqCst) != epoch_for_chunk {
                    continue;
                }

                let chunk_frames = voc_44100.len().min(inst_44100.len()) / 2;
                let prev_ov_frames = (prev_tail_inst.len() / 2).min(chunk_frames);
                let keep_tail_frames = if is_final {
                    0
                } else {
                    SING_OVERLAP_FRAMES.min(chunk_frames.saturating_sub(prev_ov_frames))
                };
                let body_end = chunk_frames.saturating_sub(keep_tail_frames);

                emit_inst.clear();
                emit_voc.clear();
                emit_inst.reserve(body_end * 2);
                emit_voc.reserve(body_end * 2);

                if prev_ov_frames > 0 {
                    let denom = prev_ov_frames as f32;
                    for i in 0..prev_ov_frames {
                        let w_new = 0.5 * (1.0 - (std::f32::consts::PI * (i as f32) / denom).cos());
                        let w_old = 1.0 - w_new;
                        let idx = i * 2;
                        emit_inst.push(prev_tail_inst[idx] * w_old + inst_44100[idx] * w_new);
                        emit_inst
                            .push(prev_tail_inst[idx + 1] * w_old + inst_44100[idx + 1] * w_new);
                        emit_voc.push(prev_tail_voc[idx] * w_old + voc_44100[idx] * w_new);
                        emit_voc.push(prev_tail_voc[idx + 1] * w_old + voc_44100[idx + 1] * w_new);
                    }
                }

                if body_end > prev_ov_frames {
                    emit_inst.extend_from_slice(&inst_44100[prev_ov_frames * 2..body_end * 2]);
                    emit_voc.extend_from_slice(&voc_44100[prev_ov_frames * 2..body_end * 2]);
                }

                prev_tail_inst.clear();
                prev_tail_voc.clear();
                if keep_tail_frames > 0 {
                    prev_tail_inst
                        .extend_from_slice(&inst_44100[body_end * 2..chunk_frames * 2]);
                    prev_tail_voc.extend_from_slice(&voc_44100[body_end * 2..chunk_frames * 2]);
                }

                resamp_inst.process_interleaved(
                    &emit_inst,
                    2,
                    DEMUCS_SAMPLE_RATE,
                    out_rate,
                    &mut out_inst,
                );
                resamp_voc.process_interleaved(
                    &emit_voc,
                    2,
                    DEMUCS_SAMPLE_RATE,
                    out_rate,
                    &mut out_voc,
                );

                if is_final {
                    resamp_inst.flush(&mut flush_inst);
                    resamp_voc.flush(&mut flush_voc);
                    out_inst.extend_from_slice(&flush_inst);
                    out_voc.extend_from_slice(&flush_voc);
                }

                if shared.sing_epoch.load(Ordering::SeqCst) != epoch_for_chunk {
                    continue;
                }

                shared.push_separated_batched(
                    &out_inst,
                    &out_voc,
                    epoch_for_chunk,
                    &mut batch_buf,
                );
                if shared.sing_epoch.load(Ordering::SeqCst) == epoch_for_chunk {
                    shared.seeking.store(false, Ordering::SeqCst);
                    if is_final {
                        shared.decode_eof.store(true, Ordering::SeqCst);
                    }
                }
            }
        });
}

const RT_LOCAL_BUF_FRAMES: usize = 8192;

#[inline(always)]
fn write_out_frame(out: &mut [f32], base: usize, channels: usize, l: f32, r: f32) {
    if channels == 1 {
        out[base] = (0.5 * (l + r)).clamp(-1.0, 1.0);
    } else {
        out[base] = l;
        out[base + 1] = r;
        for ch in 2..channels {
            out[base + ch] = 0.0;
        }
    }
}

#[cfg(target_os = "macos")]
fn should_match_hw_sample_rate(shared: &SharedAudio) -> bool {
    // On macOS (especially macOS 15 Sequoia), mutating CoreAudio's nominal
    // sample rate per track can stall or drop AudioUnit callbacks on built-in
    // speakers, AirPods, and virtual devices. Keep the hardware's current rate
    // (resampling in software) unless Dolby passthrough is active or the user
    // explicitly opts in via AMUSEIC_MACOS_MATCH_SAMPLE_RATE=1.
    shared.passthrough_active.load(Ordering::Relaxed)
        || std::env::var("AMUSEIC_MACOS_MATCH_SAMPLE_RATE")
            .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

#[cfg(not(target_os = "macos"))]
fn should_match_hw_sample_rate(_shared: &SharedAudio) -> bool {
    true
}

fn build_output_stream_for_rate(
    device: &cpal::Device,
    desired_rate: u32,
    shared: &Arc<SharedAudio>,
    stream_errored: &Arc<AtomicBool>,
    callback_ticks: &Arc<AtomicU64>,
) -> Option<(cpal::Stream, u32)> {
    let default_cfg = device.default_output_config().ok()?;
    let default_channels = default_cfg.channels();
    let default_rate = default_cfg.sample_rate();
    let match_rate = should_match_hw_sample_rate(shared);
    let effective_desired = if match_rate && desired_rate >= 44_100 {
        desired_rate
    } else {
        0
    };
    let mut target_rate = default_rate;
    #[allow(unused_mut)]
    let mut chosen_buffer_size = cpal::BufferSize::Default;
    #[cfg(not(target_os = "macos"))]
    let preferred_frames: u32 = 1024;

    if let Ok(configs) = device.supported_output_configs() {
        for r in configs {
            if r.sample_format() != cpal::SampleFormat::F32 || r.channels() != default_channels {
                continue;
            }
            let rate_ok = if effective_desired >= 44_100 {
                r.min_sample_rate() <= effective_desired && effective_desired <= r.max_sample_rate()
            } else {
                r.min_sample_rate() <= target_rate && target_rate <= r.max_sample_rate()
            };
            if rate_ok {
                if effective_desired >= 44_100 {
                    target_rate = effective_desired;
                }
                #[cfg(not(target_os = "macos"))]
                if let cpal::SupportedBufferSize::Range { min, max } = r.buffer_size() {
                    if *min <= preferred_frames && preferred_frames <= *max {
                        chosen_buffer_size = cpal::BufferSize::Fixed(preferred_frames);
                    }
                }
                break;
            }
        }
    }

    let mut candidates: Vec<cpal::StreamConfig> = Vec::with_capacity(3);
    candidates.push(cpal::StreamConfig {
        channels: default_channels,
        sample_rate: target_rate,
        buffer_size: chosen_buffer_size,
    });
    if matches!(chosen_buffer_size, cpal::BufferSize::Fixed(_)) {
        candidates.push(cpal::StreamConfig {
            channels: default_channels,
            sample_rate: target_rate,
            buffer_size: cpal::BufferSize::Default,
        });
    }
    if target_rate != default_rate {
        candidates.push(cpal::StreamConfig {
            channels: default_channels,
            sample_rate: default_rate,
            buffer_size: cpal::BufferSize::Default,
        });
    }

    for stream_config in candidates {
        let actual_rate = stream_config.sample_rate;
        let buf_desc = stream_config.buffer_size;
        stream_errored.store(false, Ordering::Release);
        match build_output_stream_with_config(
            device,
            stream_config,
            desired_rate,
            shared,
            stream_errored,
            callback_ticks,
        ) {
            Ok(stream) => return Some((stream, actual_rate)),
            Err(err) => {
                tracing::warn!(
                    "cpal output stream init failed (rate={} Hz, ch={}, buf={:?}): {err}",
                    actual_rate,
                    default_channels,
                    buf_desc
                );
                eprintln!(
                    "[amuseic-audio] output stream init failed (rate={} Hz, ch={}, buf={:?}): {err}",
                    actual_rate, default_channels, buf_desc
                );
            }
        }
    }
    None
}

fn build_output_stream_with_config(
    device: &cpal::Device,
    stream_config: cpal::StreamConfig,
    desired_rate: u32,
    shared: &Arc<SharedAudio>,
    stream_errored: &Arc<AtomicBool>,
    callback_ticks: &Arc<AtomicU64>,
) -> Result<cpal::Stream, String> {
    let target_rate = stream_config.sample_rate;
    let channels = usize::from(stream_config.channels).max(1);
    let buf_desc = stream_config.buffer_size;

    let cb_shared = Arc::clone(shared);
    let cb_ticks = Arc::clone(callback_ticks);
    let err_flag = Arc::clone(stream_errored);
    let err_cb = move |err| {
        tracing::warn!("cpal output stream error: {err}");
        eprintln!("[amuseic-audio] output stream error: {err}");
        err_flag.store(true, Ordering::Release);
    };
    let mut eq_proc = EqAudioProcessor::new();
    let mut local_frames: Vec<StereoFrame> = vec![StereoFrame::default(); RT_LOCAL_BUF_FRAMES];
    let mut local_next: Vec<StereoFrame> = vec![StereoFrame::default(); RT_LOCAL_BUF_FRAMES];
    let mut local_flush_epochs: [u64; 2] = [
        shared.rings[0].flush_epoch.load(Ordering::Acquire),
        shared.rings[1].flush_epoch.load(Ordering::Acquire),
    ];
/// Maps a linear `[0.0, 1.0]` UI slider position to a logarithmic (dB) amplitude gain.
#[inline]
fn slider_to_log_gain(slider: f32, db_range: f32) -> f32 {
    let v = slider.clamp(0.0, 1.0);
    if v <= 0.0 {
        0.0
    } else if v >= 1.0 {
        1.0
    } else {
        10.0f32.powf((v - 1.0) * (db_range / 20.0))
    }
}

#[inline]
fn slider_to_volume_gain(slider: f32) -> f32 {
    slider_to_log_gain(slider, 60.0)
}

#[inline]
fn slider_to_vocal_gain(slider: f32) -> f32 {
    slider.clamp(0.0, 1.0)
}

    let mut smooth_vol = slider_to_volume_gain(f32::from_bits(shared.volume.load(Ordering::Relaxed)));
    let mut smooth_voc = 1.0f32;
    let mut smooth_sc = 1.0f32;
    shared.cast_tap.set_sample_rate(target_rate);
    let mut sc_meter = crate::sound_check::SoundCheckMeter::new(target_rate);
    // yourLyrics' loudness analyzer (C++), fed the pre-volume mono mix so the
    // backdrop pulse does not depend on the volume slider. Everything it needs
    // is allocated here, never in the callback.
    let mut backdrop_loudness = crate::loudness::LoudnessAnalyzer::new();
    let mut mono_tap: Vec<f32> = vec![0.0; RT_LOCAL_BUF_FRAMES];
    let mut last_sc_seq = shared.sound_check_track_seq.load(Ordering::Relaxed);
    let mut gate_gain = 0.0f32;
    let mut last_l = 0.0f32;
    let mut last_r = 0.0f32;
    let mut last_epoch = shared.ring_epoch.load(Ordering::Relaxed);
    let ramp_step = 1.0 / ((target_rate as f32) * 0.005).max(1.0);
    let vol_alpha = 1.0 - (-1.0 / ((target_rate as f32) * 0.008).max(1.0)).exp();
    let voc_alpha = 1.0 - (-1.0 / ((target_rate as f32) * 0.012).max(1.0)).exp();
    let sc_alpha = 1.0 - (-1.0 / ((target_rate as f32) * 0.080).max(1.0)).exp();
    let anti_click = ((u64::from(target_rate) * 20) / 1000).max(1) as f32;
    let cf_lp_alpha = 1.0 - (-2.0 * std::f32::consts::PI * 150.0 / (target_rate as f32).max(1.0)).exp();
    let cf_env_alpha = 1.0 - (-1.0 / ((target_rate as f32) * 0.120).max(1.0)).exp();
    let post_cf_alpha = 1.0 - (-1.0 / ((target_rate as f32) * 0.450).max(1.0)).exp();
    let mut lp_a_l = 0.0f32;
    let mut lp_a_r = 0.0f32;
    let mut lp_b_l = 0.0f32;
    let mut lp_b_r = 0.0f32;
    let mut cf_env_a = 0.0f32;
    let mut cf_env_b = 0.0f32;
    let mut post_cf_gain = 1.0f32;
    let mut last_cf_in_gain = 1.0f32;
    let mut tail_rms_pow = 0.0f32;
    let mut tail_quiet_frames = 0u64;
    let tail_quiet_threshold = (u64::from(target_rate) * 280) / 1000;

    let stream = device
        .build_output_stream(
            stream_config,
            move |out: &mut [f32], _| {
                cb_ticks.fetch_add(1, Ordering::Relaxed);
                let total_needed = out.len() / channels;
                let cur_epoch = cb_shared.ring_epoch.load(Ordering::Relaxed);
                if cur_epoch != last_epoch {
                    eq_proc.reset();
                    last_epoch = cur_epoch;
                    gate_gain = 0.0;
                }

                cb_shared.rings[0].apply_flush(&mut local_flush_epochs[0]);
                cb_shared.rings[1].apply_flush(&mut local_flush_epochs[1]);

                let paused = cb_shared.paused.load(Ordering::Relaxed)
                    || cb_shared.seeking.load(Ordering::Relaxed);
                if paused {
                    if gate_gain > 0.0 || last_l.abs() > 1e-5 || last_r.abs() > 1e-5 {
                        for f in 0..total_needed {
                            let base = f * channels;
                            last_l *= 0.985;
                            last_r *= 0.985;
                            gate_gain = (gate_gain - ramp_step).max(0.0);
                            write_out_frame(out, base, channels, last_l, last_r);
                        }
                        if last_l.abs() <= 1e-5 {
                            last_l = 0.0;
                        }
                        if last_r.abs() <= 1e-5 {
                            last_r = 0.0;
                        }
                    } else {
                        out.fill(0.0);
                    }
                    return;
                }

                let target_vol =
                    slider_to_volume_gain(f32::from_bits(cb_shared.volume.load(Ordering::Relaxed)));
                let target_voc = if cb_shared.sing.is_enabled() {
                    slider_to_vocal_gain(cb_shared.sing.vocal_level())
                } else {
                    1.0
                };
                let eq_on = cb_shared.eq.is_enabled();
                let sc_on = cb_shared.sound_check_enabled.load(Ordering::Relaxed);
                let sc_seq = cb_shared.sound_check_track_seq.load(Ordering::Relaxed);
                if sc_seq != last_sc_seq {
                    last_sc_seq = sc_seq;
                    sc_meter.reset();
                }

                let mut out_frame_offset = 0usize;
                while out_frame_offset < total_needed {
                    let frames_needed = (total_needed - out_frame_offset).min(RT_LOCAL_BUF_FRAMES);

                    let cur_idx = cb_shared.active_ring_idx.load(Ordering::Acquire) & 1;
                    let nxt_idx = cur_idx ^ 1;
                    let cur_ring = &cb_shared.rings[cur_idx];
                    let nxt_ring = &cb_shared.rings[nxt_idx];

                    let eof = cb_shared.decode_eof.load(Ordering::Relaxed);
                    let gapless_on = cb_shared.gapless_enabled.load(Ordering::Relaxed);
                    let next_ready = cb_shared.next_ready.load(Ordering::Acquire);
                    let cf_ms = cb_shared.effective_crossfade_ms();
                    let cf_total_target = if cf_ms > 0 {
                        ((cf_ms * u64::from(target_rate)) / 1000).max(1)
                    } else {
                        0
                    };

                    let cur_avail_before = cur_ring.len();
                    let next_avail = next_ready && !nxt_ring.is_empty();
                    let allow_tail = cb_shared.next_allow_tail_overlap.load(Ordering::Relaxed);
                    if next_avail
                        && (cf_total_target > 0 || allow_tail)
                        && !cb_shared.crossfade_active.load(Ordering::Relaxed)
                    {
                        let cf_mode = cb_shared.crossfade_mode.load(Ordering::Relaxed);
                        let planned_start_ms = if cf_mode == 1 {
                            cb_shared.next_crossfade_start_ms.load(Ordering::Relaxed)
                        } else {
                            0
                        };
                        let cur_pos_ms = cb_shared.current_clock_ms();
                        let cur_dur_ms = cb_shared.duration_ms.load(Ordering::Relaxed);
                        let in_tail_window = cur_dur_ms > 12_000
                            && cur_pos_ms >= cur_dur_ms.saturating_sub(12_000);
                        let trigger_by_quiet_tail = cf_mode == 1
                            && allow_tail
                            && in_tail_window
                            && tail_quiet_frames >= tail_quiet_threshold;
                        let trigger_by_plan = cf_total_target > 0
                            && planned_start_ms > 0
                            && cur_pos_ms >= planned_start_ms;
                        let trigger_by_eof = cf_total_target > 0
                            && eof
                            && cur_avail_before <= (cf_total_target as usize);
                        let trigger_by_dur = cf_total_target > 0
                            && planned_start_ms == 0
                            && cur_dur_ms > cf_ms
                            && cur_pos_ms >= cur_dur_ms.saturating_sub(cf_ms);
                        if trigger_by_plan || trigger_by_eof || trigger_by_dur || trigger_by_quiet_tail {
                            let curve = if trigger_by_quiet_tail && cf_total_target == 0 {
                                CrossfadeCurve::NaturalOverlap
                            } else if cf_mode == 1 {
                                CrossfadeCurve::from_u8(
                                    cb_shared.next_crossfade_curve.load(Ordering::Relaxed),
                                )
                            } else {
                                CrossfadeCurve::EqualPower
                            };
                            cb_shared
                                .active_crossfade_curve
                                .store(curve.to_u8(), Ordering::Relaxed);
                            let out_e = if cf_mode == 1 {
                                cb_shared.next_cf_out_exp.load(Ordering::Relaxed)
                            } else {
                                1.0f32.to_bits()
                            };
                            let in_e = if cf_mode == 1 {
                                cb_shared.next_cf_in_exp.load(Ordering::Relaxed)
                            } else {
                                1.0f32.to_bits()
                            };
                            let in_ratio = if cf_mode == 1 {
                                let planned = f32::from_bits(
                                    cb_shared.next_cf_in_fade_ratio.load(Ordering::Relaxed),
                                );
                                if planned_start_ms == 0
                                    && cb_shared.next_intro_quiet.load(Ordering::Relaxed)
                                    && curve != CrossfadeCurve::SmoothDip
                                {
                                    0.0f32.to_bits()
                                } else {
                                    planned.to_bits()
                                }
                            } else {
                                1.0f32.to_bits()
                            };
                            let b_swap = if cf_mode == 1 {
                                cb_shared.next_cf_bass_swap.load(Ordering::Relaxed)
                            } else {
                                0.75f32.to_bits()
                            };
                            let r_gain = if cf_mode == 1 {
                                cb_shared.next_cf_rel_gain.load(Ordering::Relaxed)
                            } else {
                                1.0f32.to_bits()
                            };
                            cb_shared.active_cf_out_exp.store(out_e, Ordering::Relaxed);
                            cb_shared.active_cf_in_exp.store(in_e, Ordering::Relaxed);
                            cb_shared
                                .active_cf_in_fade_ratio
                                .store(in_ratio, Ordering::Relaxed);
                            cb_shared.active_cf_bass_swap.store(b_swap, Ordering::Relaxed);
                            cb_shared.active_cf_rel_gain.store(r_gain, Ordering::Relaxed);
                            lp_a_l = 0.0;
                            lp_a_r = 0.0;
                            lp_b_l = 0.0;
                            lp_b_r = 0.0;
                            cf_env_a = 0.0;
                            cf_env_b = 0.0;
                            last_cf_in_gain = 0.0;
                            tail_quiet_frames = 0;
                            let fallback_tail_frames = (u64::from(target_rate) * 6).max(1);
                            let eff_target = if cf_total_target > 0 {
                                cf_total_target
                            } else {
                                fallback_tail_frames
                            };
                            let total_frames = if eof {
                                (cur_avail_before as u64).max(1).min(eff_target)
                            } else {
                                eff_target
                            };
                            cb_shared.crossfade_active.store(true, Ordering::Relaxed);
                            cb_shared.crossfade_frame.store(0, Ordering::Relaxed);
                            cb_shared
                                .crossfade_total_frames
                                .store(total_frames, Ordering::Relaxed);
                            cb_shared.next_elapsed_frames.store(0, Ordering::Relaxed);
                        }
                    }

                    let mut popped = cur_ring.pop_into(
                        &mut local_frames[..frames_needed],
                        &mut local_flush_epochs[cur_idx],
                    );
                    let cf_was_active = cb_shared.crossfade_active.load(Ordering::Relaxed);

                    let mut cf_count = 0usize;
                    let mut cf_start_frame = 0u64;
                    let mut cf_total_frames = 1u64;
                    let mut cf_curve = CrossfadeCurve::EqualPower;
                    let mut cf_out_exp = 1.0f32;
                    let mut cf_in_exp = 1.0f32;
                    let mut cf_in_fade_ratio = 1.0f32;
                    let mut cf_bass_swap = 0.75f32;
                    let mut cf_rel_gain = 1.0f32;
                    let mut cf_finished = false;
                    let mut next_popped = 0usize;

                    if popped > 0 && cf_was_active {
                        cf_count = popped;
                        cf_start_frame = cb_shared
                            .crossfade_frame
                            .fetch_add(popped as u64, Ordering::Relaxed);
                        cf_total_frames = cb_shared
                            .crossfade_total_frames
                            .load(Ordering::Relaxed)
                            .max(1);
                        cf_curve = CrossfadeCurve::from_u8(
                            cb_shared.active_crossfade_curve.load(Ordering::Relaxed),
                        );
                        cf_out_exp = f32::from_bits(
                            cb_shared.active_cf_out_exp.load(Ordering::Relaxed),
                        )
                        .clamp(0.60, 1.85);
                        cf_in_exp = f32::from_bits(
                            cb_shared.active_cf_in_exp.load(Ordering::Relaxed),
                        )
                        .clamp(0.60, 1.85);
                        cf_in_fade_ratio = f32::from_bits(
                            cb_shared.active_cf_in_fade_ratio.load(Ordering::Relaxed),
                        )
                        .clamp(0.0, 1.0);
                        cf_bass_swap = f32::from_bits(
                            cb_shared.active_cf_bass_swap.load(Ordering::Relaxed),
                        )
                        .clamp(0.0, 1.0);
                        cf_rel_gain = f32::from_bits(
                            cb_shared.active_cf_rel_gain.load(Ordering::Relaxed),
                        )
                        .clamp(0.65, 1.50);
                        if cf_start_frame.saturating_add(popped as u64) >= cf_total_frames {
                            cf_finished = true;
                        }
                        if next_ready {
                            next_popped = nxt_ring.pop_into(
                                &mut local_next[..popped],
                                &mut local_flush_epochs[nxt_idx],
                            );
                            cb_shared
                                .next_ring_frames
                                .store(nxt_ring.len(), Ordering::Release);
                            if next_popped > 0 {
                                cb_shared
                                    .next_elapsed_frames
                                    .fetch_add(next_popped as u64, Ordering::Relaxed);
                            }
                        }
                    }

                    let mut promoted_during_cb = false;
                    let mut post_promote_played = 0u64;

                    let next_still_avail = next_ready && !nxt_ring.is_empty();
                    let promote_on_eof = cur_ring.is_empty()
                        && eof
                        && next_still_avail
                        && (gapless_on || cf_was_active);
                    let promote_on_cf_done = cf_was_active
                        && cf_finished
                        && cf_curve != CrossfadeCurve::NaturalOverlap
                        && next_still_avail;
                    if promote_on_eof || promote_on_cf_done {
                        cb_shared.active_ring_idx.store(nxt_idx, Ordering::Release);
                        cb_shared.sing_epoch.fetch_add(1, Ordering::SeqCst);
                        let elapsed_next_frames = cb_shared
                            .next_trimmed_frames
                            .swap(0, Ordering::Relaxed)
                            .saturating_add(
                                cb_shared
                                    .next_elapsed_frames
                                    .swap(0, Ordering::Relaxed),
                            );
                        let elapsed_ms = (elapsed_next_frames * 1000)
                            / u64::from(target_rate.max(1));
                        let next_dur = cb_shared.next_duration_ms.load(Ordering::Relaxed);
                        let next_eof = cb_shared.next_decode_eof.load(Ordering::Relaxed);
                        let next_sr = cb_shared.next_src_sample_rate.load(Ordering::Relaxed);
                        cb_shared.duration_ms.store(next_dur, Ordering::Relaxed);
                        cb_shared.decode_eof.store(next_eof, Ordering::Relaxed);
                        cb_shared.src_sample_rate.store(next_sr, Ordering::Relaxed);
                        cb_shared.reset_clock(elapsed_ms);
                        cb_shared.next_ready.store(false, Ordering::Release);
                        cb_shared.crossfade_active.store(false, Ordering::Relaxed);
                        cb_shared.crossfade_frame.store(0, Ordering::Relaxed);
                        cb_shared.natural_overlap.store(false, Ordering::Relaxed);
                        cb_shared.next_crossfade_start_ms.store(0, Ordering::Relaxed);
                        cb_shared.active_crossfade_curve.store(0, Ordering::Relaxed);
                        let promoted_gen = cb_shared.next_gen.load(Ordering::Relaxed);
                        cb_shared
                            .promoted_next_gen
                            .store(promoted_gen, Ordering::SeqCst);
                        let next_db_bits = cb_shared
                            .next_loudness_db
                            .swap(f32::NAN.to_bits(), Ordering::Relaxed);
                        cb_shared
                            .current_loudness_db
                            .store(next_db_bits, Ordering::Relaxed);
                        sc_meter.reset();
                        if cf_was_active && last_cf_in_gain.is_finite() {
                            post_cf_gain = last_cf_in_gain.clamp(0.25, 1.50);
                        } else {
                            post_cf_gain = 1.0;
                        }
                        cb_shared.transition_pending.store(true, Ordering::SeqCst);
                        cb_shared.next_ring_frames.store(0, Ordering::Release);
                        tail_rms_pow = 0.0;
                        tail_quiet_frames = 0;
                        promoted_during_cb = true;

                        let post_need = frames_needed.saturating_sub(popped);
                        if post_need > 0 {
                            let extra = nxt_ring.pop_into(
                                &mut local_frames[popped..popped + post_need],
                                &mut local_flush_epochs[nxt_idx],
                            );
                            popped += extra;
                            post_promote_played = extra as u64;
                        }
                        cb_shared
                            .ring_frames
                            .store(nxt_ring.len(), Ordering::Release);
                    } else {
                        cb_shared
                            .ring_frames
                            .store(cur_ring.len(), Ordering::Release);
                    }

                    let known_db =
                        f32::from_bits(cb_shared.current_loudness_db.load(Ordering::Relaxed));
                    let has_known_db = known_db.is_finite();
                    let next_known_db =
                        f32::from_bits(cb_shared.next_loudness_db.load(Ordering::Relaxed));

                    // Dolby passthrough carries an IEC 61937 bitstream: any gain, EQ or
                    // ramp would corrupt it, so always take the raw copy path.
                    let passthrough = cb_shared.passthrough_active.load(Ordering::Relaxed);
                    let cast_active = cb_shared.cast_tap.is_active();
                    let fast_bit_perfect = if cast_active {
                        false
                    } else if passthrough {
                        popped == frames_needed && cf_count == 0 && channels == 2
                    } else {
                        popped == frames_needed
                            && cf_count == 0
                            && !eq_on
                            && !sc_on
                            && (smooth_sc - 1.0).abs() < 1e-6
                            && !cb_shared.sing.is_enabled()
                            && channels == 2
                            && (smooth_vol - 1.0).abs() < 1e-6
                            && (target_vol - 1.0).abs() < 1e-6
                            && (post_cf_gain - 1.0).abs() < 1e-5
                            && gate_gain >= 1.0
                    };

                    let track_tail_rms = next_ready
                        && !cf_was_active
                        && cb_shared.crossfade_mode.load(Ordering::Relaxed) == 1
                        && {
                            let d = cb_shared.duration_ms.load(Ordering::Relaxed);
                            d > 12_000 && cb_shared.current_clock_ms() >= d.saturating_sub(12_000)
                        };
                    if track_tail_rms && popped > 0 {
                        for fr in &local_frames[..popped] {
                            let p = 0.5 * (fr.inst_l * fr.inst_l + fr.inst_r * fr.inst_r);
                            tail_rms_pow += (p - tail_rms_pow) * cf_env_alpha;
                            if tail_rms_pow < 0.0030 {
                                tail_quiet_frames = tail_quiet_frames.saturating_add(1);
                            } else {
                                tail_quiet_frames = 0;
                            }
                        }
                    } else if !track_tail_rms {
                        tail_quiet_frames = 0;
                    }

                    if fast_bit_perfect {
                        let out_slice =
                            &mut out[out_frame_offset * 2..(out_frame_offset + frames_needed) * 2];
                        let src_slice = &local_frames[..frames_needed];
                        for (i, (dst_pair, fr)) in out_slice
                            .chunks_exact_mut(2)
                            .zip(src_slice.iter())
                            .enumerate()
                        {
                            dst_pair[0] = fr.inst_l;
                            dst_pair[1] = fr.inst_r;
                            // A Dolby passthrough stream is a bitstream, not audio.
                            mono_tap[i] = if passthrough {
                                0.0
                            } else {
                                0.5 * (fr.inst_l + fr.inst_r)
                            };
                        }
                        if let Some(last) = src_slice.last() {
                            last_l = last.inst_l;
                            last_r = last.inst_r;
                        }
                    } else {
                    for f in 0..frames_needed {
                        let base = (out_frame_offset + f) * channels;
                        if f < popped {
                            let fr = local_frames[f];
                            smooth_vol += (target_vol - smooth_vol) * vol_alpha;
                            if (target_vol - smooth_vol).abs() < 1e-5 {
                                smooth_vol = target_vol;
                            }
                            smooth_voc += (target_voc - smooth_voc) * voc_alpha;
                            gate_gain = (gate_gain + ramp_step).min(1.0);

                            if sc_on && !has_known_db {
                                sc_meter.process_frame(
                                    fr.inst_l + smooth_voc * fr.voc_l,
                                    fr.inst_r + smooth_voc * fr.voc_r,
                                );
                            }
                            let target_sc = if !sc_on {
                                1.0
                            } else if has_known_db {
                                crate::sound_check::loudness_db_to_gain(known_db)
                            } else {
                                sc_meter.current_gain()
                            };
                            smooth_sc += (target_sc - smooth_sc) * sc_alpha;
                            if (target_sc - smooth_sc).abs() < 1e-5 {
                                smooth_sc = target_sc;
                            }

                            let is_cf_sample = f < cf_count;
                            let has_voc_stem = fr.voc_l != 0.0 || fr.voc_r != 0.0;
                            let bit_perfect = !is_cf_sample
                                && !eq_on
                                && !sc_on
                                && (smooth_sc - 1.0).abs() < 1e-6
                                && !has_voc_stem
                                && (smooth_vol - 1.0).abs() < 1e-6
                                && (target_vol - 1.0).abs() < 1e-6
                                && (post_cf_gain - 1.0).abs() < 1e-5
                                && gate_gain >= 1.0;

                            let (out_l, out_r) = if bit_perfect {
                                mono_tap[f] = 0.5 * (fr.inst_l + fr.inst_r);
                                (fr.inst_l, fr.inst_r)
                            } else {
                                let mut l = fr.inst_l + smooth_voc * fr.voc_l;
                                let mut r = fr.inst_r + smooth_voc * fr.voc_r;
                                let use_soft_knee = is_cf_sample || has_voc_stem;

                                if !is_cf_sample && (post_cf_gain - 1.0).abs() >= 1e-5 {
                                    post_cf_gain += (1.0 - post_cf_gain) * post_cf_alpha;
                                    if (1.0 - post_cf_gain).abs() < 1e-5 {
                                        post_cf_gain = 1.0;
                                    }
                                    l *= post_cf_gain;
                                    r *= post_cf_gain;
                                }

                                if is_cf_sample {
                                    let cf_f = cf_start_frame + (f as u64);
                                    let t = (cf_f as f32 / cf_total_frames as f32).clamp(0.0, 1.0);
                                    let (mut g_out_mid, mut g_in_mid) = match cf_curve {
                                        CrossfadeCurve::NaturalOverlap => {
                                            let ac = (cf_f as f32 / anti_click).clamp(0.0, 1.0);
                                            let g_i = 0.5 * (1.0 - (std::f32::consts::PI * ac).cos());
                                            (1.0, g_i)
                                        }
                                        CrossfadeCurve::SmoothDip => {
                                            let out_u = (t / 0.85).clamp(0.0, 1.0).powf(cf_out_exp);
                                            let g_o = 0.5 * (1.0 + (std::f32::consts::PI * out_u).cos());
                                            let g_i = if cf_in_fade_ratio <= 0.01 {
                                                let ac = (cf_f as f32 / anti_click).clamp(0.0, 1.0);
                                                0.5 * (1.0 - (std::f32::consts::PI * ac).cos())
                                            } else {
                                                let in_u = (t / cf_in_fade_ratio)
                                                    .clamp(0.0, 1.0)
                                                    .powf(cf_in_exp);
                                                0.5 * (1.0 - (std::f32::consts::PI * in_u).cos())
                                            };
                                            (g_o, g_i)
                                        }
                                        CrossfadeCurve::SoftIntro
                                        | CrossfadeCurve::NaturalOutro
                                        | CrossfadeCurve::EqualPower => {
                                            let t_o = t.powf(cf_out_exp);
                                            let g_o = (t_o * std::f32::consts::FRAC_PI_2).cos();
                                            let g_i = if cf_in_fade_ratio <= 0.01 {
                                                let ac = (cf_f as f32 / anti_click).clamp(0.0, 1.0);
                                                0.5 * (1.0 - (std::f32::consts::PI * ac).cos())
                                            } else {
                                                let t_i = (t / cf_in_fade_ratio)
                                                    .clamp(0.0, 1.0)
                                                    .powf(cf_in_exp);
                                                (t_i * std::f32::consts::FRAC_PI_2).sin()
                                            };
                                            (g_o, g_i)
                                        }
                                    };
                                    if f < next_popped {
                                        let nfr = local_next[f];
                                        let next_sc_rel = if sc_on && next_known_db.is_finite() {
                                            crate::sound_check::loudness_db_to_gain(next_known_db)
                                                / smooth_sc.max(1e-4)
                                        } else {
                                            let _ = cf_rel_gain;
                                            1.0
                                        };
                                        let nb_l = nfr.inst_l * next_sc_rel;
                                        let nb_r = nfr.inst_r * next_sc_rel;

                                        if cf_curve == CrossfadeCurve::NaturalOverlap {
                                            last_cf_in_gain = g_in_mid * next_sc_rel;
                                            l = l * g_out_mid + nb_l * g_in_mid;
                                            r = r * g_out_mid + nb_r * g_in_mid;
                                        } else {
                                            let a_pow = 0.5 * (l * l + r * r);
                                            let b_pow = 0.5 * (nb_l * nb_l + nb_r * nb_r);
                                            cf_env_a += (a_pow - cf_env_a) * cf_env_alpha;
                                            cf_env_b += (b_pow - cf_env_b) * cf_env_alpha;
                                            let rms_a = cf_env_a.sqrt();
                                            let rms_b = cf_env_b.sqrt();

                                            if rms_a < 0.035 && t > 0.12 {
                                                let boost = ((0.035 - rms_a) / 0.035)
                                                    .clamp(0.0, 1.0)
                                                    * (t * 1.4).min(0.85);
                                                g_in_mid = (g_in_mid + boost * (1.0 - g_in_mid))
                                                    .clamp(0.0, 1.0);
                                            }
                                            if rms_a > 0.14 && rms_b > 0.14 {
                                                let clash = ((rms_a.min(rms_b) - 0.14) / 0.24)
                                                    .clamp(0.0, 1.0)
                                                    * t;
                                                g_out_mid *= 1.0 - 0.35 * clash;
                                            }

                                            lp_a_l += (l - lp_a_l) * cf_lp_alpha;
                                            lp_a_r += (r - lp_a_r) * cf_lp_alpha;
                                            let hi_a_l = l - lp_a_l;
                                            let hi_a_r = r - lp_a_r;

                                            lp_b_l += (nb_l - lp_b_l) * cf_lp_alpha;
                                            lp_b_r += (nb_r - lp_b_r) * cf_lp_alpha;
                                            let hi_b_l = nb_l - lp_b_l;
                                            let hi_b_r = nb_r - lp_b_r;

                                            let g_out_lo_swap = ((t / 0.58).clamp(0.0, 1.0)
                                                * std::f32::consts::FRAC_PI_2)
                                                .cos();
                                            let g_out_lo = g_out_mid * (1.0 - cf_bass_swap)
                                                + g_out_lo_swap * cf_bass_swap;
                                            let g_in_lo = if cf_in_fade_ratio <= 0.01 {
                                                g_in_mid
                                            } else {
                                                let g_in_lo_swap = (((t - 0.30) / 0.58)
                                                    .clamp(0.0, 1.0)
                                                    * std::f32::consts::FRAC_PI_2)
                                                    .sin();
                                                g_in_mid * (1.0 - cf_bass_swap)
                                                    + g_in_lo_swap * cf_bass_swap
                                            };

                                            last_cf_in_gain = g_in_mid * next_sc_rel;
                                            l = (hi_a_l * g_out_mid + lp_a_l * g_out_lo)
                                                + (hi_b_l * g_in_mid + lp_b_l * g_in_lo);
                                            r = (hi_a_r * g_out_mid + lp_a_r * g_out_lo)
                                                + (hi_b_r * g_in_mid + lp_b_r * g_in_lo);
                                        }
                                    } else {
                                        l *= g_out_mid;
                                        r *= g_out_mid;
                                    }
                                }

                                (l, r) = eq_proc.process_stereo(&cb_shared.eq, target_rate, l, r);
                                mono_tap[f] = 0.5 * (l + r);
                                if cast_active {
                                    let cast_gain = smooth_sc * gate_gain;
                                    let (cl, cr) = if use_soft_knee {
                                        (
                                            soft_clip_crossfade(l * cast_gain),
                                            soft_clip_crossfade(r * cast_gain),
                                        )
                                    } else {
                                        (
                                            (l * cast_gain).clamp(-1.0, 1.0),
                                            (r * cast_gain).clamp(-1.0, 1.0),
                                        )
                                    };
                                    cb_shared.cast_tap.push_stereo_f32(cl, cr);
                                    (0.0, 0.0)
                                } else {
                                    let gain = smooth_vol * smooth_sc * gate_gain;
                                    if use_soft_knee {
                                        (soft_clip_crossfade(l * gain), soft_clip_crossfade(r * gain))
                                    } else {
                                        ((l * gain).clamp(-1.0, 1.0), (r * gain).clamp(-1.0, 1.0))
                                    }
                                }
                            };
                            if bit_perfect && cast_active {
                                cb_shared.cast_tap.push_stereo_f32(out_l, out_r);
                            }
                            let (local_l, local_r) = if cast_active { (0.0, 0.0) } else { (out_l, out_r) };
                            last_l = local_l;
                            last_r = local_r;

                            write_out_frame(out, base, channels, local_l, local_r);
                        } else {
                            last_l *= 0.985;
                            last_r *= 0.985;
                            gate_gain = 0.0;
                            mono_tap[f] = 0.0;
                            if cast_active {
                                cb_shared.cast_tap.push_stereo_f32(0.0, 0.0);
                                write_out_frame(out, base, channels, 0.0, 0.0);
                            } else {
                                write_out_frame(out, base, channels, last_l, last_r);
                            }
                        }
                    }
                    }

                    if let Some(lanes) = backdrop_loudness
                        .ingest_mono(&mono_tap[..frames_needed], target_rate as f64)
                    {
                        crate::loudness::publish(lanes);
                    }

                    if popped < frames_needed && !eof {
                        cb_shared.underrun_events.fetch_add(1, Ordering::Relaxed);
                        if cb_shared.sing.is_enabled() && cur_ring.is_empty() {
                            cb_shared.seeking.store(true, Ordering::SeqCst);
                        }
                    }
                    if promoted_during_cb {
                        cb_shared
                            .played_frames
                            .store(post_promote_played, Ordering::Relaxed);
                    } else if popped > 0 {
                        cb_shared
                            .played_frames
                            .fetch_add(popped as u64, Ordering::Relaxed);
                    }

                    out_frame_offset += frames_needed;
                }
            },
            err_cb,
            None,
        )
        .map_err(|e| format!("build_output_stream failed: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("stream.play failed: {e}"))?;
    let dev_label = device
        .id()
        .map(|id| id.to_string())
        .unwrap_or_else(|_| format!("{device}"));
    eprintln!(
        "[amuseic-audio] output stream active: device={} hw_rate={} Hz ch={} buf={:?} (requested={} Hz, rate_matched={})",
        dev_label,
        target_rate,
        channels,
        buf_desc,
        desired_rate,
        desired_rate == 0 || target_rate == desired_rate
    );
    Ok(stream)
}

enum AudioThreadCmd {
    SetSampleRate {
        desired_sr: u32,
        reply_tx: std::sync::mpsc::SyncSender<u32>,
    },
    EnsureActive {
        reply_tx: std::sync::mpsc::SyncSender<u32>,
    },
}

// Keep `cpal::Stream` owned on a dedicated OS audio thread for CoreAudio thread safety.
struct AudioDeviceThread {
    sample_rate: u32,
    available: bool,
    explicit_headless: bool,
    cmd_tx: Option<std::sync::mpsc::Sender<AudioThreadCmd>>,
}

impl AudioDeviceThread {
    fn spawn(shared: Arc<SharedAudio>, initial_desired_rate: u32) -> Self {
        let headless = std::env::var("AMUSEIC_HEADLESS_AUDIO")
            .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        if headless {
            shared.headless_clock.store(true, Ordering::SeqCst);
            shared.out_sample_rate.store(48_000, Ordering::SeqCst);
            return Self {
                sample_rate: 48_000,
                available: false,
                explicit_headless: true,
                cmd_tx: None,
            };
        }

        let (tx, rx) = std::sync::mpsc::sync_channel::<(u32, bool)>(1);
        let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<AudioThreadCmd>();
        let thread_shared = Arc::clone(&shared);
        let spawn_res = std::thread::Builder::new()
            .name("amuseic-cpal-audio".into())
            .spawn(move || {
                let shared = thread_shared;
                let host = cpal::default_host();
                let stream_errored = Arc::new(AtomicBool::new(false));
                let callback_ticks = Arc::new(AtomicU64::new(0));

                let mut current_stream: Option<cpal::Stream> = None;
                let mut current_sr: u32 = 48_000;
                let mut desired_sr_pref: u32 = initial_desired_rate;
                let mut active_device_id: Option<cpal::DeviceId> = None;
                #[allow(unused_assignments)]
                let mut active_default_rate: u32 = 0;
                let mut last_ticks: u64 = 0;
                let mut last_tick_advance = Instant::now();
                let mut last_retry = Instant::now() - Duration::from_secs(5);
                let mut last_device_poll = Instant::now();
                let mut was_playing = false;

                let open_default_stream = |req_sr: u32,
                                           reason: &str,
                                           current_stream: &mut Option<cpal::Stream>,
                                           current_sr: &mut u32,
                                           active_device_id: &mut Option<cpal::DeviceId>,
                                           active_default_rate: &mut u32,
                                           last_ticks: &mut u64,
                                           last_tick_advance: &mut Instant|
                 -> bool {
                    let had_stream = current_stream.take().is_some();
                    #[cfg(target_os = "macos")]
                    if had_stream {
                        // Give CoreAudio a brief window to tear down the prior AudioUnit
                        // before re-opening or changing devices on macOS 15 Sequoia.
                        std::thread::sleep(Duration::from_millis(40));
                    }
                    let Some(device) = host.default_output_device() else {
                        tracing::warn!("no default output device available ({reason})");
                        *active_device_id = None;
                        *active_default_rate = 0;
                        shared.headless_clock.store(true, Ordering::SeqCst);
                        return false;
                    };
                    let dev_id = device.id().ok();
                    let dev_default_sr = device
                        .default_output_config()
                        .map(|c| c.sample_rate())
                        .unwrap_or(0);
                    if let Some((stream, actual_sr)) = build_output_stream_for_rate(
                        &device,
                        req_sr,
                        &shared,
                        &stream_errored,
                        &callback_ticks,
                    ) {
                        if had_stream && actual_sr != *current_sr && !shared.headless_clock.load(Ordering::Relaxed) {
                            let cur_ms = shared.current_clock_ms();
                            shared.reset_clock(cur_ms);
                        }
                        *current_stream = Some(stream);
                        *current_sr = actual_sr;
                        *active_device_id = dev_id;
                        *active_default_rate = dev_default_sr;
                        *last_ticks = callback_ticks.load(Ordering::Relaxed);
                        *last_tick_advance = Instant::now();
                        shared.out_sample_rate.store(actual_sr, Ordering::SeqCst);
                        shared.headless_clock.store(false, Ordering::SeqCst);
                        true
                    } else {
                        tracing::warn!("failed to open audio output stream ({reason})");
                        *active_device_id = None;
                        *active_default_rate = 0;
                        shared.headless_clock.store(true, Ordering::SeqCst);
                        false
                    }
                };

                let _ = open_default_stream(
                    initial_desired_rate,
                    "initial-open",
                    &mut current_stream,
                    &mut current_sr,
                    &mut active_device_id,
                    &mut active_default_rate,
                    &mut last_ticks,
                    &mut last_tick_advance,
                );
                if current_stream.is_none() {
                    shared.out_sample_rate.store(current_sr, Ordering::SeqCst);
                }
                // Keep the audio thread alive even if no device was ready at startup
                // so it can automatically attach as soon as an output device appears.
                let _ = tx.send((current_sr, true));

                while !shared.shutdown.load(Ordering::Relaxed) {
                    match cmd_rx.recv_timeout(Duration::from_millis(250)) {
                        Ok(AudioThreadCmd::SetSampleRate {
                            desired_sr,
                            reply_tx,
                        }) => {
                            desired_sr_pref = desired_sr;
                            let errored = stream_errored.swap(false, Ordering::AcqRel);
                            let dev_changed = match host.default_output_device() {
                                Some(ref dev) => {
                                    let new_id = dev.id().ok();
                                    new_id.is_some() && new_id != active_device_id
                                }
                                None => current_stream.is_some(),
                            };
                            let need_rate_switch = should_match_hw_sample_rate(&shared)
                                && desired_sr >= 44_100
                                && desired_sr != current_sr
                                && host.default_output_device().is_some_and(|dev| {
                                    let default_ch = dev
                                        .default_output_config()
                                        .map(|c| c.channels())
                                        .unwrap_or(2);
                                    dev.supported_output_configs().ok().is_some_and(
                                        |mut configs| {
                                            configs.any(|r| {
                                                r.sample_format() == cpal::SampleFormat::F32
                                                    && r.channels() == default_ch
                                                    && r.min_sample_rate() <= desired_sr
                                                    && desired_sr <= r.max_sample_rate()
                                            })
                                        },
                                    )
                                });
                            if current_stream.is_none() || errored || dev_changed || need_rate_switch {
                                let _ = open_default_stream(
                                    desired_sr,
                                    "set-sample-rate",
                                    &mut current_stream,
                                    &mut current_sr,
                                    &mut active_device_id,
                                    &mut active_default_rate,
                                    &mut last_ticks,
                                    &mut last_tick_advance,
                                );
                            }
                            let _ = reply_tx.send(current_sr);
                        }
                        Ok(AudioThreadCmd::EnsureActive { reply_tx }) => {
                            let errored = stream_errored.swap(false, Ordering::AcqRel);
                            let mut need_rebuild = current_stream.is_none() || errored;
                            if !need_rebuild {
                                if let Some(dev) = host.default_output_device() {
                                    let new_id = dev.id().ok();
                                    if new_id.is_some() && new_id != active_device_id {
                                        need_rebuild = true;
                                    } else {
                                        #[cfg(target_os = "macos")]
                                        if !should_match_hw_sample_rate(&shared) {
                                            let cur_def_sr = dev
                                                .default_output_config()
                                                .map(|c| c.sample_rate())
                                                .unwrap_or(0);
                                            if cur_def_sr > 0 && cur_def_sr != active_default_rate {
                                                need_rebuild = true;
                                            }
                                        }
                                    }
                                } else {
                                    need_rebuild = true;
                                }
                            }
                            if need_rebuild {
                                let _ = open_default_stream(
                                    desired_sr_pref,
                                    "ensure-active",
                                    &mut current_stream,
                                    &mut current_sr,
                                    &mut active_device_id,
                                    &mut active_default_rate,
                                    &mut last_ticks,
                                    &mut last_tick_advance,
                                );
                            } else {
                                last_ticks = callback_ticks.load(Ordering::Relaxed);
                                last_tick_advance = Instant::now();
                            }
                            let _ = reply_tx.send(current_sr);
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                            // 1. Recover immediately if cpal reported a stream error.
                            if stream_errored.swap(false, Ordering::AcqRel) {
                                eprintln!(
                                    "[amuseic-audio] recovering from output stream error; rebuilding stream"
                                );
                                let _ = open_default_stream(
                                    desired_sr_pref,
                                    "stream-error",
                                    &mut current_stream,
                                    &mut current_sr,
                                    &mut active_device_id,
                                    &mut active_default_rate,
                                    &mut last_ticks,
                                    &mut last_tick_advance,
                                );
                                last_retry = Instant::now();
                                last_device_poll = Instant::now();
                                continue;
                            }

                            // 2. Periodically retry if no output stream is currently active.
                            if current_stream.is_none() {
                                if last_retry.elapsed() >= Duration::from_secs(1) {
                                    last_retry = Instant::now();
                                    let _ = open_default_stream(
                                        desired_sr_pref,
                                        "retry-open",
                                        &mut current_stream,
                                        &mut current_sr,
                                        &mut active_device_id,
                                        &mut active_default_rate,
                                        &mut last_ticks,
                                        &mut last_tick_advance,
                                    );
                                }
                                continue;
                            }

                            // 3. Detect macOS/OS default output device changes (AirPods,
                            //    headphones, HDMI/DisplayPort, Control Center switch) and
                            //    external CoreAudio nominal sample-rate changes.
                            if last_device_poll.elapsed() >= Duration::from_millis(500) {
                                last_device_poll = Instant::now();
                                match host.default_output_device() {
                                    Some(dev) => {
                                        let new_id = dev.id().ok();
                                        let device_switched =
                                            new_id.is_some() && new_id != active_device_id;
                                        #[cfg(target_os = "macos")]
                                        let rate_changed_externally =
                                            !should_match_hw_sample_rate(&shared)
                                                && dev
                                                    .default_output_config()
                                                    .map(|c| c.sample_rate())
                                                    .is_ok_and(|sr| {
                                                        sr > 0 && sr != active_default_rate
                                                    });
                                        #[cfg(not(target_os = "macos"))]
                                        let rate_changed_externally = { let _ = active_default_rate; false };

                                        if device_switched || rate_changed_externally {
                                            eprintln!(
                                                "[amuseic-audio] default output device or hardware rate changed; rebuilding stream"
                                            );
                                            let _ = open_default_stream(
                                                desired_sr_pref,
                                                if device_switched {
                                                    "device-changed"
                                                } else {
                                                    "hw-rate-changed"
                                                },
                                                &mut current_stream,
                                                &mut current_sr,
                                                &mut active_device_id,
                                                &mut active_default_rate,
                                                &mut last_ticks,
                                                &mut last_tick_advance,
                                            );
                                            continue;
                                        }
                                    }
                                    None => {
                                        eprintln!(
                                            "[amuseic-audio] default output device disappeared; releasing stream"
                                        );
                                        drop(current_stream.take());
                                        active_device_id = None;
                                        active_default_rate = 0;
                                        shared.headless_clock.store(true, Ordering::SeqCst);
                                        last_retry = Instant::now();
                                        continue;
                                    }
                                }
                            }

                            // 4. Watchdog for silent CoreAudio callback stalls (no error
                            //    callback fired, e.g. after sleep/wake or Sequoia HAL glitch).
                            let is_playing = !shared.paused.load(Ordering::Relaxed)
                                && u8_to_state(shared.state.load(Ordering::Relaxed))
                                    == BackendState::Playing;
                            if is_playing {
                                let cur_ticks = callback_ticks.load(Ordering::Relaxed);
                                if !was_playing || cur_ticks != last_ticks {
                                    last_ticks = cur_ticks;
                                    last_tick_advance = Instant::now();
                                } else if last_tick_advance.elapsed() >= Duration::from_millis(1500)
                                {
                                    eprintln!(
                                        "[amuseic-audio] output stream stalled (no audio callbacks for >=1500ms); rebuilding stream"
                                    );
                                    let _ = open_default_stream(
                                        desired_sr_pref,
                                        "callback-stall",
                                        &mut current_stream,
                                        &mut current_sr,
                                        &mut active_device_id,
                                        &mut active_default_rate,
                                        &mut last_ticks,
                                        &mut last_tick_advance,
                                    );
                                }
                            }
                            was_playing = is_playing;
                        }
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
                drop(current_stream);
            });

        if spawn_res.is_err() {
            shared.headless_clock.store(true, Ordering::SeqCst);
            shared.out_sample_rate.store(48_000, Ordering::SeqCst);
            return Self {
                sample_rate: 48_000,
                available: false,
                explicit_headless: false,
                cmd_tx: None,
            };
        }

        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok((sample_rate, available)) => Self {
                sample_rate,
                available,
                explicit_headless: false,
                cmd_tx: if available { Some(cmd_tx) } else { None },
            },
            Err(_) => {
                shared.headless_clock.store(true, Ordering::SeqCst);
                shared.out_sample_rate.store(48_000, Ordering::SeqCst);
                Self {
                    sample_rate: 48_000,
                    available: false,
                    explicit_headless: false,
                    cmd_tx: None,
                }
            }
        }
    }

    fn set_sample_rate(&mut self, desired_rate: u32) -> u32 {
        if !self.available || desired_rate < 44_100 {
            return self.sample_rate;
        }
        let Some(ref tx) = self.cmd_tx else {
            return self.sample_rate;
        };
        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel::<u32>(1);
        if tx
            .send(AudioThreadCmd::SetSampleRate {
                desired_sr: desired_rate,
                reply_tx,
            })
            .is_ok()
        {
            if let Ok(actual) = reply_rx.recv_timeout(Duration::from_secs(3)) {
                self.sample_rate = actual;
            }
        }
        self.sample_rate
    }

    fn ensure_active(&mut self) -> u32 {
        if !self.available {
            return self.sample_rate;
        }
        let Some(ref tx) = self.cmd_tx else {
            return self.sample_rate;
        };
        let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel::<u32>(1);
        if tx.send(AudioThreadCmd::EnsureActive { reply_tx }).is_ok() {
            if let Ok(actual) = reply_rx.recv_timeout(Duration::from_secs(3)) {
                self.sample_rate = actual;
            }
        }
        self.sample_rate
    }
}

pub struct NativeHlsBackend {
    http: Client,
    shared: Arc<SharedAudio>,
    device: Mutex<Option<AudioDeviceThread>>,
    cdm: Arc<WidevineCdmManager>,
    fairplay: Arc<FairPlayCdmManager>,
}

impl Drop for NativeHlsBackend {
    fn drop(&mut self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        self.shared.sing_pipe_cv.notify_all();
        self.shared.sing_pipe_space_cv.notify_all();
    }
}

impl Default for NativeHlsBackend {
    fn default() -> Self {
        Self::new(Client::new())
    }
}

impl NativeHlsBackend {
    pub fn new(http: Client) -> Self {
        let cdm = Arc::new(WidevineCdmManager::new());
        let _ = cdm.auto_load_default();
        let sing = Arc::new(SingModeEngine::new());
        let (events, _) = broadcast::channel(256);
        let shared = Arc::new(SharedAudio {
            state: AtomicU8::new(state_to_u8(BackendState::Idle)),
            paused: AtomicBool::new(true),
            seeking: AtomicBool::new(false),
            decode_eof: AtomicBool::new(false),
            decoder_alive: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            volume: AtomicU32::new(0.8f32.to_bits()),
            position_ms: AtomicU64::new(0),
            anchor_pos_ms: AtomicU64::new(0),
            played_frames: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            generation: AtomicU64::new(0),
            out_sample_rate: AtomicU32::new(48_000),
            src_sample_rate: AtomicU32::new(0),
            rings: [
                SpscFrameRing::with_capacity(RING_CAPACITY_FRAMES),
                SpscFrameRing::with_capacity(RING_CAPACITY_FRAMES),
            ],
            active_ring_idx: AtomicUsize::new(0),
            ring_frames: AtomicUsize::new(0),
            ring_epoch: AtomicU64::new(1),
            sing_pipe: Mutex::new(SingPipeState {
                epoch: 1,
                pcm_44100: VecDeque::new(),
                eof: false,
            }),
            sing_pipe_cv: Condvar::new(),
            sing_pipe_space_cv: Condvar::new(),
            sing_epoch: AtomicU64::new(1),
            sing: Arc::clone(&sing),
            eq: SharedEqEngine::new(),
            events,
            current_source: Mutex::new(None),
            rt_handle: Mutex::new(None),
            current_format: Mutex::new(AudioFormat::Unknown),
            current_meta: Mutex::new(MediaMetadata::default()),
            seek_request_ms: Mutex::new(None),
            seek_seq: AtomicU64::new(0),
            headless_clock: AtomicBool::new(false),
            gapless_enabled: AtomicBool::new(true),
            crossfade_mode: AtomicU8::new(1),
            crossfade_manual_ms: AtomicU64::new(5000),
            next_ring_frames: AtomicUsize::new(0),
            next_ready: AtomicBool::new(false),
            next_decode_eof: AtomicBool::new(false),
            promoted_next_gen: AtomicU64::new(0),
            next_gen: AtomicU64::new(0),
            next_crossfade_ms: AtomicU64::new(0),
            next_crossfade_start_ms: AtomicU64::new(0),
            next_crossfade_curve: AtomicU8::new(0),
            active_crossfade_curve: AtomicU8::new(0),
            next_cf_out_exp: AtomicU32::new(1.0f32.to_bits()),
            next_cf_in_exp: AtomicU32::new(1.0f32.to_bits()),
            next_cf_in_fade_ratio: AtomicU32::new(1.0f32.to_bits()),
            next_cf_bass_swap: AtomicU32::new(0.75f32.to_bits()),
            next_cf_rel_gain: AtomicU32::new(1.0f32.to_bits()),
            active_cf_out_exp: AtomicU32::new(1.0f32.to_bits()),
            active_cf_in_exp: AtomicU32::new(1.0f32.to_bits()),
            active_cf_in_fade_ratio: AtomicU32::new(1.0f32.to_bits()),
            active_cf_bass_swap: AtomicU32::new(0.75f32.to_bits()),
            active_cf_rel_gain: AtomicU32::new(1.0f32.to_bits()),
            next_allow_tail_overlap: AtomicBool::new(false),
            next_duration_ms: AtomicU64::new(0),
            next_src_sample_rate: AtomicU32::new(0),
            next_format: Mutex::new(AudioFormat::Unknown),
            next_meta: Mutex::new(MediaMetadata::default()),
            next_source: Mutex::new(None),
            crossfade_active: AtomicBool::new(false),
            crossfade_frame: AtomicU64::new(0),
            crossfade_total_frames: AtomicU64::new(0),
            next_elapsed_frames: AtomicU64::new(0),
            next_trimmed_frames: AtomicU64::new(0),
            next_intro_quiet: AtomicBool::new(false),
            natural_overlap: AtomicBool::new(false),
            transition_pending: AtomicBool::new(false),
            underrun_events: AtomicU64::new(0),
            sound_check_enabled: AtomicBool::new(false),
            passthrough_enabled: AtomicBool::new(
                std::env::var("AMUSEIC_DOLBY_PASSTHROUGH").is_ok_and(|v| v == "1"),
            ),
            passthrough_active: AtomicBool::new(false),
            current_loudness_db: AtomicU32::new(f32::NAN.to_bits()),
            next_loudness_db: AtomicU32::new(f32::NAN.to_bits()),
            sound_check_track_seq: AtomicU64::new(0),
            cast_tap: Arc::new(crate::cast::CastAudioTap::new(48_000)),
        });

        spawn_sing_worker(Arc::clone(&shared));

        let ticker_shared = Arc::clone(&shared);
        tokio::spawn(async move {
            let mut last_tick = Instant::now();
            let mut last_logged_underruns = 0u64;
            loop {
                tokio::time::sleep(Duration::from_millis(50)).await;
                if ticker_shared.shutdown.load(Ordering::Relaxed) {
                    return;
                }
                let now = Instant::now();
                let dt_ms = now.duration_since(last_tick).as_millis() as u64;
                last_tick = now;

                if u8_to_state(ticker_shared.state.load(Ordering::Relaxed)) != BackendState::Playing
                    || ticker_shared.paused.load(Ordering::Relaxed)
                    || ticker_shared.seeking.load(Ordering::Relaxed)
                {
                    continue;
                }

                let cur_underruns = ticker_shared.underrun_events.load(Ordering::Relaxed);
                if cur_underruns != last_logged_underruns {
                    let delta = cur_underruns.saturating_sub(last_logged_underruns);
                    last_logged_underruns = cur_underruns;
                    eprintln!(
                        "[amuseic-audio] buffer underrun (+{} callbacks, total={}, ring_frames={}, sing={})",
                        delta,
                        cur_underruns,
                        ticker_shared.ring_frames.load(Ordering::Relaxed),
                        ticker_shared.sing.is_enabled()
                    );
                }

                if ticker_shared
                    .transition_pending
                    .swap(false, Ordering::SeqCst)
                {
                    if let (Ok(mut cf), Ok(nf)) = (
                        ticker_shared.current_format.lock(),
                        ticker_shared.next_format.lock(),
                    ) {
                        *cf = *nf;
                    }
                    if let (Ok(mut cm), Ok(nm)) = (
                        ticker_shared.current_meta.lock(),
                        ticker_shared.next_meta.lock(),
                    ) {
                        *cm = nm.clone();
                    }
                    if let (Ok(mut cs), Ok(mut ns)) = (
                        ticker_shared.current_source.lock(),
                        ticker_shared.next_source.lock(),
                    ) {
                        *cs = ns.take();
                    }
                    if let Ok(mut pipe) = ticker_shared.sing_pipe.lock() {
                        pipe.epoch = ticker_shared.sing_epoch.load(Ordering::SeqCst);
                        pipe.pcm_44100.clear();
                        pipe.eof = false;
                    }
                    let fmt = ticker_shared
                        .current_format
                        .lock()
                        .map(|f| *f)
                        .unwrap_or(AudioFormat::Unknown);
                    let next_dur = ticker_shared.duration_ms.load(Ordering::Relaxed);
                    let next_pos = ticker_shared.current_clock_ms();
                    let _ = ticker_shared.events.send(PlaybackEvent::NextTrackStarted {
                        format: fmt,
                        duration_ms: next_dur,
                        position_ms: next_pos,
                    });
                }

                let dur = ticker_shared.duration_ms.load(Ordering::Relaxed);
                let pos = if ticker_shared.headless_clock.load(Ordering::Relaxed) {
                    ticker_shared
                        .position_ms
                        .fetch_add(dt_ms, Ordering::Relaxed)
                        .saturating_add(dt_ms)
                } else {
                    let computed = ticker_shared.current_clock_ms();
                    ticker_shared.position_ms.store(computed, Ordering::Relaxed);
                    computed
                };
                let buf_empty = ticker_shared.ring_frames.load(Ordering::Acquire) == 0;
                let eof = ticker_shared.decode_eof.load(Ordering::Relaxed);

                if (eof && buf_empty && pos >= 300) || (dur > 0 && pos >= dur) {
                    if dur > 0 {
                        ticker_shared.position_ms.store(dur, Ordering::Relaxed);
                    }
                    ticker_shared.paused.store(true, Ordering::Relaxed);
                    ticker_shared.set_state(BackendState::Ended);
                    let _ = ticker_shared.events.send(PlaybackEvent::TrackEnded);
                } else {
                    let _ = ticker_shared.events.send(PlaybackEvent::PositionUpdated {
                        position_ms: pos.min(if dur > 0 { dur } else { pos }),
                        duration_ms: dur,
                    });
                }
            }
        });

        Self {
            http,
            shared,
            device: Mutex::new(None),
            cdm,
            fairplay: Arc::new(FairPlayCdmManager::new()),
        }
    }

    pub fn cdm(&self) -> &Arc<WidevineCdmManager> {
        &self.cdm
    }

    pub fn fairplay_cdm(&self) -> &Arc<FairPlayCdmManager> {
        &self.fairplay
    }

    pub fn set_fairplay_provider(&self, provider: Option<Arc<dyn FairPlayKeyProvider>>) {
        self.fairplay.set_provider(provider);
    }

    pub fn sing_engine(&self) -> &SharedSingEngine {
        &self.shared.sing
    }

    pub fn cast_tap(&self) -> Arc<crate::cast::CastAudioTap> {
        Arc::clone(&self.shared.cast_tap)
    }

    /// Returns the currently loaded decrypted audio source for zero-transcode
    /// direct proxy casting (used when Sing Mode is off).
    pub fn current_cast_source(&self) -> Option<crate::cast::CastDirectSource> {
        let src = self.shared.current_source.lock().ok()?.clone()?;
        let fmt = self
            .shared
            .current_format
            .lock()
            .map(|f| *f)
            .unwrap_or(AudioFormat::Unknown);
        match src {
            ActiveDecodeSource::Progressive(bytes) => {
                let (content_type, ext) = match fmt {
                    AudioFormat::Mp3 => ("audio/mpeg", "mp3"),
                    AudioFormat::Flac => ("audio/flac", "flac"),
                    AudioFormat::Pcm => ("audio/wav", "wav"),
                    _ => ("audio/mp4", "m4a"),
                };
                Some(crate::cast::CastDirectSource::Progressive {
                    bytes,
                    content_type,
                    ext,
                })
            }
            ActiveDecodeSource::Segmented(seg) => Some(crate::cast::CastDirectSource::Hls(
                seg as Arc<dyn crate::cast::CastHlsSource>,
            )),
            ActiveDecodeSource::LiveIcy {
                url, content_type, ..
            } => Some(crate::cast::CastDirectSource::DirectUrl {
                url,
                content_type,
                is_live: true,
            }),
        }
    }

    pub fn register_sing_model_path(&self, path: &std::path::Path) -> Result<(), PlaybackError> {
        self.shared.sing.register_model_path(path)
    }

    pub fn load_sing_model(&self, path: &std::path::Path) -> Result<(), PlaybackError> {
        self.shared.sing.load_model(path)
    }

    pub fn set_sing_enabled(&self, enabled: bool) {
        let was_enabled = self.shared.sing.is_enabled();
        if was_enabled == enabled {
            return;
        }
        self.shared.sing.set_enabled(enabled);
        if enabled && !self.shared.sing.is_enabled() {
            return;
        }

        let new_epoch = self
            .shared
            .sing_epoch
            .fetch_add(1, Ordering::SeqCst)
            .wrapping_add(1);
        if let Ok(mut pipe) = self.shared.sing_pipe.lock() {
            pipe.epoch = new_epoch;
            pipe.pcm_44100.clear();
            pipe.eof = false;
        }
        self.shared.sing_pipe_cv.notify_all();
        self.shared.sing_pipe_space_cv.notify_all();

        let dur = self.shared.duration_ms.load(Ordering::Relaxed);
        let active_src = self
            .shared
            .current_source
            .lock()
            .ok()
            .and_then(|g| g.clone());
        let st = u8_to_state(self.shared.state.load(Ordering::Relaxed));
        if dur > 0
            && active_src.is_some()
            && matches!(st, BackendState::Playing | BackendState::Paused | BackendState::Ready)
        {
            let cur_ms = self.shared.current_clock_ms().min(dur);
            self.shared.seeking.store(true, Ordering::SeqCst);
            self.shared.seek_seq.fetch_add(1, Ordering::SeqCst);
            self.shared.clear_samples();
            self.shared.reset_clock(cur_ms);
            if !self.shared.decoder_alive.load(Ordering::SeqCst) {
                if let (Some(src), Some(rh)) = (
                    active_src,
                    self.shared.rt_handle.lock().ok().and_then(|g| g.clone()),
                ) {
                    let next_gen = self
                        .shared
                        .generation
                        .fetch_add(1, Ordering::SeqCst)
                        .wrapping_add(1);
                    self.shared.decode_eof.store(false, Ordering::SeqCst);
                    self.spawn_decode_loop(src, next_gen, cur_ms, rh);
                }
            } else if let Ok(mut sr) = self.shared.seek_request_ms.lock() {
                *sr = Some(cur_ms);
            }
        }
    }

    pub fn clear_sing_model(&self) {
        self.shared.sing.clear_model();
    }

    pub fn set_sing_backend_mode(&self, mode: crate::sing::SingBackendMode) {
        self.shared.sing.set_backend_mode(mode);
    }

    pub fn set_sing_model_kind(&self, kind: crate::sing::SingModelKind) {
        self.shared.sing.set_model_kind(kind);
    }

    pub fn set_vocal_level(&self, level: f32) {
        self.shared.sing.set_vocal_level(level);
    }

    fn ensure_device_for_rate(&self, desired_rate: u32) -> u32 {
        if let Ok(mut guard) = self.device.lock() {
            let need_respawn = guard
                .as_ref()
                .is_some_and(|d| !d.available && !d.explicit_headless);
            if need_respawn {
                *guard = None;
            }
            if let Some(d) = guard.as_mut() {
                if desired_rate >= 44_100 {
                    return d.set_sample_rate(desired_rate);
                }
                return d.ensure_active();
            }
            let spawned = AudioDeviceThread::spawn(Arc::clone(&self.shared), desired_rate);
            let sr = spawned.sample_rate;
            *guard = Some(spawned);
            return sr;
        }
        48_000
    }

    fn spawn_decode_loop(
        &self,
        source: ActiveDecodeSource,
        gen_id: u64,
        start_ms: u64,
        rt_handle: tokio::runtime::Handle,
    ) {
        let shared = Arc::clone(&self.shared);
        let out_rate = shared.out_sample_rate.load(Ordering::Relaxed).max(8_000);
        shared.promoted_next_gen.store(0, Ordering::SeqCst);
        shared.decoder_alive.store(true, Ordering::SeqCst);
        std::thread::Builder::new()
            .name(format!("amuseic-decode-{gen_id}"))
            .spawn(move || {
                match source {
                    ActiveDecodeSource::Progressive(bytes) => {
                        run_symphonia_decoder(
                            Arc::clone(&shared),
                            bytes,
                            gen_id,
                            out_rate,
                            start_ms,
                        );
                    }
                    ActiveDecodeSource::Segmented(stream) => {
                        let handled = shared.passthrough_active.load(Ordering::SeqCst)
                            && run_passthrough_hls_decoder(
                                Arc::clone(&shared),
                                Arc::clone(&stream),
                                gen_id,
                                out_rate,
                                start_ms,
                                rt_handle.clone(),
                            );
                        if !handled {
                            run_streaming_hls_decoder(
                                Arc::clone(&shared),
                                stream,
                                gen_id,
                                out_rate,
                                start_ms,
                                rt_handle,
                            );
                        }
                    }
                    ActiveDecodeSource::LiveIcy {
                        url,
                        content_type,
                        http,
                    } => {
                        run_live_icy_decoder(
                            Arc::clone(&shared),
                            http,
                            url,
                            content_type,
                            gen_id,
                            out_rate,
                            rt_handle,
                        );
                    }
                }
                if shared.is_primary_gen_active(gen_id) {
                    shared.decoder_alive.store(false, Ordering::SeqCst);
                }
            })
            .ok();
    }

    fn spawn_next_decode_loop(
        &self,
        source: ActiveDecodeSource,
        active_gen: u64,
        next_gen: u64,
        rt_handle: tokio::runtime::Handle,
    ) {
        let shared = Arc::clone(&self.shared);
        let out_rate = shared.out_sample_rate.load(Ordering::Relaxed).max(8_000);
        std::thread::Builder::new()
            .name(format!("amuseic-next-decode-{next_gen}"))
            .spawn(move || {
                run_next_track_decoder(shared, source, active_gen, next_gen, out_rate, rt_handle);
            })
            .ok();
    }
}

fn ensure_sample_buffer(
    sbuf_opt: &mut Option<SampleBuffer<f32>>,
    frames: usize,
    spec: symphonia::core::audio::SignalSpec,
) -> &mut SampleBuffer<f32> {
    let needed_samples = frames.saturating_mul(spec.channels.count().max(1));
    let recreate = match sbuf_opt {
        Some(sb) => sb.capacity() < needed_samples,
        None => true,
    };
    if recreate {
        *sbuf_opt = Some(SampleBuffer::<f32>::new(frames as u64, spec));
    }
    sbuf_opt.as_mut().unwrap()
}

fn push_to_sing_pipe(stereo_44100: &[f32], shared: &SharedAudio) {
    if stereo_44100.is_empty() {
        return;
    }
    let cur_epoch = shared.sing_epoch.load(Ordering::SeqCst);
    if let Ok(mut pipe) = shared.sing_pipe.lock() {
        if pipe.epoch != cur_epoch {
            pipe.epoch = cur_epoch;
            pipe.pcm_44100.clear();
            pipe.eof = false;
        }
        pipe.pcm_44100.extend(stereo_44100.iter().copied());
    }
    shared.sing_pipe_cv.notify_one();
}

fn push_interleaved_to_target(
    raw: &[f32],
    ch: usize,
    rate: u32,
    out_rate: u32,
    resampler: &mut StereoResampler,
    stereo_out: &mut Vec<f32>,
    next_gen: u64,
    shared: &SharedAudio,
) {
    let promoted = shared.promoted_next_gen.load(Ordering::Acquire) == next_gen;
    let target_rate = if promoted && shared.sing.is_enabled() {
        DEMUCS_SAMPLE_RATE
    } else {
        out_rate
    };
    resampler.process_interleaved(raw, ch, rate, target_rate, stereo_out);
    if stereo_out.is_empty() {
        return;
    }
    if promoted {
        if shared.sing.is_enabled() {
            push_to_sing_pipe(stereo_out, shared);
        } else {
            shared.push_stereo_blocking(stereo_out, false);
        }
    } else {
        shared.push_stereo_blocking(stereo_out, true);
    }
}

fn flush_target_resampler(
    resampler: &mut StereoResampler,
    stereo_out: &mut Vec<f32>,
    next_gen: u64,
    shared: &SharedAudio,
) {
    resampler.flush(stereo_out);
    if stereo_out.is_empty() {
        return;
    }
    if shared.promoted_next_gen.load(Ordering::Acquire) == next_gen {
        if shared.sing.is_enabled() {
            push_to_sing_pipe(stereo_out, shared);
        } else {
            shared.push_stereo_blocking(stereo_out, false);
        }
    } else {
        shared.push_stereo_blocking(stereo_out, true);
    }
}

fn run_next_track_decoder(
    shared: Arc<SharedAudio>,
    source: ActiveDecodeSource,
    active_gen: u64,
    next_gen: u64,
    out_rate: u32,
    rt_handle: tokio::runtime::Handle,
) {
    let is_promoted = || shared.promoted_next_gen.load(Ordering::Acquire) == next_gen;
    let still_valid = || {
        !shared.shutdown.load(Ordering::Relaxed)
            && shared.generation.load(Ordering::SeqCst) == active_gen
            && (shared.next_gen.load(Ordering::SeqCst) == next_gen || is_promoted())
    };
    let set_eof = |resampler: &mut StereoResampler, stereo_scratch: &mut Vec<f32>| {
        flush_target_resampler(resampler, stereo_scratch, next_gen, &shared);
        if is_promoted() {
            shared.signal_decode_eof();
        } else {
            shared.next_decode_eof.store(true, Ordering::SeqCst);
        }
    };
    let max_staged_frames = (out_rate as usize) * 14;

    match source {
        ActiveDecodeSource::Progressive(bytes) => {
            let cursor = Cursor::new(ArcBytes(bytes));
            let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
            let Ok(mut probed) = symphonia::default::get_probe().format(
                &Hint::new(),
                mss,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            ) else {
                return;
            };
            let Some(track) = probed.format.default_track() else {
                return;
            };
            let track_id = track.id;
            let params = track.codec_params.clone();
            let src_rate = params.sample_rate.unwrap_or(44_100).max(1);
            let Ok(mut decoder) =
                symphonia::default::get_codecs().make(&params, &DecoderOptions::default())
            else {
                return;
            };
            let mut resampler = StereoResampler::new();
            let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
            let mut stereo_scratch = Vec::new();
            while still_valid() {
                let buffered = if is_promoted() {
                    shared.ring_frames.load(Ordering::Acquire)
                } else {
                    shared.next_ring_frames.load(Ordering::Acquire)
                };
                if buffered >= max_staged_frames {
                    std::thread::sleep(Duration::from_millis(25));
                    continue;
                }
                match probed.format.next_packet() {
                    Ok(pkt) => {
                        if pkt.track_id() != track_id {
                            continue;
                        }
                        if let Ok(decoded) = decoder.decode(&pkt) {
                            let spec = *decoded.spec();
                            let ch = spec.channels.count();
                            let rate = spec.rate.max(src_rate);
                            let sbuf = ensure_sample_buffer(&mut sbuf_opt, decoded.frames(), spec);
                            sbuf.copy_interleaved_ref(decoded);
                            push_interleaved_to_target(
                                sbuf.samples(),
                                ch,
                                rate,
                                out_rate,
                                &mut resampler,
                                &mut stereo_scratch,
                                next_gen,
                                &shared,
                            );
                        }
                    }
                    Err(SymphoniaError::IoError(ref e))
                        if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                    {
                        break;
                    }
                    Err(SymphoniaError::ResetRequired) => {
                        decoder.reset();
                    }
                    Err(_) => break,
                }
            }
            if still_valid() {
                set_eof(&mut resampler, &mut stereo_scratch);
            }
        }
        ActiveDecodeSource::LiveIcy { .. } => return,
        ActiveDecodeSource::Segmented(stream) => {
            let mut resampler = StereoResampler::new();
            let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
            let mut stereo_scratch = Vec::new();
            let mut persistent_decoder: Option<(
                symphonia::core::codecs::CodecType,
                u32,
                Box<dyn symphonia::core::codecs::Decoder>,
            )> = None;
            let mut use_fallback = false;
            let mut seg_idx = 0usize;
            let mut track_pos_us = 0u64;
            loop {
                if !still_valid() {
                    return;
                }
                let seg_count = stream.active_segment_count(use_fallback);
                if seg_idx >= seg_count {
                    break;
                }
                loop {
                    if !still_valid() {
                        return;
                    }
                    let buffered = if is_promoted() {
                        shared.ring_frames.load(Ordering::Acquire)
                    } else {
                        shared.next_ring_frames.load(Ordering::Acquire)
                    };
                    if buffered < max_staged_frames {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                let Ok(fetched) = rt_handle.block_on(stream.get_segment_with_fallback(
                    use_fallback,
                    seg_idx,
                    0,
                    Some(track_pos_us),
                )) else {
                    break;
                };
                use_fallback = fetched.use_fallback;
                let cur_seg_idx = fetched.seg_idx;
                seg_idx = cur_seg_idx + 1;
                let active_init = fetched.init_plain;
                let seg_bytes = fetched.seg_bytes;
                let mut combined = Vec::with_capacity(active_init.len() + seg_bytes.len());
                combined.extend_from_slice(&active_init);
                combined.extend_from_slice(&seg_bytes);
                let cursor = Cursor::new(combined);
                let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
                let Ok(mut probed) = symphonia::default::get_probe().format(
                    &Hint::new(),
                    mss,
                    &FormatOptions::default(),
                    &MetadataOptions::default(),
                ) else {
                    continue;
                };
                let Some(track) = probed.format.default_track() else {
                    continue;
                };
                let track_id = track.id;
                let mut params = track.codec_params.clone();
                if params.codec == CODEC_TYPE_ALAC {
                    if let Some(cfg) = crate::alac::extract_alac_config_from_init(&active_init) {
                        params.sample_rate = Some(cfg.sample_rate);
                    }
                }
                if is_promoted() {
                    let detected = codec_to_audio_format(params.codec);
                    if let Ok(mut f) = shared.current_format.lock() {
                        if *f != detected {
                            *f = detected;
                            let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
                        }
                    }
                }
                let src_rate = params.sample_rate.unwrap_or(44_100).max(1);
                let mut skip_src_frames = fetched.exact_skip_src_frames.unwrap_or_else(|| {
                    if fetched.intra_seek_ms > 0 {
                        (fetched.intra_seek_ms.saturating_mul(u64::from(src_rate))) / 1000
                    } else {
                        0
                    }
                });
                let reuse_ok = persistent_decoder
                    .as_ref()
                    .is_some_and(|(c, sr, _)| *c == params.codec && *sr == src_rate);
                if !reuse_ok {
                    let Ok(mut new_dec) =
                        symphonia::default::get_codecs().make(&params, &DecoderOptions::default())
                    else {
                        continue;
                    };
                    if use_fallback && cur_seg_idx > 0 && params.codec == CODEC_TYPE_AAC {
                        if let Ok(prev_seg) =
                            rt_handle.block_on(stream.get_fallback_segment_by_idx(cur_seg_idx - 1))
                        {
                            prime_decoder_from_prev_segment(&mut new_dec, &active_init, &prev_seg);
                        }
                    }
                    persistent_decoder = Some((params.codec, src_rate, new_dec));
                }
                let decoder = &mut persistent_decoder.as_mut().unwrap().2;
                while still_valid() {
                    match probed.format.next_packet() {
                        Ok(pkt) => {
                            if pkt.track_id() != track_id {
                                continue;
                            }
                            if let Ok(decoded) = decoder.decode(&pkt) {
                                let spec = *decoded.spec();
                                let ch = spec.channels.count();
                                let rate = spec.rate.max(src_rate);
                                let sbuf =
                                    ensure_sample_buffer(&mut sbuf_opt, decoded.frames(), spec);
                                sbuf.copy_interleaved_ref(decoded);
                                let raw = sbuf.samples();
                                let target_rate = if shared.sing.is_enabled() {
                                    DEMUCS_SAMPLE_RATE
                                } else {
                                    out_rate
                                };
                                if skip_src_frames > 0 {
                                    let frames = (raw.len() / ch.max(1)) as u64;
                                    if skip_src_frames >= frames {
                                        skip_src_frames -= frames;
                                        continue;
                                    }
                                    let offset = (skip_src_frames as usize) * ch.max(1);
                                    skip_src_frames = 0;
                                    push_interleaved_to_target(
                                        &raw[offset..],
                                        ch,
                                        rate,
                                        out_rate,
                                        &mut resampler,
                                        &mut stereo_scratch,
                                        next_gen,
                                        &shared,
                                    );
                                } else {
                                    push_interleaved_to_target(
                                        raw,
                                        ch,
                                        rate,
                                        out_rate,
                                        &mut resampler,
                                        &mut stereo_scratch,
                                        next_gen,
                                        &shared,
                                    );
                                }
                                let pushed_frames = (stereo_scratch.len() / 2) as u64;
                                track_pos_us = track_pos_us.saturating_add(
                                    (pushed_frames.saturating_mul(1_000_000))
                                        / u64::from(target_rate.max(1)),
                                );
                            }
                        }
                        Err(SymphoniaError::IoError(ref e))
                            if e.kind() == std::io::ErrorKind::UnexpectedEof =>
                        {
                            break;
                        }
                        Err(SymphoniaError::ResetRequired) => {
                            decoder.reset();
                        }
                        Err(_) => break,
                    }
                }
            }
            if still_valid() {
                set_eof(&mut resampler, &mut stereo_scratch);
            }
        }
    }
}

#[derive(Clone)]
struct ArcBytes(Arc<Vec<u8>>);

impl AsRef<[u8]> for ArcBytes {
    fn as_ref(&self) -> &[u8] {
        self.0.as_slice()
    }
}

fn push_decoded_packet(
    decoded: symphonia::core::audio::AudioBufferRef<'_>,
    out_rate: u32,
    resampler: &mut StereoResampler,
    skip_src_frames: &mut u64,
    sbuf_opt: &mut Option<SampleBuffer<f32>>,
    stereo_scratch: &mut Vec<f32>,
    shared: &SharedAudio,
) -> bool {
    let spec = *decoded.spec();
    let ch = spec.channels.count().max(1);
    let rate = spec.rate.max(1);
    let total_frames = decoded.frames();
    if total_frames == 0 {
        return false;
    }
    let sbuf = ensure_sample_buffer(sbuf_opt, total_frames, spec);
    sbuf.copy_interleaved_ref(decoded);
    push_interleaved_f32(
        sbuf.samples(),
        ch,
        rate,
        out_rate,
        resampler,
        skip_src_frames,
        stereo_scratch,
        shared,
    )
}

fn push_interleaved_f32(
    raw: &[f32],
    ch: usize,
    rate: u32,
    out_rate: u32,
    resampler: &mut StereoResampler,
    skip_src_frames: &mut u64,
    stereo_out: &mut Vec<f32>,
    shared: &SharedAudio,
) -> bool {
    let ch = ch.max(1);
    let rate = rate.max(1);
    let total_frames = raw.len() / ch;
    if total_frames == 0 {
        return false;
    }

    let start_frame = if *skip_src_frames > 0 {
        let to_skip = (*skip_src_frames).min(total_frames as u64) as usize;
        *skip_src_frames -= to_skip as u64;
        if to_skip >= total_frames {
            return false;
        }
        to_skip
    } else {
        0
    };

    let slice = &raw[start_frame * ch..total_frames * ch];
    let sing_on = shared.sing.is_enabled();
    let target_rate = if sing_on {
        DEMUCS_SAMPLE_RATE
    } else {
        out_rate
    };
    resampler.process_interleaved(slice, ch, rate, target_rate, stereo_out);

    if stereo_out.is_empty() {
        return false;
    }
    if sing_on {
        push_to_sing_pipe(stereo_out, shared);
    } else {
        shared.push_stereo_blocking(stereo_out, false);
    }
    true
}

fn flush_decoder_resampler(
    resampler: &mut StereoResampler,
    stereo_out: &mut Vec<f32>,
    shared: &SharedAudio,
) {
    resampler.flush(stereo_out);
    if stereo_out.is_empty() {
        return;
    }
    if shared.sing.is_enabled() {
        push_to_sing_pipe(stereo_out, shared);
    } else {
        shared.push_stereo_blocking(stereo_out, false);
    }
}

/// Primes a newly created AAC decoder with the preceding segment's packets so
/// its MDCT overlap-add state is warm at the start of the target segment.
fn prime_decoder_from_prev_segment(
    decoder: &mut Box<dyn symphonia::core::codecs::Decoder>,
    init_plain: &[u8],
    prev_seg: &[u8],
) {
    let mut combined = Vec::with_capacity(init_plain.len() + prev_seg.len());
    combined.extend_from_slice(init_plain);
    combined.extend_from_slice(prev_seg);
    let cursor = Cursor::new(combined);
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
    let Ok(mut probed) = symphonia::default::get_probe().format(
        &Hint::new(),
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    ) else {
        return;
    };
    let Some(track_id) = probed.format.default_track().map(|t| t.id) else {
        return;
    };
    while let Ok(pkt) = probed.format.next_packet() {
        if pkt.track_id() == track_id {
            let _ = decoder.decode(&pkt);
        }
    }
}

/// Streams AC-3/E-AC-3 access units as IEC 61937 bursts, untouched, for an
/// external decoder (HDMI/S-PDIF receiver). Returns `false` when passthrough
/// could not start, so the caller can fall back to normal decoding.
fn run_passthrough_hls_decoder(
    shared: Arc<SharedAudio>,
    stream: Arc<SegmentedStreamState>,
    gen_id: u64,
    out_rate: u32,
    start_ms: u64,
    rt_handle: tokio::runtime::Handle,
) -> bool {
    let (mut seg_idx, mut intra_seek_ms) = stream.segment_index_for_ms(start_ms);
    let mut local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
    let mut pending_cue_ms: Option<u64> = if start_ms > 0 { Some(start_ms) } else { None };
    let mut resampler = StereoResampler::new();
    let mut scratch = Vec::new();
    let mut verified = false;

    loop {
        if !shared.is_primary_gen_active(gen_id)
            || shared.shutdown.load(Ordering::Relaxed)
        {
            return true;
        }
        if let Ok(mut seek_opt) = shared.seek_request_ms.lock() {
            if let Some(target_ms) = seek_opt.take() {
                local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
                let (idx, intra) = stream.segment_index_for_ms(target_ms);
                seg_idx = idx;
                intra_seek_ms = intra;
                pending_cue_ms = Some(target_ms);
                shared.clear_samples();
                shared.decode_eof.store(false, Ordering::Relaxed);
                shared.reset_clock(target_ms);
            }
        }
        if seg_idx >= stream.segment_count() {
            break;
        }
        let seg_bytes = match rt_handle.block_on(stream.get_segment(seg_idx)) {
            Ok(b) => b,
            Err(err) => {
                eprintln!("[amuseic-audio] passthrough segment {seg_idx} fetch failed: {err}");
                shared.seeking.store(false, Ordering::SeqCst);
                shared.decode_eof.store(true, Ordering::Relaxed);
                return true;
            }
        };
        if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
            continue;
        }
        let mut combined = Vec::with_capacity(stream.init_plain.len() + seg_bytes.len());
        combined.extend_from_slice(&stream.init_plain);
        combined.extend_from_slice(&seg_bytes);
        let Ok(samples) = extract_fmp4_audio_samples(&combined) else {
            seg_idx += 1;
            intra_seek_ms = 0;
            continue;
        };

        // One access unit covers 1536 samples at 48 kHz (32 ms).
        let mut skip_units = (intra_seek_ms.saturating_mul(48_000) / 1000) / 1536;
        intra_seek_ms = 0;
        let mut sought_away = false;
        for raw in samples {
            if !shared.is_primary_gen_active(gen_id) {
                return true;
            }
            if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                sought_away = true;
                break;
            }
            if skip_units > 0 {
                skip_units -= 1;
                continue;
            }
            let Some((layout, burst)) = crate::iec61937::pack_burst(&raw) else {
                continue;
            };
            if !verified {
                if layout.pcm_rate != out_rate {
                    eprintln!(
                        "[amuseic-audio] Dolby passthrough needs {} Hz but device runs at {out_rate} Hz; decoding instead",
                        layout.pcm_rate
                    );
                    shared.passthrough_active.store(false, Ordering::SeqCst);
                    return false;
                }
                eprintln!(
                    "[amuseic-audio] Dolby passthrough active ({} Hz IEC 61937)",
                    layout.pcm_rate
                );
                verified = true;
            }
            if !shared.wait_for_decoder_space(out_rate, gen_id, local_seek_seq) {
                return true;
            }
            if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                sought_away = true;
                break;
            }
            let pcm = crate::iec61937::to_f32(&burst);
            let mut no_skip = 0u64;
            if push_interleaved_f32(
                &pcm,
                2,
                out_rate,
                out_rate,
                &mut resampler,
                &mut no_skip,
                &mut scratch,
                &shared,
            ) {
                if let Some(cue_ms) = pending_cue_ms.take() {
                    shared.reset_clock(cue_ms);
                }
                if shared.seek_seq.load(Ordering::SeqCst) == local_seek_seq {
                    shared.seeking.store(false, Ordering::SeqCst);
                }
            }
        }
        if !sought_away {
            seg_idx += 1;
        }
    }

    if shared.is_primary_gen_active(gen_id) {
        shared.signal_decode_eof();
    }
    true
}

fn run_streaming_hls_decoder(
    shared: Arc<SharedAudio>,
    stream: Arc<SegmentedStreamState>,
    gen_id: u64,
    out_rate: u32,
    start_ms: u64,
    rt_handle: tokio::runtime::Handle,
) {
    let (mut use_fallback, mut seg_idx, mut intra_seek_ms) =
        stream.segment_index_for_cursor(start_ms);
    let mut track_pos_us: u64 = start_ms.saturating_mul(1000);
    let mut local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
    let mut pending_cue_ms: Option<u64> = if start_ms > 0 { Some(start_ms) } else { None };
    let mut resampler = StereoResampler::new();
    let mut decode_errors = 0u64;
    let mut live_empty_polls = 0u32;
    let mut last_timed_meta: Option<crate::traits::TimedMetadata> = None;
    let mut eac3_dec = Eac3Decoder::new();
    let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
    let mut stereo_scratch = Vec::new();
    let mut persistent_decoder: Option<(symphonia::core::codecs::CodecType, u32, Box<dyn symphonia::core::codecs::Decoder>)> = None;

    loop {
        if !shared.is_primary_gen_active(gen_id)
            || shared.shutdown.load(Ordering::Relaxed)
        {
            return;
        }

        if let Ok(mut seek_opt) = shared.seek_request_ms.lock() {
            if let Some(target_ms) = seek_opt.take() {
                local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
                let (next_fb, next_idx, next_intra) = stream.segment_index_for_cursor(target_ms);
                use_fallback = next_fb;
                seg_idx = next_idx;
                intra_seek_ms = next_intra;
                track_pos_us = target_ms.saturating_mul(1000);
                pending_cue_ms = Some(target_ms);
                shared.clear_samples();
                shared.decode_eof.store(false, Ordering::Relaxed);
                shared.reset_clock(target_ms);
                resampler.reset();
                persistent_decoder = None;
            }
        }

        let seg_count = stream.active_segment_count(use_fallback);
        if seg_idx >= seg_count {
            if !use_fallback && stream.is_live.load(Ordering::Relaxed) {
                match rt_handle.block_on(stream.refresh_live_segments()) {
                    Ok(added) if added > 0 => {
                        live_empty_polls = 0;
                        continue;
                    }
                    Ok(_) => {
                        live_empty_polls += 1;
                        if live_empty_polls < 20 {
                            std::thread::sleep(Duration::from_millis(750));
                            continue;
                        }
                    }
                    Err(err) => {
                        tracing::warn!("Live HLS playlist refresh failed: {err}");
                    }
                }
            }
            break;
        }

        for ahead in 1..=2 {
            if seg_idx + ahead < seg_count {
                let prefetch_stream = Arc::clone(&stream);
                let next_idx = seg_idx + ahead;
                let fb = use_fallback;
                rt_handle.spawn(async move {
                    prefetch_stream.prefetch_segment(fb, next_idx).await;
                });
            }
        }

        let fetched = match rt_handle.block_on(stream.get_segment_with_fallback(
            use_fallback,
            seg_idx,
            intra_seek_ms,
            Some(track_pos_us),
        )) {
            Ok(b) => b,
            Err(err) => {
                if shared.is_primary_gen_active(gen_id) {
                    eprintln!("[amuseic-audio] HLS segment {seg_idx} fetch failed: {err}");
                    if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                        continue;
                    }
                    shared.seeking.store(false, Ordering::SeqCst);
                    shared.decode_eof.store(true, Ordering::Relaxed);
                }
                return;
            }
        };
        use_fallback = fetched.use_fallback;
        seg_idx = fetched.seg_idx;
        intra_seek_ms = fetched.intra_seek_ms;
        let exact_skip_src_frames = fetched.exact_skip_src_frames;
        let active_init = fetched.init_plain;
        let seg_bytes = fetched.seg_bytes;

        if !shared.is_primary_gen_active(gen_id) {
            return;
        }
        if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
            continue;
        }

        if stream.is_live.load(Ordering::Relaxed) {
            if let Some(meta) = crate::hls::extract_live_timed_metadata(&seg_bytes) {
                if last_timed_meta.as_ref() != Some(&meta) {
                    last_timed_meta = Some(meta.clone());
                    let _ = shared
                        .events
                        .send(PlaybackEvent::TimedMetadataChanged(meta));
                }
            }
        }

        let mut combined_vec = Vec::with_capacity(active_init.len() + seg_bytes.len());
        combined_vec.extend_from_slice(&active_init);
        combined_vec.extend_from_slice(&seg_bytes);
        let combined = Arc::new(combined_vec);

        let cursor = Cursor::new(ArcBytes(Arc::clone(&combined)));
        let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
        let symphonia_ready = symphonia::default::get_probe()
            .format(
                &Hint::new(),
                mss,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .ok()
            .and_then(|probed| {
                let track = probed.format.default_track()?;
                let track_id = track.id;
                let mut params = track.codec_params.clone();
                // Symphonia can demux ec-3/ac-3 sample entries but has no decoder for them;
                // route those through the AudioToolbox/E-AC-3 sample path instead of skipping.
                if params.codec == symphonia::core::codecs::CODEC_TYPE_NULL
                    || symphonia::default::get_codecs()
                        .make(&params, &DecoderOptions::default())
                        .is_err()
                {
                    return None;
                }
                if params.codec == CODEC_TYPE_ALAC {
                    if let Some(cfg) = crate::alac::extract_alac_config_from_init(&active_init) {
                        params.sample_rate = Some(cfg.sample_rate);
                    }
                }
                Some((probed, track_id, params))
            });

        let Some((mut probed, track_id, params)) = symphonia_ready else {
            if let Ok(samples) = extract_fmp4_audio_samples(&combined) {
                let mut sought_away = false;
                let mut skip_src_frames = 0u64;
                let mut first_sample = true;
                for raw_sample in samples {
                    if !shared.is_primary_gen_active(gen_id) {
                        return;
                    }
                    if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                        if let Ok(mut seek_opt) = shared.seek_request_ms.lock() {
                            if let Some(target_ms) = seek_opt.take() {
                                local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
                                let (next_fb, next_idx, next_intra) =
                                    stream.segment_index_for_cursor(target_ms);
                                use_fallback = next_fb;
                                seg_idx = next_idx;
                                intra_seek_ms = next_intra;
                                pending_cue_ms = Some(target_ms);
                                shared.clear_samples();
                                shared.decode_eof.store(false, Ordering::Relaxed);
                                shared.reset_clock(target_ms);
                                resampler.reset();
                                eac3_dec.reset();
                            }
                        }
                        sought_away = true;
                        break;
                    }
                    if !shared.wait_for_decoder_space(out_rate, gen_id, local_seek_seq) {
                        return;
                    }
                    if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                        sought_away = true;
                        break;
                    }
                    if let Ok(decoded) = eac3_dec.decode_sample(&raw_sample) {
                        if first_sample {
                            first_sample = false;
                            if intra_seek_ms > 0 {
                                skip_src_frames = (intra_seek_ms
                                    .saturating_mul(u64::from(decoded.sample_rate.max(1))))
                                    / 1000;
                                intra_seek_ms = 0;
                            }
                            if let Ok(mut f) = shared.current_format.lock() {
                                if *f != AudioFormat::Ec3 {
                                    *f = AudioFormat::Ec3;
                                    let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
                                }
                            }
                        }
                        if push_interleaved_f32(
                            &decoded.samples,
                            decoded.channels,
                            decoded.sample_rate,
                            out_rate,
                            &mut resampler,
                            &mut skip_src_frames,
                            &mut stereo_scratch,
                            &shared,
                        ) {
                            if let Some(cue_ms) = pending_cue_ms.take() {
                                shared.reset_clock(cue_ms);
                            }
                            if !shared.sing.is_enabled()
                                && shared.seek_seq.load(Ordering::SeqCst) == local_seek_seq
                            {
                                shared.seeking.store(false, Ordering::SeqCst);
                            }
                        }
                    }
                }
                if !sought_away {
                    seg_idx += 1;
                }
                continue;
            }
            eprintln!(
                "[amuseic-audio] segment {seg_idx} undecodable (no symphonia/E-AC-3 samples); skipping"
            );
            seg_idx += 1;
            intra_seek_ms = 0;
            continue;
        };

        let detected = codec_to_audio_format(params.codec);
        if let Ok(mut f) = shared.current_format.lock() {
            if *f != detected {
                *f = detected;
                let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
            }
        }

        let src_rate = params.sample_rate.unwrap_or(44_100).max(1);
        let reuse_ok = persistent_decoder
            .as_ref()
            .is_some_and(|(c, sr, _)| *c == params.codec && *sr == src_rate);
        if !reuse_ok {
            let Ok(mut new_dec) =
                symphonia::default::get_codecs().make(&params, &DecoderOptions::default())
            else {
                seg_idx += 1;
                intra_seek_ms = 0;
                continue;
            };
            if use_fallback && seg_idx > 0 && params.codec == CODEC_TYPE_AAC {
                if let Ok(prev_seg) =
                    rt_handle.block_on(stream.get_fallback_segment_by_idx(seg_idx - 1))
                {
                    prime_decoder_from_prev_segment(&mut new_dec, &active_init, &prev_seg);
                }
            }
            persistent_decoder = Some((params.codec, src_rate, new_dec));
        }
        let decoder = &mut persistent_decoder.as_mut().unwrap().2;

        let mut skip_src_frames: u64 = if let Some(exact) = exact_skip_src_frames {
            intra_seek_ms = 0;
            exact
        } else if intra_seek_ms > 0 {
            let frames = (intra_seek_ms.saturating_mul(u64::from(src_rate))) / 1000;
            intra_seek_ms = 0;
            frames
        } else {
            0
        };

        let mut sought_away = false;
        loop {
            if !shared.is_primary_gen_active(gen_id) {
                return;
            }

            if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                if let Ok(mut seek_opt) = shared.seek_request_ms.lock() {
                    if let Some(target_ms) = seek_opt.take() {
                        local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
                        let (next_fb, next_idx, next_intra) =
                            stream.segment_index_for_cursor(target_ms);
                        use_fallback = next_fb;
                        seg_idx = next_idx;
                        intra_seek_ms = next_intra;
                        track_pos_us = target_ms.saturating_mul(1000);
                        pending_cue_ms = Some(target_ms);
                        shared.clear_samples();
                        shared.decode_eof.store(false, Ordering::Relaxed);
                        shared.reset_clock(target_ms);
                        resampler.reset();
                        decoder.reset();
                    }
                }
                sought_away = true;
                break;
            }

            if !shared.wait_for_decoder_space(out_rate, gen_id, local_seek_seq) {
                return;
            }
            if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                sought_away = true;
                break;
            }

            let packet = match probed.format.next_packet() {
                Ok(pkt) => pkt,
                Err(SymphoniaError::IoError(err))
                    if err.kind() == std::io::ErrorKind::UnexpectedEof =>
                {
                    break;
                }
                Err(SymphoniaError::ResetRequired) => {
                    decoder.reset();
                    continue;
                }
                Err(_) => break,
            };
            if packet.track_id() != track_id {
                continue;
            }

            match decoder.decode(&packet) {
                Ok(decoded) => {
                    // Never push stale samples or release the seek gate if a newer seek has arrived.
                    if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                        sought_away = true;
                        break;
                    }
                    if push_decoded_packet(
                        decoded,
                        out_rate,
                        &mut resampler,
                        &mut skip_src_frames,
                        &mut sbuf_opt,
                        &mut stereo_scratch,
                        &shared,
                    ) {
                        let target_rate = if shared.sing.is_enabled() {
                            DEMUCS_SAMPLE_RATE
                        } else {
                            out_rate
                        };
                        let pushed_frames = (stereo_scratch.len() / 2) as u64;
                        track_pos_us = track_pos_us.saturating_add(
                            (pushed_frames.saturating_mul(1_000_000))
                                / u64::from(target_rate.max(1)),
                        );
                        if let Some(cue_ms) = pending_cue_ms.take() {
                            shared.reset_clock(cue_ms);
                        }
                        if !shared.sing.is_enabled()
                            && shared.seek_seq.load(Ordering::SeqCst) == local_seek_seq
                        {
                            shared.seeking.store(false, Ordering::SeqCst);
                        }
                    }
                }
                Err(err) => {
                    decode_errors += 1;
                    if decode_errors <= 5 {
                        eprintln!(
                            "[amuseic-audio] streaming packet decode error #{decode_errors}: {err}"
                        );
                    }
                }
            }
        }

        if !sought_away {
            seg_idx += 1;
        }
    }

    if shared.is_primary_gen_active(gen_id) {
        flush_decoder_resampler(&mut resampler, &mut stereo_scratch, &shared);
        shared.signal_decode_eof();
    }
}

fn run_eac3_progressive_decoder(
    shared: &Arc<SharedAudio>,
    bytes: &[u8],
    gen_id: u64,
    out_rate: u32,
    start_ms: u64,
) -> bool {
    let samples = if let Ok(s) = extract_fmp4_audio_samples(bytes) {
        s
    } else if bytes.windows(2).any(|w| w == [0x0B, 0x77]) {
        vec![bytes.to_vec()]
    } else {
        return false;
    };

    let mut dec = Eac3Decoder::new();
    let mut resampler = StereoResampler::new();
    let mut skip_src_frames: u64 = 0;
    let mut first = true;
    let mut local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
    let mut stereo_scratch = Vec::new();

    for raw_sample in samples {
        if !shared.is_primary_gen_active(gen_id)
            || shared.shutdown.load(Ordering::Relaxed)
        {
            return true;
        }
        if !shared.wait_for_decoder_space(out_rate, gen_id, local_seek_seq) {
            return true;
        }
        if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
            local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
            shared.clear_samples();
            resampler.reset();
            shared.seeking.store(false, Ordering::SeqCst);
        }
        if let Ok(decoded) = dec.decode_sample(&raw_sample) {
            if first {
                first = false;
                if start_ms > 0 {
                    skip_src_frames =
                        (start_ms.saturating_mul(u64::from(decoded.sample_rate.max(1)))) / 1000;
                }
                if let Ok(mut f) = shared.current_format.lock() {
                    if *f == AudioFormat::Unknown {
                        *f = AudioFormat::Ec3;
                        let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
                    }
                }
            }
            push_interleaved_f32(
                &decoded.samples,
                decoded.channels,
                decoded.sample_rate,
                out_rate,
                &mut resampler,
                &mut skip_src_frames,
                &mut stereo_scratch,
                shared,
            );
        }
    }

    if shared.is_primary_gen_active(gen_id) {
        flush_decoder_resampler(&mut resampler, &mut stereo_scratch, shared);
        shared.signal_decode_eof();
    }
    true
}

fn run_symphonia_decoder(
    shared: Arc<SharedAudio>,
    bytes: Arc<Vec<u8>>,
    gen_id: u64,
    out_rate: u32,
    start_ms: u64,
) {
    let cursor = Cursor::new(ArcBytes(Arc::clone(&bytes)));
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());
    let Ok(mut probed) = symphonia::default::get_probe().format(
        &Hint::new(),
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    ) else {
        if run_eac3_progressive_decoder(&shared, &bytes, gen_id, out_rate, start_ms) {
            return;
        }
        shared.set_state(BackendState::Error);
        let _ = shared.events.send(PlaybackEvent::Error(
            "Unable to probe audio stream with Symphonia".into(),
        ));
        return;
    };

    let Some(track) = probed.format.default_track() else {
        shared.set_state(BackendState::Error);
        return;
    };
    let track_id = track.id;
    let mut params = track.codec_params.clone();
    if params.codec == CODEC_TYPE_ALAC {
        if let Some(cfg) = crate::alac::extract_alac_config_from_init(&bytes) {
            params.sample_rate = Some(cfg.sample_rate);
        }
    }
    let src_rate = params.sample_rate.unwrap_or(44_100).max(1);
    let detected = codec_to_audio_format(params.codec);
    if let Ok(mut f) = shared.current_format.lock() {
        if *f == AudioFormat::Unknown {
            *f = detected;
        }
        let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
    }

    if let Some(n_frames) = params.n_frames {
        let dur_ms = (n_frames * 1000) / u64::from(src_rate);
        if dur_ms > 0 {
            shared.duration_ms.store(dur_ms, Ordering::Relaxed);
        }
    }

    let ts_delta_to_frames = |delta_ts: u64| -> u64 {
        if let Some(tb) = params.time_base {
            let t = tb.calc_time(delta_ts);
            let secs = (t.seconds as f64) + t.frac;
            (secs * f64::from(src_rate)).round().max(0.0) as u64
        } else {
            delta_ts
        }
    };

    let mut prog_skip_frames: u64 = 0;
    let mut pending_cue_ms: Option<u64> = if start_ms > 0 { Some(start_ms) } else { None };
    if start_ms > 0 {
        let secs = start_ms / 1000;
        let frac = ((start_ms % 1000) as f64) / 1000.0;
        if let Ok(seeked) = probed.format.seek(
            SeekMode::Accurate,
            SeekTo::Time {
                time: Time::new(secs, frac),
                track_id: Some(track_id),
            },
        ) {
            if seeked.required_ts > seeked.actual_ts {
                prog_skip_frames = ts_delta_to_frames(seeked.required_ts - seeked.actual_ts);
            }
        }
    }

    let Ok(mut decoder) =
        symphonia::default::get_codecs().make(&params, &DecoderOptions::default())
    else {
        if run_eac3_progressive_decoder(&shared, &bytes, gen_id, out_rate, start_ms) {
            return;
        }
        shared.set_state(BackendState::Error);
        return;
    };

    let mut local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
    let mut resampler = StereoResampler::new();
    let mut decode_errors = 0u64;
    let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
    let mut stereo_scratch = Vec::new();

    loop {
        if !shared.is_primary_gen_active(gen_id)
            || shared.shutdown.load(Ordering::Relaxed)
        {
            return;
        }

        if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
            if let Ok(mut seek_opt) = shared.seek_request_ms.lock() {
                if let Some(target_ms) = seek_opt.take() {
                    local_seek_seq = shared.seek_seq.load(Ordering::SeqCst);
                    let secs = target_ms / 1000;
                    let frac = ((target_ms % 1000) as f64) / 1000.0;
                    prog_skip_frames = 0;
                    if let Ok(seeked) = probed.format.seek(
                        SeekMode::Accurate,
                        SeekTo::Time {
                            time: Time::new(secs, frac),
                            track_id: Some(track_id),
                        },
                    ) {
                        decoder.reset();
                        shared.clear_samples();
                        shared.decode_eof.store(false, Ordering::Relaxed);
                        if seeked.required_ts > seeked.actual_ts {
                            prog_skip_frames =
                                ts_delta_to_frames(seeked.required_ts - seeked.actual_ts);
                        }
                        pending_cue_ms = Some(target_ms);
                        shared.reset_clock(target_ms);
                        resampler.reset();
                    } else {
                        shared.seeking.store(false, Ordering::SeqCst);
                    }
                }
            }
        }

        if !shared.wait_for_decoder_space(out_rate, gen_id, local_seek_seq) {
            return;
        }
        if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
            continue;
        }

        let packet = match probed.format.next_packet() {
            Ok(pkt) => pkt,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                flush_decoder_resampler(&mut resampler, &mut stereo_scratch, &shared);
                shared.signal_decode_eof();
                return;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(_) => {
                flush_decoder_resampler(&mut resampler, &mut stereo_scratch, &shared);
                shared.signal_decode_eof();
                return;
            }
        };
        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                if shared.seek_seq.load(Ordering::SeqCst) != local_seek_seq {
                    continue;
                }
                if push_decoded_packet(
                    decoded,
                    out_rate,
                    &mut resampler,
                    &mut prog_skip_frames,
                    &mut sbuf_opt,
                    &mut stereo_scratch,
                    &shared,
                ) {
                    if let Some(cue_ms) = pending_cue_ms.take() {
                        shared.reset_clock(cue_ms);
                    }
                    if !shared.sing.is_enabled()
                        && shared.seek_seq.load(Ordering::SeqCst) == local_seek_seq
                    {
                        shared.seeking.store(false, Ordering::SeqCst);
                    }
                }
            }
            Err(err) => {
                decode_errors += 1;
                if decode_errors <= 5 {
                    eprintln!(
                        "[amuseic-audio] packet decode error #{decode_errors} (len={}): {err}",
                        packet.buf().len()
                    );
                }
            }
        }
    }
}

struct ChannelReader {
    rx: Mutex<std::sync::mpsc::Receiver<Vec<u8>>>,
    buf: Vec<u8>,
    pos: usize,
}

impl std::io::Read for ChannelReader {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        while self.pos >= self.buf.len() {
            let next = self.rx.lock().ok().and_then(|r| r.recv().ok());
            match next {
                Some(chunk) if !chunk.is_empty() => {
                    self.buf = chunk;
                    self.pos = 0;
                }
                Some(_) => continue,
                None => return Ok(0),
            }
        }
        let avail = self.buf.len() - self.pos;
        let n = avail.min(out.len());
        out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

const ADTS_SAMPLE_RATES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8_000,
    7_350,
];

fn run_adts_live_decoder(
    shared: Arc<SharedAudio>,
    rx: std::sync::mpsc::Receiver<Vec<u8>>,
    gen_id: u64,
    out_rate: u32,
) {
    let mut buf: Vec<u8> = Vec::with_capacity(16_384);
    let mut decoder_opt: Option<Box<dyn symphonia::core::codecs::Decoder>> = None;
    let mut resampler = StereoResampler::new();
    let mut skip_frames = 0u64;
    let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
    let mut stereo_scratch = Vec::new();
    let mut pts: u64 = 0;
    let max_buf_frames = (out_rate as usize) * 8;

    while shared.generation.load(Ordering::SeqCst) == gen_id {
        if shared.ring_frames.load(Ordering::Acquire) >= max_buf_frames {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        while buf.len() < 4096 {
            match rx.recv() {
                Ok(chunk) if !chunk.is_empty() => buf.extend_from_slice(&chunk),
                Ok(_) => continue,
                Err(_) => return,
            }
        }

        let mut sync_pos = None;
        for i in 0..buf.len().saturating_sub(7) {
            if buf[i] == 0xFF && (buf[i + 1] & 0xF6) == 0xF0 {
                sync_pos = Some(i);
                break;
            }
        }
        let Some(pos) = sync_pos else {
            let keep = buf.len().min(7);
            buf.drain(..buf.len() - keep);
            continue;
        };
        if pos > 0 {
            buf.drain(..pos);
        }
        if buf.len() < 7 {
            continue;
        }

        let protection_absent = (buf[1] & 0x01) != 0;
        let hdr_len = if protection_absent { 7usize } else { 9usize };
        let profile_idx = (buf[2] >> 6) & 0x03;
        let sf_idx = (buf[2] >> 2) & 0x0F;
        let ch_cfg = ((buf[2] & 0x01) << 2) | ((buf[3] >> 6) & 0x03);
        let frame_len = (((buf[3] & 0x03) as usize) << 11)
            | ((buf[4] as usize) << 3)
            | (((buf[5] >> 5) & 0x07) as usize);

        if (sf_idx as usize) >= ADTS_SAMPLE_RATES.len() || frame_len < hdr_len || frame_len > 8192 {
            buf.drain(..1);
            continue;
        }
        while buf.len() < frame_len {
            match rx.recv() {
                Ok(chunk) if !chunk.is_empty() => buf.extend_from_slice(&chunk),
                Ok(_) => continue,
                Err(_) => return,
            }
        }

        if decoder_opt.is_none() {
            let sr = ADTS_SAMPLE_RATES[sf_idx as usize];
            let aot = profile_idx + 1;
            let asc = [(aot << 3) | (sf_idx >> 1), ((sf_idx & 1) << 7) | (ch_cfg << 3)];
            let mut params = symphonia::core::codecs::CodecParameters::new();
            params
                .for_codec(CODEC_TYPE_AAC)
                .with_sample_rate(sr)
                .with_extra_data(asc.to_vec().into_boxed_slice());
            match symphonia::default::get_codecs().make(&params, &DecoderOptions::default()) {
                Ok(dec) => {
                    eprintln!("[amuseic-radio] ADTS AAC decoder started: sr={sr} ch_cfg={ch_cfg} aot={aot}");
                    if let Ok(mut f) = shared.current_format.lock() {
                        *f = AudioFormat::Aac;
                        let _ = shared.events.send(PlaybackEvent::FormatDetected(AudioFormat::Aac));
                    }
                    decoder_opt = Some(dec);
                }
                Err(e) => {
                    eprintln!("[amuseic-radio] ADTS AAC decoder init failed: {e}");
                    shared.set_state(BackendState::Error);
                    return;
                }
            }
        }

        if let Some(ref mut decoder) = decoder_opt {
            let pkt = symphonia::core::formats::Packet::new_from_slice(
                0,
                pts,
                1024,
                &buf[hdr_len..frame_len],
            );
            pts = pts.saturating_add(1024);
            if let Ok(decoded) = decoder.decode(&pkt) {
                push_decoded_packet(
                    decoded,
                    out_rate,
                    &mut resampler,
                    &mut skip_frames,
                    &mut sbuf_opt,
                    &mut stereo_scratch,
                    &shared,
                );
            }
        }
        buf.drain(..frame_len);
    }
}

fn run_live_icy_decoder(
    shared: Arc<SharedAudio>,
    http: Client,
    url: String,
    content_type: String,
    gen_id: u64,
    out_rate: u32,
    rt_handle: tokio::runtime::Handle,
) {
    let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(32);
    let shared_net = Arc::clone(&shared);
    let url_net = url.clone();
    rt_handle.spawn(async move {
        let resp = match http
            .get(&url_net)
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                eprintln!("[amuseic-radio] stream connect error: {e}");
                return;
            }
        };
        if !resp.status().is_success() {
            eprintln!(
                "[amuseic-radio] stream HTTP {} for {}",
                resp.status(),
                resp.url()
            );
            return;
        }
        let mut resp = resp;
        while shared_net.generation.load(Ordering::SeqCst) == gen_id
            && !shared_net.shutdown.load(Ordering::Relaxed)
        {
            let chunk_res =
                tokio::time::timeout(Duration::from_secs(15), resp.chunk()).await;
            match chunk_res {
                Ok(Ok(Some(chunk))) => {
                    if chunk.is_empty() {
                        continue;
                    }
                    let mut pending = chunk.to_vec();
                    loop {
                        match tx.try_send(pending) {
                            Ok(()) => break,
                            Err(std::sync::mpsc::TrySendError::Full(buf)) => {
                                if shared_net.generation.load(Ordering::SeqCst) != gen_id
                                    || shared_net.shutdown.load(Ordering::Relaxed)
                                {
                                    return;
                                }
                                pending = buf;
                                tokio::time::sleep(Duration::from_millis(15)).await;
                            }
                            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => return,
                        }
                    }
                }
                Ok(Ok(None)) => break,
                Ok(Err(e)) => {
                    eprintln!("[amuseic-radio] stream chunk error: {e}");
                    break;
                }
                Err(_) => {
                    if shared_net.generation.load(Ordering::SeqCst) != gen_id
                        || shared_net.shutdown.load(Ordering::Relaxed)
                    {
                        break;
                    }
                }
            }
        }
    });

    let ct_low = content_type.to_ascii_lowercase();
    if ct_low.contains("aac") {
        run_adts_live_decoder(shared, rx, gen_id, out_rate);
        return;
    }

    let reader = ChannelReader {
        rx: Mutex::new(rx),
        buf: Vec::new(),
        pos: 0,
    };
    let mss = MediaSourceStream::new(
        Box::new(symphonia::core::io::ReadOnlySource::new(reader)),
        Default::default(),
    );
    let mut hint = Hint::new();
    if !ct_low.is_empty() {
        let base_ct = ct_low.split(';').next().unwrap_or(&ct_low).trim();
        hint.mime_type(base_ct);
    }
    if ct_low.contains("mpeg") || ct_low.contains("mp3") || url.to_ascii_lowercase().contains(".mp3") {
        hint.with_extension("mp3");
    } else if ct_low.contains("ogg") {
        hint.with_extension("ogg");
    } else {
        hint.with_extension("aac");
    }

    let Ok(mut probed) = symphonia::default::get_probe().format(
        &hint,
        mss,
        &FormatOptions::default(),
        &MetadataOptions::default(),
    ) else {
        eprintln!("[amuseic-radio] symphonia failed to probe live stream ct={content_type} url={url}");
        shared.set_state(BackendState::Error);
        let _ = shared.events.send(PlaybackEvent::Error(format!(
            "Unable to decode live radio stream ({content_type})"
        )));
        return;
    };

    let Some(track) = probed.format.default_track() else {
        shared.set_state(BackendState::Error);
        return;
    };
    let track_id = track.id;
    let params = track.codec_params.clone();
    eprintln!(
        "[amuseic-radio] probed live stream: codec={:?} rate={:?} ch={:?}",
        params.codec, params.sample_rate, params.channels
    );
    let detected = codec_to_audio_format(params.codec);
    if let Ok(mut f) = shared.current_format.lock() {
        *f = detected;
        let _ = shared.events.send(PlaybackEvent::FormatDetected(*f));
    }

    let Ok(mut decoder) =
        symphonia::default::get_codecs().make(&params, &DecoderOptions::default())
    else {
        shared.set_state(BackendState::Error);
        return;
    };

    let mut resampler = StereoResampler::new();
    let mut skip_frames = 0u64;
    let mut sbuf_opt: Option<SampleBuffer<f32>> = None;
    let mut stereo_scratch = Vec::new();
    let max_buf_frames = (out_rate as usize) * 8;

    while shared.generation.load(Ordering::SeqCst) == gen_id {
        if shared.ring_frames.load(Ordering::Acquire) >= max_buf_frames {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        match probed.format.next_packet() {
            Ok(packet) => {
                if packet.track_id() != track_id {
                    continue;
                }
                if let Ok(decoded) = decoder.decode(&packet) {
                    push_decoded_packet(
                        decoded,
                        out_rate,
                        &mut resampler,
                        &mut skip_frames,
                        &mut sbuf_opt,
                        &mut stereo_scratch,
                        &shared,
                    );
                }
            }
            Err(symphonia::core::errors::Error::ResetRequired) => {
                decoder.reset();
            }
            Err(_) => break,
        }
    }
}

impl PlaybackBackend for NativeHlsBackend {
    fn load(&self, source: LoadSource) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            if source.preloaded_bytes.is_none() && source.url.trim().is_empty() {
                return Err(PlaybackError::MissingSource);
            }
            let rt_handle = tokio::runtime::Handle::current();
            if let Ok(mut rh) = self.shared.rt_handle.lock() {
                *rh = Some(rt_handle.clone());
            }

            let load_gen = self
                .shared
                .generation
                .fetch_add(1, Ordering::SeqCst)
                .wrapping_add(1);
            self.shared.paused.store(true, Ordering::SeqCst);
            self.shared.seeking.store(false, Ordering::SeqCst);
            self.shared.decode_eof.store(false, Ordering::SeqCst);
            self.shared.clear_next_sync();
            self.shared.clear_samples();
            self.shared.reset_clock(0);
            let known_db = source
                .loudness_db
                .map(|v| v as f32)
                .filter(|v| v.is_finite())
                .unwrap_or(f32::NAN);
            self.shared
                .current_loudness_db
                .store(known_db.to_bits(), Ordering::SeqCst);
            self.shared
                .next_loudness_db
                .store(f32::NAN.to_bits(), Ordering::SeqCst);
            self.shared
                .sound_check_track_seq
                .fetch_add(1, Ordering::SeqCst);
            self.shared
                .duration_ms
                .store(source.metadata.duration_ms, Ordering::SeqCst);
            if let Ok(mut m) = self.shared.current_meta.lock() {
                *m = source.metadata.clone();
            }
            self.shared.set_state(BackendState::Loading);

            let prepared_res = if let Some(bytes) = source.preloaded_bytes {
                Ok(PreparedAudioStream::Progressive {
                    bytes,
                    format: source.metadata.audio_format,
                })
            } else {
                prepare_audio_stream_with_cdm(&self.http, &source, &self.cdm).await
            };
            let prepared = match prepared_res
            {
                Ok(v) => v,
                Err(e) => {
                    if self.shared.generation.load(Ordering::SeqCst) == load_gen {
                        self.shared.set_state(BackendState::Error);
                    }
                    return Err(e);
                }
            };
            if self.shared.generation.load(Ordering::SeqCst) != load_gen {
                return Err(PlaybackError::Io("playback load preempted".into()));
            }

            let (active_source, hls_fmt, summary, total_dur_ms) = match prepared {
                PreparedAudioStream::Progressive { bytes, format } => {
                    let arc_bytes = Arc::new(bytes);
                    let probe_bytes = Arc::clone(&arc_bytes);
                    let summary = match tokio::task::spawn_blocking(move || {
                        decode_audio_bytes_internal(&probe_bytes, true)
                    })
                    .await
                    .map_err(|e| PlaybackError::Decode(e.to_string()))?
                    {
                        Ok(v) => v,
                        Err(e) => {
                            if self.shared.generation.load(Ordering::SeqCst) == load_gen {
                                self.shared.set_state(BackendState::Error);
                            }
                            return Err(e);
                        }
                    };
                    let dur = summary.duration_ms;
                    (
                        ActiveDecodeSource::Progressive(arc_bytes),
                        format,
                        summary,
                        dur,
                    )
                }
                PreparedAudioStream::SegmentedHls {
                    init_plain,
                    segments,
                    total_duration_ms,
                    format,
                    encryption,
                    bearer_token,
                    user_token,
                    media_playlist_url,
                    is_live,
                    prefetched_seg0,
                    fallback,
                } => {
                    let seg_state = SegmentedStreamState::new(
                        self.http.clone(),
                        init_plain,
                        segments,
                        encryption,
                        bearer_token,
                        user_token,
                        media_playlist_url,
                        is_live,
                        prefetched_seg0,
                        fallback,
                    );
                    let seg0 = match seg_state.get_segment(0).await {
                        Ok(s) => s,
                        Err(e) => {
                            if self.shared.generation.load(Ordering::SeqCst) == load_gen {
                                self.shared.set_state(BackendState::Error);
                            }
                            return Err(e);
                        }
                    };
                    if self.shared.generation.load(Ordering::SeqCst) != load_gen {
                        return Err(PlaybackError::Io("playback load preempted".into()));
                    }
                    let mut probe_buf = Vec::with_capacity(seg_state.init_plain.len() + seg0.len());
                    probe_buf.extend_from_slice(&seg_state.init_plain);
                    probe_buf.extend_from_slice(&seg0);
                    let summary = match tokio::task::spawn_blocking(move || {
                        decode_audio_bytes_internal(&probe_buf, true)
                    })
                    .await
                    .map_err(|e| PlaybackError::Decode(e.to_string()))?
                    {
                        Ok(v) => v,
                        Err(e) => {
                            if self.shared.generation.load(Ordering::SeqCst) == load_gen {
                                self.shared.set_state(BackendState::Error);
                            }
                            return Err(e);
                        }
                    };
                    let dur = if is_live {
                        0
                    } else if total_duration_ms > 0 {
                        total_duration_ms
                    } else {
                        summary.duration_ms
                    };
                    (
                        ActiveDecodeSource::Segmented(seg_state),
                        format,
                        summary,
                        dur,
                    )
                }
                PreparedAudioStream::LiveIcy {
                    stream_url,
                    content_type,
                    format,
                } => {
                    let summary = DecodedAudioSummary {
                        sample_rate: 44_100,
                        channels: 2,
                        decoded_frames: 0,
                        duration_ms: 0,
                        format,
                    };
                    (
                        ActiveDecodeSource::LiveIcy {
                            url: stream_url,
                            content_type,
                            http: self.http.clone(),
                        },
                        format,
                        summary,
                        0,
                    )
                }
            };

            if self.shared.generation.load(Ordering::SeqCst) != load_gen {
                return Err(PlaybackError::Io("playback load preempted".into()));
            }

            let chosen_fmt = if hls_fmt != AudioFormat::Unknown {
                hls_fmt
            } else if source.metadata.audio_format != AudioFormat::Unknown {
                source.metadata.audio_format
            } else {
                summary.format
            };
            if let Ok(mut f) = self.shared.current_format.lock() {
                *f = chosen_fmt;
            }
            self.shared
                .src_sample_rate
                .store(summary.sample_rate, Ordering::Relaxed);
            if total_dur_ms > 0 {
                self.shared
                    .duration_ms
                    .store(total_dur_ms, Ordering::SeqCst);
            }

            let pt_rate = if self.shared.passthrough_enabled.load(Ordering::SeqCst)
                && !self.shared.sing.is_enabled()
                && matches!(active_source, ActiveDecodeSource::Segmented(_))
            {
                match chosen_fmt {
                    AudioFormat::Atmos | AudioFormat::Ec3 => Some(192_000),
                    AudioFormat::Ac3 => Some(48_000),
                    _ => None,
                }
            } else {
                None
            };
            self.shared
                .passthrough_active
                .store(pt_rate.is_some(), Ordering::SeqCst);
            let target_hw_rate = if let Some(r) = pt_rate {
                r
            } else if self.shared.sing.is_enabled() {
                DEMUCS_SAMPLE_RATE
            } else {
                summary.sample_rate
            };
            self.ensure_device_for_rate(target_hw_rate);
            if let Ok(mut cs) = self.shared.current_source.lock() {
                *cs = Some(active_source.clone());
            }
            if self.shared.sing.is_enabled() && total_dur_ms > 0 {
                self.shared.seeking.store(true, Ordering::SeqCst);
            }
            self.spawn_decode_loop(active_source, load_gen, 0, rt_handle);

            let target_prebuffer_frames =
                (self.shared.out_sample_rate.load(Ordering::Relaxed) as usize) / 4;
            let prebuf_deadline = Instant::now() + Duration::from_millis(450);
            while Instant::now() < prebuf_deadline {
                if self.shared.generation.load(Ordering::SeqCst) != load_gen {
                    return Err(PlaybackError::Io("playback load preempted".into()));
                }
                let buffered = self.shared.ring_frames.load(Ordering::Acquire);
                let eof = self.shared.decode_eof.load(Ordering::Relaxed);
                if buffered >= target_prebuffer_frames || eof {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            if self.shared.generation.load(Ordering::SeqCst) != load_gen {
                return Err(PlaybackError::Io("playback load preempted".into()));
            }
            self.shared.set_state(BackendState::Ready);
            let _ = self
                .shared
                .events
                .send(PlaybackEvent::FormatDetected(chosen_fmt));
            Ok(())
        })
    }

    fn play(&self) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            self.ensure_device_for_rate(0);
            self.shared.paused.store(false, Ordering::SeqCst);
            self.shared.set_state(BackendState::Playing);
            Ok(())
        })
    }

    fn pause(&self) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            self.shared.paused.store(true, Ordering::SeqCst);
            if !self.shared.headless_clock.load(Ordering::Relaxed) {
                let exact = self.shared.current_clock_ms();
                self.shared.reset_clock(exact);
            }
            self.shared.set_state(BackendState::Paused);
            Ok(())
        })
    }

    fn stop(&self) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            self.shared.generation.fetch_add(1, Ordering::SeqCst);
            self.shared.decoder_alive.store(false, Ordering::SeqCst);
            self.shared.paused.store(true, Ordering::SeqCst);
            self.shared.seeking.store(false, Ordering::SeqCst);
            self.shared.clear_next_sync();
            if let Ok(mut src) = self.shared.current_source.lock() {
                *src = None;
            }
            self.shared.clear_samples();
            self.shared.reset_clock(0);
            self.shared
                .current_loudness_db
                .store(f32::NAN.to_bits(), Ordering::SeqCst);
            self.shared
                .next_loudness_db
                .store(f32::NAN.to_bits(), Ordering::SeqCst);
            self.shared
                .sound_check_track_seq
                .fetch_add(1, Ordering::SeqCst);
            self.shared.set_state(BackendState::Stopped);
            Ok(())
        })
    }

    fn seek(&self, position_ms: u64) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            let dur = self.shared.duration_ms.load(Ordering::Relaxed);
            let clamped = if dur > 0 {
                position_ms.min(dur)
            } else {
                position_ms
            };
            self.shared.seeking.store(true, Ordering::SeqCst);
            self.shared.seek_seq.fetch_add(1, Ordering::SeqCst);
            self.shared.crossfade_active.store(false, Ordering::SeqCst);
            self.shared.crossfade_frame.store(0, Ordering::SeqCst);
            self.shared.clear_samples();
            self.shared.reset_clock(clamped);

            if !self.shared.decoder_alive.load(Ordering::SeqCst) {
                let src = self
                    .shared
                    .current_source
                    .lock()
                    .ok()
                    .and_then(|g| g.clone());
                let rh = self
                    .shared
                    .rt_handle
                    .lock()
                    .ok()
                    .and_then(|g| g.clone())
                    .unwrap_or_else(tokio::runtime::Handle::current);
                if let Some(active) = src {
                    let next_gen = self
                        .shared
                        .generation
                        .fetch_add(1, Ordering::SeqCst)
                        .wrapping_add(1);
                    self.shared.decode_eof.store(false, Ordering::SeqCst);
                    self.shared.clear_samples();
                    self.spawn_decode_loop(active, next_gen, clamped, rh);
                }
            } else if let Ok(mut sr) = self.shared.seek_request_ms.lock() {
                *sr = Some(clamped);
            }

            let _ = self.shared.events.send(PlaybackEvent::PositionUpdated {
                position_ms: clamped,
                duration_ms: dur,
            });
            Ok(())
        })
    }

    fn set_volume(&self, volume: f32) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            let v = volume.clamp(0.0, 1.0);
            self.shared.volume.store(v.to_bits(), Ordering::SeqCst);
            Ok(())
        })
    }

    fn state(&self) -> BackendState {
        u8_to_state(self.shared.state.load(Ordering::Relaxed))
    }

    fn position_ms(&self) -> u64 {
        self.shared.position_ms.load(Ordering::Relaxed)
    }

    fn duration_ms(&self) -> u64 {
        self.shared.duration_ms.load(Ordering::Relaxed)
    }

    fn current_format(&self) -> AudioFormat {
        self.shared
            .current_format
            .lock()
            .map(|f| *f)
            .unwrap_or(AudioFormat::Unknown)
    }

    fn sample_rate_hz(&self) -> u32 {
        self.shared.src_sample_rate.load(Ordering::Relaxed)
    }

    fn has_drm_cdm(&self) -> bool {
        self.cdm.is_loaded()
    }

    fn prepare_video(
        &self,
        source: LoadSource,
    ) -> BoxFuture<'_, Result<ResolvedVideoPlayback, PlaybackError>> {
        Box::pin(async move { fetch_playable_video_with_cdm(&self.http, &source, &self.cdm).await })
    }

    fn subscribe(&self) -> broadcast::Receiver<PlaybackEvent> {
        self.shared.events.subscribe()
    }

    fn clear_next(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            self.shared.clear_next_sync();
        })
    }

    fn set_crossfade_config(&self, config: CrossfadeConfig) {
        self.shared
            .gapless_enabled
            .store(config.gapless, Ordering::SeqCst);
        let mode_u8 = match config.mode {
            CrossfadeMode::Off => 0,
            CrossfadeMode::Automatic => 1,
            CrossfadeMode::Manual => 2,
        };
        self.shared.crossfade_mode.store(mode_u8, Ordering::SeqCst);
        self.shared.crossfade_manual_ms.store(
            config.manual_duration_ms.clamp(1000, 12000),
            Ordering::SeqCst,
        );
    }

    fn set_eq_config(&self, config: MuseicEqConfig) {
        self.shared.eq.set_config(config);
    }

    fn set_sound_check(&self, enabled: bool) {
        self.shared
            .sound_check_enabled
            .store(enabled, Ordering::SeqCst);
    }

    fn set_dolby_passthrough(&self, enabled: bool) {
        self.shared
            .passthrough_enabled
            .store(enabled, Ordering::SeqCst);
    }

    fn set_current_loudness_db(&self, loudness_db: Option<f64>) {
        let val = loudness_db
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or(f32::NAN);
        self.shared
            .current_loudness_db
            .store(val.to_bits(), Ordering::SeqCst);
    }

    fn fetch_full_audio(
        &self,
        source: LoadSource,
    ) -> BoxFuture<'_, Result<(Vec<u8>, AudioFormat), PlaybackError>> {
        Box::pin(async move {
            fetch_playable_audio_with_cdm(&self.http, &source, &self.cdm).await
        })
    }

    fn prepare_next(
        &self,
        source: LoadSource,
        plan: CrossfadePlan,
    ) -> BoxFuture<'_, Result<(), PlaybackError>> {
        Box::pin(async move {
            if source.preloaded_bytes.is_none() && source.url.trim().is_empty() {
                return Err(PlaybackError::MissingSource);
            }
            let rt_handle = tokio::runtime::Handle::current();
            let active_gen = self.shared.generation.load(Ordering::SeqCst);
            self.shared.clear_next_sync();
            let my_next_gen = self.shared.next_gen.load(Ordering::SeqCst);

            let prepared = if let Some(bytes) = source.preloaded_bytes {
                PreparedAudioStream::Progressive {
                    bytes,
                    format: source.metadata.audio_format,
                }
            } else {
                prepare_audio_stream_with_cdm(&self.http, &source, &self.cdm).await?
            };
            if self.shared.generation.load(Ordering::SeqCst) != active_gen
                || self.shared.next_gen.load(Ordering::SeqCst) != my_next_gen
            {
                return Ok(());
            }

            let (active_source, hls_fmt, summary, total_dur_ms) = match prepared {
                PreparedAudioStream::Progressive { bytes, format } => {
                    let arc_bytes = Arc::new(bytes);
                    let probe_bytes = Arc::clone(&arc_bytes);
                    let summary = tokio::task::spawn_blocking(move || {
                        decode_audio_bytes_internal(&probe_bytes, true)
                    })
                    .await
                    .map_err(|e| PlaybackError::Decode(e.to_string()))??;
                    let dur = summary.duration_ms;
                    (
                        ActiveDecodeSource::Progressive(arc_bytes),
                        format,
                        summary,
                        dur,
                    )
                }
                PreparedAudioStream::SegmentedHls {
                    init_plain,
                    segments,
                    total_duration_ms,
                    format,
                    encryption,
                    bearer_token,
                    user_token,
                    media_playlist_url,
                    is_live,
                    prefetched_seg0,
                    fallback,
                } => {
                    let seg_state = SegmentedStreamState::new(
                        self.http.clone(),
                        init_plain,
                        segments,
                        encryption,
                        bearer_token,
                        user_token,
                        media_playlist_url,
                        is_live,
                        prefetched_seg0,
                        fallback,
                    );
                    let seg0 = seg_state.get_segment(0).await?;
                    if self.shared.generation.load(Ordering::SeqCst) != active_gen
                        || self.shared.next_gen.load(Ordering::SeqCst) != my_next_gen
                    {
                        return Ok(());
                    }
                    let mut probe_buf = Vec::with_capacity(seg_state.init_plain.len() + seg0.len());
                    probe_buf.extend_from_slice(&seg_state.init_plain);
                    probe_buf.extend_from_slice(&seg0);
                    let summary = tokio::task::spawn_blocking(move || {
                        decode_audio_bytes_internal(&probe_buf, true)
                    })
                    .await
                    .map_err(|e| PlaybackError::Decode(e.to_string()))??;
                    let dur = if is_live {
                        0
                    } else if total_duration_ms > 0 {
                        total_duration_ms
                    } else {
                        summary.duration_ms
                    };
                    (
                        ActiveDecodeSource::Segmented(seg_state),
                        format,
                        summary,
                        dur,
                    )
                }
                PreparedAudioStream::LiveIcy {
                    stream_url,
                    content_type,
                    format,
                } => {
                    let summary = DecodedAudioSummary {
                        sample_rate: 44_100,
                        channels: 2,
                        decoded_frames: 0,
                        duration_ms: 0,
                        format,
                    };
                    (
                        ActiveDecodeSource::LiveIcy {
                            url: stream_url,
                            content_type,
                            http: self.http.clone(),
                        },
                        format,
                        summary,
                        0,
                    )
                }
            };

            if self.shared.generation.load(Ordering::SeqCst) != active_gen
                || self.shared.next_gen.load(Ordering::SeqCst) != my_next_gen
            {
                return Ok(());
            }

            let chosen_fmt = if hls_fmt != AudioFormat::Unknown {
                hls_fmt
            } else if source.metadata.audio_format != AudioFormat::Unknown {
                source.metadata.audio_format
            } else {
                summary.format
            };
            if let Ok(mut nf) = self.shared.next_format.lock() {
                *nf = chosen_fmt;
            }
            if let Ok(mut nm) = self.shared.next_meta.lock() {
                *nm = source.metadata.clone();
            }
            if let Ok(mut ns) = self.shared.next_source.lock() {
                *ns = Some(active_source.clone());
            }
            self.shared
                .next_src_sample_rate
                .store(summary.sample_rate, Ordering::Relaxed);
            self.shared
                .next_duration_ms
                .store(total_dur_ms, Ordering::SeqCst);
            self.shared
                .next_crossfade_ms
                .store(plan.duration_ms, Ordering::SeqCst);
            self.shared
                .next_crossfade_start_ms
                .store(plan.start_at_ms.unwrap_or(0), Ordering::SeqCst);
            self.shared
                .next_crossfade_curve
                .store(plan.curve.to_u8(), Ordering::SeqCst);
            self.shared
                .next_cf_out_exp
                .store(plan.out_curve_exp.clamp(0.60, 1.85).to_bits(), Ordering::SeqCst);
            self.shared
                .next_cf_in_exp
                .store(plan.in_curve_exp.clamp(0.60, 1.85).to_bits(), Ordering::SeqCst);
            self.shared
                .next_cf_in_fade_ratio
                .store(plan.in_fade_ratio.clamp(0.0, 1.0).to_bits(), Ordering::SeqCst);
            self.shared
                .next_cf_bass_swap
                .store(plan.bass_swap.clamp(0.0, 1.0).to_bits(), Ordering::SeqCst);
            self.shared
                .next_cf_rel_gain
                .store(plan.next_rel_gain.clamp(0.65, 1.50).to_bits(), Ordering::SeqCst);
            self.shared
                .next_allow_tail_overlap
                .store(plan.allow_tail_overlap, Ordering::SeqCst);
            let next_db = source
                .loudness_db
                .map(|v| v as f32)
                .filter(|v| v.is_finite())
                .unwrap_or(f32::NAN);
            self.shared
                .next_loudness_db
                .store(next_db.to_bits(), Ordering::SeqCst);

            self.spawn_next_decode_loop(active_source, active_gen, my_next_gen, rt_handle);

            let target_prebuffer_frames =
                (self.shared.out_sample_rate.load(Ordering::Relaxed) as usize) / 4;
            let deadline = Instant::now() + Duration::from_millis(2000);
            while Instant::now() < deadline {
                if self.shared.generation.load(Ordering::SeqCst) != active_gen
                    || self.shared.next_gen.load(Ordering::SeqCst) != my_next_gen
                {
                    return Ok(());
                }
                let buffered = self.shared.next_ring_frames.load(Ordering::Acquire);
                let eof = self.shared.next_decode_eof.load(Ordering::Relaxed);
                if buffered >= target_prebuffer_frames || eof {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
            if self.shared.generation.load(Ordering::SeqCst) == active_gen
                && self.shared.next_gen.load(Ordering::SeqCst) == my_next_gen
            {
                let out_sr = self
                    .shared
                    .out_sample_rate
                    .load(Ordering::Relaxed)
                    .max(44_100) as usize;
                let mut adjusted_cf = plan.duration_ms;
                let has_analysis_plan = plan.start_at_ms.is_some();
                {
                    let nr = self.shared.inactive_ring();
                    let max_trim_frames = (out_sr * 5 / 2).min(nr.len());
                    let trimmed = nr.trim_leading_silence_staged(max_trim_frames, 0.002);
                    if trimmed > 0 {
                        self.shared
                            .next_ring_frames
                            .store(nr.len(), Ordering::Release);
                        self.shared
                            .next_trimmed_frames
                            .store(trimmed as u64, Ordering::SeqCst);
                    }

                    let intro_frames = ((out_sr * 3) / 2).min(nr.len());
                    let intro_rms = nr.intro_rms_staged(intro_frames);

                    self.shared
                        .next_intro_quiet
                        .store(intro_rms < 0.045, Ordering::Relaxed);
                    if !has_analysis_plan
                        && self.shared.crossfade_mode.load(Ordering::Relaxed) == 1
                        && adjusted_cf > 0
                        && intro_rms > 0.16
                    {
                        adjusted_cf = adjusted_cf.min(2200);
                    }
                }
                self.shared
                    .next_crossfade_ms
                    .store(adjusted_cf, Ordering::SeqCst);
                self.shared.next_ready.store(true, Ordering::SeqCst);
            }
            Ok(())
        })
    }
}