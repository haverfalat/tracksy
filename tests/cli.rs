#![cfg(feature = "cli")]
use std::process::Command;

#[test]
fn help_exposes_download_and_collection_parameters() {
    let output = Command::new(env!("CARGO_BIN_EXE_tracksy"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).unwrap();
    for parameter in [
        "--format",
        "--bitrate",
        "--max-tracks",
        "--jobs",
        "--dry-run",
        "--color",
    ] {
        assert!(help.contains(parameter));
    }
}

#[test]
fn resolves_direct_links_as_clean_json_without_running_a_downloader() {
    let output = Command::new(env!("CARGO_BIN_EXE_tracksy"))
        .args([
            "https://music.youtube.com/watch?v=test",
            "--dry-run",
            "--json",
            "--color",
            "never",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        result["tracks"][0]["sources"][0]["provider"],
        "youtube_music"
    );
    assert!(!output.stdout.contains(&27));
}

#[cfg(unix)]
#[test]
fn cli_downloads_direct_links_using_the_registered_backend() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("backend.sh");
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/downloaders/success.sh"),
        &binary,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(
        &binary,
        r#"#!/bin/sh
previous=""
for argument in "$@"; do
 if [ "$previous" = "--paths" ]; then directory="$argument"; fi
 previous="$argument"
done
ffmpeg -v error -f lavfi -i anullsrc -t 0.1 -metadata "title=Example song" -metadata "artist=Example artist" -metadata "album=Example album" "$directory/test.mp3"
"#,
    )
    .unwrap();
    let destination = root.path().join("output");
    std::fs::create_dir(&destination).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_tracksy"))
        .current_dir(&destination)
        .args([
            "https://music.youtube.com/watch?v=test",
            "--downloader",
            "yt-dlp",
            "--json",
            "--yt-dlp",
        ])
        .arg(binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["completed"], 1);
    assert_eq!(result["failed"], 0);
    let path = result["results"][0]["outcome"]["download"]["files"][0]["path"]
        .as_str()
        .unwrap();
    assert!(std::path::Path::new(path).is_file());
    assert!(path.ends_with("Example artist - Example song.mp3"));
    assert_eq!(std::fs::read_dir(destination).unwrap().count(), 1);
    assert_eq!(result["results"][0]["track"]["album"], "Example album");
}
