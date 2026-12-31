mod client;
mod config;
mod error;
mod models;
mod options;
mod output;
mod process;
mod progress;
pub(crate) mod providers;
mod registry;
mod validation;

pub use config::{DownloaderConfig, LucidaConfig, YtDlpConfig};
pub use error::DownloadError;
pub use models::{
    DownloadCandidate, DownloadFailure, DownloadOutcome, DownloadResult, DownloadedFile,
    DownloaderInfo, StreamInfo, StreamOutcome,
};
pub use options::{AudioFormat, AudioQuality, DownloadOptions};
pub use progress::DownloadProgress;
pub use registry::Registry;

use crate::{Source, SourcePlatform};
use futures::future::BoxFuture;
use std::path::Path;

/// Source audio before conversion. A bitrate is an estimate, not the output encoder setting.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SourceQuality {
    LossyKbps(u32),
    Lossless,
}

/// Implement this trait to register another Rust downloader.
/// Write one completed audio file within the supplied staging directory.
pub trait DownloadProvider: Send + Sync {
    fn info(&self) -> DownloaderInfo;

    /// Optional metadata-only probe. Unknown quality never disqualifies a source.
    fn source_quality<'a>(
        &'a self,
        _source: &'a Source,
        _options: &'a DownloadOptions,
    ) -> BoxFuture<'a, Option<SourceQuality>> {
        Box::pin(async { None })
    }

    /// Optional direct playable audio stream resolution for music player backends.
    fn stream<'a>(
        &'a self,
        _source: &'a Source,
        _options: &'a DownloadOptions,
    ) -> BoxFuture<'a, Result<Option<StreamInfo>, DownloadError>> {
        Box::pin(async { Ok(None) })
    }

    fn download<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
        staging: &'a Path,
    ) -> BoxFuture<'a, Result<(), DownloadError>>;
}

fn configured_sources(
    requested: Option<Vec<SourcePlatform>>,
    supported: &[SourcePlatform],
) -> Result<Vec<SourcePlatform>, DownloadError> {
    let sources = requested.unwrap_or_else(|| supported.to_vec());
    if sources.is_empty() || sources.iter().any(|source| !supported.contains(source)) {
        return Err(DownloadError::InvalidOptions(
            "sources must be a nonempty subset of the adapter's supported platforms".into(),
        ));
    }
    let mut unique = Vec::new();
    for source in sources {
        if !unique.contains(&source) {
            unique.push(source);
        }
    }
    Ok(unique)
}
