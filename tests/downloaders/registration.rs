use super::common::{configure, track};
use tracksy::SourcePlatform;
use tracksy::downloaders::{AudioFormat, DownloadOptions, DownloaderConfig, Registry};

#[test]
fn routes_only_declared_platforms_and_requested_formats() {
    let registry = Registry::default();
    configure(
        &registry,
        serde_json::json!({"id":"lucida", "engine":"lucida"}),
    );
    configure(&registry, serde_json::json!({"id":"yt", "engine":"yt_dlp"}));
    let options = DownloadOptions {
        format: AudioFormat::Original,
        ..Default::default()
    };
    let candidates = registry.candidates(&track(), &options).unwrap();
    assert_eq!(candidates.len(), 3);
    assert_eq!(candidates[0].downloader, "lucida");
    assert_eq!(candidates[1].source.provider, SourcePlatform::YoutubeMusic);
    let mp3 = DownloadOptions {
        format: AudioFormat::Mp3,
        ..options
    };
    assert!(
        registry
            .candidates(&track(), &mp3)
            .unwrap()
            .iter()
            .all(|candidate| candidate.downloader == "yt")
    );
}

#[test]
fn supports_source_restrictions_and_rejects_duplicate_ids() {
    let registry = Registry::default();
    let config = serde_json::json!({"id":"yt", "engine":"yt_dlp", "sources":["soundcloud"]});
    configure(&registry, config.clone());
    assert!(
        registry
            .configure(serde_json::from_value(config).unwrap())
            .is_err()
    );
    let candidates = registry
        .candidates(&track(), &DownloadOptions::default())
        .unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].source.provider, SourcePlatform::Soundcloud);
}

#[test]
fn rejects_unverified_platform_claims_unknown_options_and_invalid_bitrates() {
    let registry = Registry::default();
    let config: DownloaderConfig = serde_json::from_value(
        serde_json::json!({"id":"lucida", "engine":"lucida", "sources":["deezer"]}),
    )
    .unwrap();
    assert!(registry.configure(config).is_err());
    assert!(
        serde_json::from_value::<DownloaderConfig>(
            serde_json::json!({"id":"yt", "engine":"yt_dlp", "options":{"unknown":true}})
        )
        .is_err()
    );
    configure(&registry, serde_json::json!({"id":"yt", "engine":"yt_dlp"}));
    let options = DownloadOptions {
        format: AudioFormat::Original,
        bitrate_kbps: Some(320),
        ..Default::default()
    };
    assert!(registry.candidates(&track(), &options).is_err());
    let mut invalid = track();
    invalid.sources[0].url = "file:///etc/passwd".into();
    assert!(
        registry
            .candidates(&invalid, &DownloadOptions::default())
            .is_err()
    );
}
