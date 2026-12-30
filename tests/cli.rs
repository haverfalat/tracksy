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
        "--no-progress",
        "--dry-run",
        "--color",
    ] {
        assert!(help.contains(parameter));
    }
}

#[test]
fn dry_run_previews_paths_without_progress_bars() {
    let output = Command::new(env!("CARGO_BIN_EXE_tracksy"))
        .args([
            "https://listen.tidal.com/track/123",
            "--dry-run",
            "--color",
            "never",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let preview = String::from_utf8_lossy(&output.stderr);
    assert!(
        preview.contains("PATH ") && preview.contains("Unknown artist - 123.mp3"),
        "{preview}"
    );
}

#[test]
fn log_mode_is_plain_and_quiet_suppresses_previews() {
    let run = |flag: &str| {
        Command::new(env!("CARGO_BIN_EXE_tracksy"))
            .args([
                "https://listen.tidal.com/track/123",
                "--dry-run",
                "--no-progress",
                "--color",
                "never",
                flag,
            ])
            .output()
            .unwrap()
    };
    let verbose = run("--verbose");
    assert!(verbose.status.success());
    let log = String::from_utf8_lossy(&verbose.stderr);
    assert!(
        log.contains("SOURCE") && log.contains("Tidal") && !log.contains('\x1b'),
        "{log}"
    );
    let quiet = run("--quiet");
    assert!(quiet.status.success() && quiet.stdout.is_empty() && quiet.stderr.is_empty());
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
    assert!(output.stderr.is_empty());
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

#[test]
fn persistent_settings_validate_before_writing_and_respect_flags() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_tracksy"))
            .env("TRACKSY_CONFIG", &file)
            .env("SPICY_LYRICS_SECRET_KEY", "test-secret")
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["config", "setup", "--spicy-lyrics"]).status.success());
    assert!(!run(&["config", "init"]).status.success());
    assert!(run(&["config", "set", "jobs", "3"]).status.success());
    assert!(
        run(&["config", "set", "download.format", "flac"])
            .status
            .success()
    );
    assert!(!run(&["config", "set", "jobs", "0"]).status.success());
    assert!(
        !run(&[
            "config",
            "set",
            "lyrics.spicyLyrics.secretKey",
            "test-secret"
        ])
        .status
        .success()
    );
    for name in ["show", "check"] {
        let output = run(&["config", name]);
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("test-secret"));
    }
    let settings: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(settings["jobs"], 3);
    assert_eq!(settings["lyrics"]["providers"][0], "spicy_lyrics");
    let preview = run(&["https://listen.tidal.com/track/123", "--dry-run"]);
    assert!(String::from_utf8_lossy(&preview.stderr).contains("123.flac"));
    let preview = run(&[
        "https://listen.tidal.com/track/123",
        "--dry-run",
        "--format",
        "mp3",
    ]);
    assert!(String::from_utf8_lossy(&preview.stderr).contains("123.mp3"));
    assert!(run(&["config", "unset", "jobs"]).status.success());
    let export = Command::new(env!("CARGO_BIN_EXE_tracksy"))
        .env("TRACKSY_CONFIG", &file)
        .env_remove("SPICY_LYRICS_SECRET_KEY")
        .args([
            "https://listen.tidal.com/track/123",
            "--lyrics-only",
            "--lyrics-providers",
            "spicy_lyrics",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(!export.status.success() && export.stdout.is_empty());
    assert!(String::from_utf8_lossy(&export.stderr).contains("developer key"));
}
