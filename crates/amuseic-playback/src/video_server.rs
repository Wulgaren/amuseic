use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SubtitleCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SubtitleTrack {
    pub language: String,
    pub name: String,
    pub cues: Vec<SubtitleCue>,
}

pub struct HlsServeMedia {
    pub master_m3u8: String,
    pub video_m3u8: String,
    pub audio_m3u8: Option<String>,
    pub files: HashMap<String, (&'static str, Vec<u8>)>,
}

#[derive(Clone)]
pub struct LocalHlsServerHandle {
    pub master_url: String,
    stop: Arc<AtomicBool>,
}

impl Drop for LocalHlsServerHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl std::fmt::Debug for LocalHlsServerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalHlsServerHandle")
            .field("master_url", &self.master_url)
            .finish()
    }
}

pub async fn start_local_hls_server(media: HlsServeMedia) -> std::io::Result<LocalHlsServerHandle> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let master_url = format!("http://127.0.0.1:{port}/master.m3u8");
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = stop.clone();

    let mut routes: HashMap<String, (&'static str, Vec<u8>)> = media.files;
    routes.insert(
        "/master.m3u8".into(),
        (
            "application/vnd.apple.mpegurl",
            media.master_m3u8.into_bytes(),
        ),
    );
    routes.insert(
        "/video.m3u8".into(),
        (
            "application/vnd.apple.mpegurl",
            media.video_m3u8.into_bytes(),
        ),
    );
    if let Some(am) = media.audio_m3u8 {
        routes.insert(
            "/audio.m3u8".into(),
            ("application/vnd.apple.mpegurl", am.into_bytes()),
        );
    }
    let routes = Arc::new(routes);

    tokio::spawn(async move {
        loop {
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }
            let accept =
                tokio::time::timeout(std::time::Duration::from_millis(250), listener.accept())
                    .await;
            let Ok(Ok((mut sock, _))) = accept else {
                continue;
            };
            let routes = routes.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let Ok(n) = sock.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    return;
                }
                let req = String::from_utf8_lossy(&buf[..n]);
                let mut lines = req.lines();
                let first = lines.next().unwrap_or("");
                let mut parts = first.split_whitespace();
                let method = parts.next().unwrap_or("GET");
                let raw_path = parts.next().unwrap_or("/");
                let path = raw_path.split('?').next().unwrap_or(raw_path);

                let mut range_hdr: Option<&str> = None;
                for line in lines {
                    if let Some((k, v)) = line.split_once(':') {
                        if k.trim().eq_ignore_ascii_case("range") {
                            range_hdr = Some(v.trim());
                            break;
                        }
                    }
                }

                let Some((ctype, data)) = routes.get(path) else {
                    let _ = sock
                        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                        .await;
                    return;
                };

                let total = data.len();
                let mut start = 0usize;
                let mut end = total.saturating_sub(1);
                let mut is_partial = false;
                if let Some(r) = range_hdr.and_then(|s| s.strip_prefix("bytes=")) {
                    if let Some((a, b)) = r.split_once('-') {
                        if let Ok(sa) = a.trim().parse::<usize>() {
                            start = sa.min(total);
                            end = b
                                .trim()
                                .parse::<usize>()
                                .map(|eb| eb.min(total.saturating_sub(1)))
                                .unwrap_or_else(|_| total.saturating_sub(1));
                            is_partial = start <= end && total > 0;
                        }
                    }
                }

                let slice = if total == 0 || start >= total || start > end {
                    &[][..]
                } else {
                    &data[start..=end]
                };
                let status = if is_partial {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                let range_line = if is_partial {
                    format!("Content-Range: bytes {start}-{end}/{total}\r\n")
                } else {
                    String::new()
                };
                let hdr = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nAccept-Ranges: bytes\r\n{range_line}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    slice.len()
                );
                let _ = sock.write_all(hdr.as_bytes()).await;
                if method != "HEAD" && !slice.is_empty() {
                    let _ = sock.write_all(slice).await;
                }
            });
        }
    });

    Ok(LocalHlsServerHandle { master_url, stop })
}
