use super::common::{configure, executable, source};
use tracksy::downloaders::{AudioFormat, DownloadOptions, Registry};

#[tokio::test]
async fn executes_adapter_and_publishes_one_file_in_a_unique_directory() {
    let root = tempfile::tempdir().unwrap();
    let binary = executable(root.path(), "success.sh");
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"executable":binary}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Mp3,
        bitrate_kbps: Some(320),
        ..Default::default()
    };
    let result = registry.download_source(&source(), &options).await.unwrap();
    let result = result.download.unwrap();
    assert_eq!(result.files.len(), 1);
    assert_eq!(result.files[0].extension, "mp3");
    assert!(result.files[0].bytes > 0);
    let args =
        std::fs::read_to_string(result.files[0].path.parent().unwrap().join("arguments.txt"))
            .unwrap();
    assert!(args.contains("--ignore-config\n"));
    assert!(args.contains("--audio-quality\n320K\n"));
    assert!(args.ends_with(&format!("--\n{}\n", source().url)));
    let second = registry
        .download_source(&source(), &options)
        .await
        .unwrap()
        .download
        .unwrap();
    assert_ne!(result.files[0].path, second.files[0].path);
    assert!(result.files[0].path.exists());
}

#[tokio::test]
async fn forwards_lucida_configuration_without_changing_original_quality() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"lucida", "engine":"lucida", "options":{
            "executable":executable(root.path(), "success.sh"), "country":"DE", "metadata":false, "cover":false, "private":true
        }}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        format: AudioFormat::Original,
        ..Default::default()
    };
    let result = registry
        .download_source(&source(), &options)
        .await
        .unwrap()
        .download
        .unwrap();
    let args =
        std::fs::read_to_string(result.files[0].path.parent().unwrap().join("arguments.txt"))
            .unwrap();
    assert!(args.contains("--country\nDE\n"));
    assert!(args.contains("--private\n"));
    assert!(args.contains("--no-metadata\n"));
    assert!(args.contains("--skip-cover\n"));
}

#[tokio::test]
async fn defaults_to_mp3_at_320kbps() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"executable":executable(root.path(), "success.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        ..Default::default()
    };
    assert_eq!(options.format, AudioFormat::Mp3);
    let result = registry.download_source(&source(), &options).await.unwrap();
    let result = result.download.unwrap();
    assert_eq!(result.files[0].extension, "mp3");
    let args =
        std::fs::read_to_string(result.files[0].path.parent().unwrap().join("arguments.txt"))
            .unwrap();
    assert!(args.contains("--audio-format\nmp3\n"));
    assert!(args.contains("--audio-quality\n320K\n"));
}

#[tokio::test]
async fn concurrent_downloads_publish_distinct_jobs() {
    let root = tempfile::tempdir().unwrap();
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"executable":executable(root.path(), "success.sh")}}),
    );
    let options = DownloadOptions {
        directory: root.path().join("output"),
        ..Default::default()
    };
    let source = source();
    let (a, b) = tokio::join!(
        registry.download_source(&source, &options),
        registry.download_source(&source, &options)
    );
    let a = a.unwrap().download.unwrap().files.remove(0).path;
    let b = b.unwrap().download.unwrap().files.remove(0).path;
    assert_ne!(a, b);
    assert!(a.exists() && b.exists());
}
