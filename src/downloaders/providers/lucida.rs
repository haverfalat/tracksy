use super::super::{
    AudioFormat, AudioQuality, DownloadError, DownloadOptions, DownloadProvider, DownloaderInfo,
    LucidaConfig, configured_sources, process,
};
use crate::{Source, SourcePlatform};
use futures::future::BoxFuture;
use std::path::Path;
use tokio::process::Command;

pub(crate) struct Lucida {
    info: DownloaderInfo,
    config: LucidaConfig,
}

impl Lucida {
    pub(crate) const SUPPORTED_SOURCES: &[SourcePlatform] = &[
        SourcePlatform::Qobuz,
        SourcePlatform::Tidal,
        SourcePlatform::AmazonMusic,
        SourcePlatform::Soundcloud,
    ];

    pub(crate) fn new(
        id: String,
        sources: Option<Vec<SourcePlatform>>,
        config: LucidaConfig,
    ) -> Result<Self, DownloadError> {
        if config.executable.as_os_str().is_empty()
            || config.track_workers == 0
            || config.country.trim().is_empty()
        {
            return Err(DownloadError::InvalidOptions(
                "Lucida requires an executable, country, and positive trackWorkers".into(),
            ));
        }
        let sources = configured_sources(sources, Self::SUPPORTED_SOURCES)?;
        Ok(Self {
            info: DownloaderInfo {
                id,
                engine: "lucida".into(),
                sources,
                formats: vec![AudioFormat::Original],
                qualities: vec![AudioQuality::Best],
            },
            config,
        })
    }
}

impl DownloadProvider for Lucida {
    fn info(&self) -> DownloaderInfo {
        self.info.clone()
    }

    fn download<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
        staging: &'a Path,
    ) -> BoxFuture<'a, Result<(), DownloadError>> {
        Box::pin(async move {
            let mut command = Command::new(&self.config.executable);
            command
                .arg("--output")
                .arg(staging)
                .arg("--country")
                .arg(&self.config.country)
                .arg("--track-workers")
                .arg(self.config.track_workers.to_string());
            if self.config.private {
                command.arg("--private");
            }
            if !self.config.metadata {
                command.arg("--no-metadata");
            }
            if !self.config.cover {
                command.arg("--skip-cover");
            }
            command.arg("--").arg(&source.url);
            process::run(&mut command, options.progress.as_ref()).await
        })
    }
}
