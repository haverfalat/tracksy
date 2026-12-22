#![cfg(unix)]
use tracksy::downloaders::{DownloadOptions, DownloaderConfig, YtDlpConfig};
use tracksy::pipeline::CollectionOptions;
use tracksy::{Item, Kind, Source, SourcePlatform, Tracksy};

fn track(title: &str, album: &str) -> Item {
    Item {
        kind: Kind::Track,
        title: title.into(),
        artists: vec!["Artist".into()],
        album: Some(album.into()),
        release_date: Some("2026-01-01".into()),
        duration_ms: Some(1000),
        isrc: None,
        artwork_url: None,
        sources: vec![Source {
            provider: SourcePlatform::YoutubeMusic,
            id: title.into(),
            url: format!("https://music.youtube.com/watch?v={title}"),
        }],
    }
}

fn setup(root: &std::path::Path) -> (Tracksy, CollectionOptions) {
    use std::os::unix::fs::PermissionsExt;
    let binary = root.join("backend.sh");
    std::fs::write(
        &binary,
        r#"#!/bin/sh
previous=""
for argument in "$@"; do
 if [ "$previous" = "--paths" ]; then directory="$argument"; fi
 previous="$argument"
done
ffmpeg -v error -f lavfi -i anullsrc -t 0.1 "$directory/audio.mp3"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    let client = Tracksy::new().unwrap();
    client
        .register_downloader(DownloaderConfig::YtDlp {
            id: "test".into(),
            sources: None,
            options: YtDlpConfig {
                executable: binary,
                ..Default::default()
            },
        })
        .unwrap();
    let options = CollectionOptions {
        enrich: false,
        jobs: 3,
        download: DownloadOptions {
            directory: root.join("output"),
            ..Default::default()
        },
        ..Default::default()
    };
    (client, options)
}

#[tokio::test]
async fn one_track_album_keeps_directory_number_and_tags() {
    let root = tempfile::tempdir().unwrap();
    let (client, options) = setup(root.path());
    let summary = client
        .download_collection(vec![track("Song", "Album")], true, &options)
        .await;
    assert_eq!(summary.completed, 1, "{summary:?}");
    let path = &summary.results[0]
        .outcome
        .as_ref()
        .unwrap()
        .download
        .as_ref()
        .unwrap()
        .files[0]
        .path;
    assert!(path.ends_with("Artist - Album/01 Artist - Song.mp3"));
    let tags = std::process::Command::new("ffprobe")
        .args(["-v", "error", "-show_format", "-of", "json"])
        .arg(path)
        .output()
        .unwrap();
    let tags: serde_json::Value = serde_json::from_slice(&tags.stdout).unwrap();
    assert_eq!(tags["format"]["tags"]["track"], "1");
}

#[tokio::test]
async fn collisions_fail_without_replacing_existing_audio() {
    let root = tempfile::tempdir().unwrap();
    let (client, options) = setup(root.path());
    std::fs::create_dir_all(&options.download.directory).unwrap();
    let existing = options.download.directory.join("Artist - Song.mp3");
    std::fs::write(&existing, b"existing recording").unwrap();
    let summary = client
        .download_collection(vec![track("Song", "Album")], false, &options)
        .await;
    assert_eq!(summary.completed, 0);
    assert_eq!(summary.failed, 1);
    assert!(
        summary.results[0]
            .error
            .as_ref()
            .unwrap()
            .contains("already exists")
    );
    assert_eq!(std::fs::read(existing).unwrap(), b"existing recording");
    assert_eq!(
        std::fs::read_dir(&options.download.directory)
            .unwrap()
            .count(),
        1
    );
}

#[tokio::test]
async fn concurrent_collections_restart_numbering_per_album() {
    let root = tempfile::tempdir().unwrap();
    let (client, options) = setup(root.path());
    let summary = client
        .download_collection(
            vec![
                track("One", "First"),
                track("Two", "First"),
                track("Three", "Second"),
            ],
            true,
            &options,
        )
        .await;
    assert_eq!(summary.completed, 3, "{summary:?}");
    for path in [
        "Artist - First/01 Artist - One.mp3",
        "Artist - First/02 Artist - Two.mp3",
        "Artist - Second/01 Artist - Three.mp3",
    ] {
        assert!(options.download.directory.join(path).is_file());
    }
}
