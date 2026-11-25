use crate::traits::MediaMetadata;
use souvlaki::{MediaControlEvent, MediaControls, MediaPlayback, MediaPosition, PlatformConfig};
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsMediaCommand {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    SetPositionMs(u64),
    SeekOffsetMs(i64),
}

pub struct OsMediaControls {
    inner: Mutex<Option<MediaControls>>,
}

unsafe impl Send for OsMediaControls {}
unsafe impl Sync for OsMediaControls {}

impl OsMediaControls {
    pub fn new(cmd_tx: mpsc::Sender<OsMediaCommand>) -> Self {
        let config = PlatformConfig {
            dbus_name: "com.amuseic.app",
            display_name: "Amuseic",
            hwnd: None,
        };
        let controls = match MediaControls::new(config) {
            Ok(mut mc) => {
                if let Err(err) = mc.attach(move |event| {
                    let mapped = match event {
                        MediaControlEvent::Play => Some(OsMediaCommand::Play),
                        MediaControlEvent::Pause => Some(OsMediaCommand::Pause),
                        MediaControlEvent::Toggle => Some(OsMediaCommand::Toggle),
                        MediaControlEvent::Next => Some(OsMediaCommand::Next),
                        MediaControlEvent::Previous => Some(OsMediaCommand::Previous),
                        MediaControlEvent::Stop => Some(OsMediaCommand::Stop),
                        MediaControlEvent::SetPosition(pos) => {
                            Some(OsMediaCommand::SetPositionMs(pos.0.as_millis() as u64))
                        }
                        MediaControlEvent::SeekBy(dir, dur) => {
                            let ms = dur.as_millis() as i64;
                            Some(OsMediaCommand::SeekOffsetMs(match dir {
                                souvlaki::SeekDirection::Forward => ms,
                                souvlaki::SeekDirection::Backward => -ms,
                            }))
                        }
                        _ => None,
                    };
                    if let Some(cmd) = mapped {
                        let _ = cmd_tx.try_send(cmd);
                    }
                }) {
                    tracing::debug!("souvlaki attach skipped: {err:?}");
                }
                Some(mc)
            }
            Err(err) => {
                tracing::debug!("souvlaki unavailable in current environment: {err:?}");
                None
            }
        };

        Self {
            inner: Mutex::new(controls),
        }
    }

    pub fn update_metadata(&self, meta: &MediaMetadata) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let Some(mc) = guard.as_mut() else {
            return;
        };
        let dur = if meta.duration_ms > 0 {
            Some(Duration::from_millis(meta.duration_ms))
        } else {
            None
        };
        let cover_url = (!meta.artwork_url.is_empty()).then_some(meta.artwork_url.as_str());
        let _ = mc.set_metadata(souvlaki::MediaMetadata {
            title: Some(meta.title.as_str()),
            artist: (!meta.artist.is_empty()).then_some(meta.artist.as_str()),
            album: (!meta.album.is_empty()).then_some(meta.album.as_str()),
            cover_url,
            duration: dur,
        });
    }

    pub fn update_playback(&self, playing: bool, has_track: bool, position_ms: u64) {
        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        let Some(mc) = guard.as_mut() else {
            return;
        };
        let pb = if !has_track {
            MediaPlayback::Stopped
        } else if playing {
            MediaPlayback::Playing {
                progress: Some(MediaPosition(Duration::from_millis(position_ms))),
            }
        } else {
            MediaPlayback::Paused {
                progress: Some(MediaPosition(Duration::from_millis(position_ms))),
            }
        };
        let _ = mc.set_playback(pb);
    }
}
