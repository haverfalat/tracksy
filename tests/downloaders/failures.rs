use super::common::{configure, executable, source};
use tracksy::downloaders::{AudioFormat, DownloadOptions, Registry};

#[tokio::test]
async fn falls_back_from_failed_lucida_to_ytdlp_and_reports_attempts() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"lucida", "engine":"lucida", "options":{"executable":executable(root.path(), "failure.sh")}}),
    );
    configure(
        &registry,
        serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"executable":executable(root.path(), "success.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Original,
        ..Default::default()
    };
    let outcome = registry.download_source(&source(), &options).await.unwrap();
    assert_eq!(outcome.download.unwrap().downloader, "yt");
    assert_eq!(outcome.failures.len(), 1);
    assert_eq!(outcome.failures[0].downloader, "lucida");
    assert!(std::fs::read_dir(&options.directory).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with('.')
    }));
}

#[tokio::test]
async fn detects_successful_exit_without_audio_and_honors_no_fallback() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"empty", "engine":"lucida", "options":{"executable":executable(root.path(), "empty.sh")}}),
    );
    configure(
        &registry,
        serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"executable":executable(root.path(), "success.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Original,
        fallback: false,
        ..Default::default()
    };
    let outcome = registry.download_source(&source(), &options).await.unwrap();
    assert!(outcome.download.is_none());
    assert_eq!(outcome.failures.len(), 1);
    assert!(
        std::fs::read_dir(&options.directory)
            .unwrap()
            .next()
            .is_none()
    );
}

#[tokio::test]
async fn bounds_backend_runtime_and_cleans_staging() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"slow", "engine":"lucida", "options":{"executable":executable(root.path(), "stall.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Original,
        timeout_ms: 50,
        ..Default::default()
    };
    let start = std::time::Instant::now();
    let outcome = registry.download_source(&source(), &options).await.unwrap();
    assert!(outcome.download.is_none());
    assert!(outcome.failures[0].message.contains("time budget"));
    assert!(start.elapsed() < std::time::Duration::from_secs(2));
    assert!(
        std::fs::read_dir(&options.directory)
            .unwrap()
            .next()
            .is_none()
    );
}

#[tokio::test]
async fn removes_audio_written_by_a_failed_backend() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"partial", "engine":"lucida", "options":{"executable":executable(root.path(), "partial.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Original,
        ..Default::default()
    };
    let outcome = registry.download_source(&source(), &options).await.unwrap();
    assert!(outcome.download.is_none());
    assert_eq!(outcome.failures.len(), 1);
    assert!(
        std::fs::read_dir(&options.directory)
            .unwrap()
            .next()
            .is_none()
    );
}
