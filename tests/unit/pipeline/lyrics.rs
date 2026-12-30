use super::*;
use crate::lyrics::{LyricsProvider, format};
use crate::pipeline::DEFAULT_SINGLE;
use std::process::Command;

fn track() -> Item {
    Item {
        kind: crate::Kind::Track,
        title: "Test".into(),
        artists: vec!["Example".into()],
        album: None,
        duration_ms: None,
        release_date: None,
        isrc: None,
        artwork_url: None,
        sources: vec![],
    }
}

#[tokio::test]
async fn spicy_plain_text_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let lyrics = format::from_plain(LyricsProvider::SpicyLyrics, "Sample text").unwrap();
    let path = save_lyrics_only(&track(), &lyrics, dir.path(), DEFAULT_SINGLE, false, 1)
        .await
        .unwrap();
    assert!(path.ends_with("Example - Test.txt"));
    assert_eq!(std::fs::read_to_string(path).unwrap(), "Sample text");
}

#[tokio::test]
#[ignore = "requires ffmpeg and ffprobe"]
async fn spicy_tags_and_sidecars_match() {
    let client = Tracksy::new().unwrap();
    let track = track();
    let plan = OutputPlan::legacy(&track, DEFAULT_SINGLE, false, 1);
    let text = "[00:00.10] Sample text";
    let lyrics = format::from_lrc(LyricsProvider::SpicyLyrics, text).unwrap();
    for ext in ["mp3", "flac", "m4a", "opus", "ogg"] {
        let dir = tempfile::tempdir().unwrap();
        let staged = dir.path().join(format!("silent.{ext}"));
        assert!(
            Command::new("ffmpeg")
                .args([
                    "-loglevel",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "anullsrc",
                    "-t",
                    "0.2"
                ])
                .arg(&staged)
                .status()
                .unwrap()
                .success()
        );
        let published = publish(
            &client,
            &track,
            &staged,
            dir.path(),
            &plan,
            Some(&lyrics),
            true,
            true,
        )
        .await
        .unwrap();
        let tags = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format_tags:stream_tags",
                "-of",
                "json",
            ])
            .arg(&published)
            .output()
            .unwrap();
        let tags = String::from_utf8(tags.stdout).unwrap();
        assert!(tags.contains(text), "{ext} tags: {tags}");
        assert_eq!(
            std::fs::read_to_string(published.with_extension("lrc")).unwrap(),
            text
        );
    }
}
