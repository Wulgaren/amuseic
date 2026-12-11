use crate::eac3::{Eac3Decoder, extract_fmp4_audio_samples};
use crate::hls::inspect_fmp4_segment;
use crate::traits::{AudioFormat, PlaybackError};
use std::io::Cursor;
use symphonia::core::codecs::{
    CODEC_TYPE_AAC, CODEC_TYPE_ALAC, CODEC_TYPE_FLAC, CODEC_TYPE_MP3, DecoderOptions,
};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Debug, Clone)]
pub struct DecodedAudioSummary {
    pub sample_rate: u32,
    pub bit_depth: u32,
    pub channels: usize,
    pub decoded_frames: u64,
    pub duration_ms: u64,
    pub format: AudioFormat,
}

pub fn decode_audio_bytes(bytes: &[u8]) -> Result<DecodedAudioSummary, PlaybackError> {
    decode_audio_bytes_internal(bytes, false)
}

pub(super) fn decode_audio_bytes_internal(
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
    let mut bit_depth = params
        .bits_per_sample
        .or(params.bits_per_coded_sample)
        .unwrap_or(0);
    if params.codec == CODEC_TYPE_ALAC {
        if let Some(cfg) = crate::alac::extract_alac_config_from_init(bytes) {
            params.sample_rate = Some(cfg.sample_rate);
            if cfg.bit_depth > 0 {
                bit_depth = u32::from(cfg.bit_depth);
            }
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
        bit_depth,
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
        bit_depth: 0,
        channels: 2,
        decoded_frames,
        duration_ms: (decoded_frames * 1000) / u64::from(sample_rate.max(1)),
        format: AudioFormat::Ec3,
    })
}

pub(super) fn codec_to_audio_format(codec: symphonia::core::codecs::CodecType) -> AudioFormat {
    match codec {
        CODEC_TYPE_AAC => AudioFormat::Aac,
        CODEC_TYPE_ALAC => AudioFormat::Alac,
        CODEC_TYPE_FLAC => AudioFormat::Flac,
        CODEC_TYPE_MP3 => AudioFormat::Mp3,
        _ => AudioFormat::Pcm,
    }
}

