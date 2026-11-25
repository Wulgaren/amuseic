use amuseic_api::activity::PlayActivityClient;
use amuseic_api::client::AmpClient;
use amuseic_core::models::TrackItem;
use amuseic_musickit::controller::MusicKitController;
use amuseic_musickit::instance::{MusicKitConfig, MusicKitInstance};
use amuseic_musickit::storekit::{InMemoryCredentialStore, Reflector, StoreKit, StoreKitEndpoints};
use amuseic_playback::NativeHlsBackend;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn track(id: &str, preview_url: &str) -> TrackItem {
    TrackItem {
        id: id.to_owned(),
        track_number: 1,
        disc_number: 1,
        title: format!("Track {id}"),
        artist_name: "Artist".into(),
        album_name: "Album".into(),
        duration_ms: 10_000,
        artwork_url: String::new(),
        is_explicit: false,
        preview_url: preview_url.to_owned(),
        kind: "songs".into(),
        artist_id: "1".into(),
        album_id: "2".into(),
        share_url: String::new(),
        in_library: false,
        is_favorited: false,
        rating: 0,
        ..Default::default()
    }
}

fn make_wav_bytes() -> Vec<u8> {
    let sr: u32 = 44_100;
    let frames: u32 = 88_200;
    let data_bytes = frames * 4;
    let mut out = Vec::with_capacity((44 + data_bytes) as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sr.to_le_bytes());
    out.extend_from_slice(&(sr * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    out.resize(44 + data_bytes as usize, 0);
    out
}

#[tokio::test]
async fn concurrent_play_tracks_preempts_slower_previous_request() {
    unsafe {
        std::env::set_var("AMUSEIC_HEADLESS_AUDIO", "1");
    }
    let wav = make_wav_bytes();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let wav = wav.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                if req.contains("GET /slow.wav") {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\n\r\n",
                        wav.len()
                    );
                    let _ = sock.write_all(hdr.as_bytes()).await;
                    let _ = sock.write_all(&wav).await;
                } else {
                    let body = b"{}";
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
                        body.len()
                    );
                    let _ = sock.write_all(hdr.as_bytes()).await;
                    let _ = sock.write_all(body).await;
                }
            });
        }
    });

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fast_wav_path = std::env::temp_dir().join(format!("amuseic_fast_{stamp}.wav"));
    std::fs::write(&fast_wav_path, make_wav_bytes()).unwrap();

    let store = Arc::new(InMemoryCredentialStore::new());
    let http = reqwest::Client::new();
    let reflector = Reflector::with_domain_bases(http.clone(), Vec::new());
    let endpoints = StoreKitEndpoints {
        api_base: format!("http://{addr}"),
        itunes_buy_base: format!("http://{addr}"),
        play_base: format!("http://{addr}"),
    };
    let sk = Arc::new(StoreKit::with_dependencies(
        "dev-tok", store, reflector, http, endpoints,
    ));
    sk.apply_credentials("user-tok", Some(false), None, Some("us"))
        .await
        .unwrap();

    let instance = MusicKitInstance::new(
        MusicKitConfig {
            developer_token: "dev-tok".into(),
            ..Default::default()
        },
        sk,
    );
    let client = Arc::new(AmpClient::with_base_url(format!("http://{addr}")).unwrap());
    let backend = Arc::new(NativeHlsBackend::default());
    let activity = PlayActivityClient::new(reqwest::Client::new(), format!("http://{addr}/play"));

    let ctrl = Arc::new(MusicKitController::new(instance, client, backend, activity));
    let slow_t = track("A", &format!("http://{addr}/slow.wav"));
    let fast_t = track("B", &fast_wav_path.to_string_lossy());

    let c1 = Arc::clone(&ctrl);
    let h1 = tokio::spawn(async move { c1.play_tracks(vec![slow_t], 0, false, None).await });
    tokio::time::sleep(Duration::from_millis(40)).await;
    let c2 = Arc::clone(&ctrl);
    let h2 = tokio::spawn(async move { c2.play_tracks(vec![fast_t], 0, false, None).await });

    let _ = h1.await;
    h2.await.unwrap().unwrap();
    tokio::time::sleep(Duration::from_millis(260)).await;

    let snap = ctrl.snapshot().await;
    assert_eq!(snap.track_id, "B");
    assert!(snap.is_playing);

    let _ = std::fs::remove_file(fast_wav_path);
}
