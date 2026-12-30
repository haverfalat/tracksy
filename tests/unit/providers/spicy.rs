use super::*;
use serde_json::json;

#[test]
fn track_identifiers_are_validated_in_priority_order() {
    let mut q = LyricsQuery {
        spotify_id: Some("3D8NPb3UjTzQsomY6EuhOU".into()),
        isrc: Some("AB1231234567".into()),
        apple_music_id: Some("123".into()),
        ..Default::default()
    };
    assert_eq!(identifier(&q), q.spotify_id.as_deref());
    q.spotify_id = Some("../../invalid".into());
    assert_eq!(identifier(&q), q.isrc.as_deref());
    q.isrc = None;
    assert_eq!(identifier(&q), Some("123"));
}

#[test]
fn syllables_keep_word_times_and_credits() {
    let mut data = json!({"source":"spicy_lyrics","Type":"Syllable",
        "UploadAttribution":{"Uploader":{"username":"Alice","url":"https://spicylyrics.org/uid/1"},
            "Maker":{"username":"Bob","url":"https://spicylyrics.org/uid/2"}},
        "Content":[{"Type":"Interlude"},{"Type":"Vocal","Lead":{"Syllables":[
            {"Text":"Ex","StartTime":0.1,"EndTime":0.2,"IsPartOfWord":true},
            {"Text":"ample","StartTime":0.2,"EndTime":0.8},
            {"Text":"text","StartTime":1.02,"EndTime":1.5}]}}]});
    let lyrics = parse(&data).unwrap();
    assert_eq!(lyrics.plain, "Example text");
    assert_eq!(lyrics.lines[0].words[0].end_ms, 800);
    assert_eq!(lyrics.lines[0].words[1].start_ms, 1020);
    assert_eq!(lyrics.lrc.as_deref(), Some("[00:00.10] Example text"));
    assert_eq!(lyrics.attribution.unwrap().maker.unwrap().username, "Bob");
    data["UploadAttribution"] = Value::Null;
    assert!(parse(&data).is_none());
}

#[test]
fn static_and_line_sync() {
    let plain =
        parse(&json!({"source":"apple_music","Type":"Static","Lines":[{"Text":"Test"}]})).unwrap();
    assert_eq!(plain.sync, SyncLevel::Plain);
    assert!(plain.lrc.is_none());
    assert!(plain.attribution.unwrap().uploader.is_none());
    let line=parse(&json!({"source":"apple_music","Type":"Line","Content":[{"Text":"Test","StartTime":1.23,"EndTime":3}]})).unwrap();
    assert_eq!(line.lrc.as_deref(), Some("[00:01.23] Test"));
    assert_eq!(line.lines[0].start_ms, Some(1230));
    assert_eq!(line.lines[0].end_ms, Some(3000));
}

#[tokio::test]
async fn authenticated_search_then_lookup() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let api = format!("http://{}/v1", server.local_addr().unwrap());
    let handler = std::thread::spawn(move || {
        for (path, body) in [
            (
                "/v1/tracks/search?title=Test&artist=Example&duration=123.456",
                json!({"results":[{"tier":"exact","id":"3D8NPb3UjTzQsomY6EuhOU"}]}),
            ),
            (
                "/v1/lyrics/3D8NPb3UjTzQsomY6EuhOU",
                json!({"source":"apple_music","Type":"Static","Lines":[{"Text":"Sample"}]}),
            ),
        ] {
            let (mut socket, _) = server.accept().unwrap();
            let mut request = Vec::new();
            for byte in (&mut socket).bytes() {
                request.push(byte.unwrap());
                if request.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            let request = String::from_utf8(request).unwrap();
            assert!(request.starts_with(&format!("GET {path} ")));
            assert!(
                request
                    .to_lowercase()
                    .contains("authorization: bearer test-only")
            );
            let data = json!({"Body":body}).to_string();
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                data.len(),
                data
            )
            .unwrap();
        }
    });
    let q = LyricsQuery {
        title: "Test".into(),
        artist: "Example".into(),
        duration_ms: Some(123456),
        ..Default::default()
    };
    let http = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .unwrap();
    let lyrics = lookup(&http, &q, "test-only", &api).await.unwrap().unwrap();
    assert_eq!(lyrics.plain, "Sample");
    handler.join().unwrap();
}

#[tokio::test]
async fn secrets_are_omitted_and_missing_keys_report_errors() {
    let cfg: crate::ClientConfig = serde_json::from_value(
        json!({"lyrics":{"providers":["spicy_lyrics"],"spicyLyrics":{"secretKey":"test-secret"}}}),
    )
    .unwrap();
    assert!(!format!("{cfg:?}").contains("test-secret"));
    let client = crate::Tracksy::from_config(cfg).unwrap();
    assert!(
        !serde_json::to_string(&client.info())
            .unwrap()
            .contains("test-secret")
    );
    let q = LyricsQuery {
        title: "Example".into(),
        ..Default::default()
    };
    assert!(
        crate::Tracksy::new()
            .unwrap()
            .try_lyrics(&q, Some(&[LyricsProvider::SpicyLyrics]))
            .await
            .is_err()
    );
}
