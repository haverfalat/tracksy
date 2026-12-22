mod client;
mod config;
mod error;
mod models;
mod options;
mod output;
mod process;
mod progress;
mod providers;
mod registry;
mod validation;

pub use config::{DownloaderConfig, LucidaConfig, YtDlpConfig};
pub use error::DownloadError;
pub use models::{
    DownloadCandidate, DownloadFailure, DownloadOutcome, DownloadResult, DownloadedFile,
    DownloaderInfo,
};
pub use options::{AudioFormat, AudioQuality, DownloadOptions};
pub use progress::DownloadProgress;
pub use registry::Registry;

use crate::{Source, SourcePlatform};
use futures::future::BoxFuture;
use std::path::Path;

/// Implement this trait to register another Rust downloader.
/// Write one completed audio file within the supplied staging directory.
pub trait DownloadProvider: Send + Sync {
    fn info(&self) -> DownloaderInfo;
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
