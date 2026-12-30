use super::common::track;
use futures::future::BoxFuture;
use std::path::Path;
use tracksy::downloaders::{
    AudioFormat, AudioQuality, DownloadError, DownloadOptions, DownloadProvider, DownloaderInfo,
    Registry, SourceQuality,
};
use tracksy::{Source, SourcePlatform};

struct Fixture;
impl DownloadProvider for Fixture {
    fn info(&self) -> DownloaderInfo {
        DownloaderInfo {
            id: "fixture".into(),
            engine: "fixture".into(),
            sources: vec![SourcePlatform::YoutubeMusic, SourcePlatform::Soundcloud],
            formats: vec![AudioFormat::Mp3],
            qualities: vec![AudioQuality::Best],
        }
    }
    fn source_quality<'a>(
        &'a self,
        source: &'a Source,
        _: &'a DownloadOptions,
    ) -> BoxFuture<'a, Option<SourceQuality>> {
        Box::pin(async move {
            match source.id.as_str() {
                "high" | "stall" | "broken" => Some(SourceQuality::Lossless),
                "unknown" => None,
                _ => Some(SourceQuality::LossyKbps(128)),
            }
        })
    }
    fn download<'a>(
        &'a self,
        source: &'a Source,
        _: &'a DownloadOptions,
        staging: &'a Path,
    ) -> BoxFuture<'a, Result<(), DownloadError>> {
        Box::pin(async move {
            match source.id.as_str() {
                "stall" => std::future::pending().await,
                "denied" => Err(DownloadError::Process(
                    "ERROR: unable to download video data: HTTP Error 403: Forbidden".into(),
                )),
                "private" => Err(DownloadError::Process(
                    "ERROR: Private video: HTTP Error 403: Forbidden".into(),
                )),
                "broken" | "unknown" => Err(DownloadError::Process("fixture failure".into())),
                _ => {
                    std::fs::write(staging.join("fixture.mp3"), b"fixture")?;
                    Ok(())
                }
            }
        })
    }
}

async fn run(first: &str, second: &str, fallback: bool) -> tracksy::downloaders::DownloadOutcome {
    let registry = Registry::default();
    registry.register(Fixture).unwrap();
    let mut item = track();
    item.sources[0].id = first.into();
    item.sources[1].id = second.into();
    let mut duplicate = item.sources[0].clone();
    duplicate.url.push_str("?tracking=duplicate");
    item.sources.push(duplicate);
    let root = tempfile::tempdir().unwrap();
    let options = DownloadOptions {
        directory: root.path().to_owned(),
        timeout_ms: 1000,
        fallback,
        ..Default::default()
    };
    registry.download(&item, &options).await.unwrap()
}

#[tokio::test]
async fn quality_beats_registration_order_and_stops_on_success() {
    let result = run("high", "low", true).await;
    assert_eq!(result.download.unwrap().source.id, "high");
    assert!(result.failures.is_empty());
}

#[tokio::test]
async fn timeout_leaves_room_for_the_next_source() {
    let result = run("stall", "low", true).await;
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].source.id, "stall");
    assert_eq!(result.download.unwrap().source.id, "low");
}

#[tokio::test]
async fn tries_unknown_last_without_repeating_duplicates() {
    let result = run("broken", "unknown", true).await;
    assert!(result.download.is_none());
    assert_eq!(
        result
            .failures
            .iter()
            .map(|f| f.source.id.as_str())
            .collect::<Vec<_>>(),
        ["broken", "unknown"]
    );
}

#[tokio::test]
async fn disabling_fallback_keeps_the_best_attempt_only() {
    let result = run("broken", "low", false).await;
    assert!(result.download.is_none());
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].source.id, "broken");
}

#[tokio::test]
async fn retries_only_media_transfer_once_after_other_candidates() {
    let registry = Registry::default();
    registry.register(Fixture).unwrap();
    let mut item = track();
    item.sources[1].id = "denied".into();
    item.sources[0].id = "unknown".into();
    let root = tempfile::tempdir().unwrap();
    let mut options = DownloadOptions {
        directory: root.path().to_owned(),
        timeout_ms: 5000,
        ..Default::default()
    };
    let outcome = registry.download(&item, &options).await.unwrap();
    let attempts: Vec<_> = outcome
        .failures
        .iter()
        .map(|f| f.source.id.as_str())
        .collect();
    assert_eq!(attempts, ["denied", "unknown", "denied"]);
    item.sources.remove(0);
    options.fallback = false;
    assert_eq!(
        registry
            .download(&item, &options)
            .await
            .unwrap()
            .failures
            .len(),
        1
    );
    options.fallback = true;
    item.sources[0].id = "private".into();
    assert_eq!(
        registry
            .download(&item, &options)
            .await
            .unwrap()
            .failures
            .len(),
        1
    );
}
