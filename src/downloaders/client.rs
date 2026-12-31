use super::{
    DownloadCandidate, DownloadError, DownloadOptions, DownloadOutcome, DownloadProvider,
    DownloaderConfig, DownloaderInfo, StreamOutcome,
};
use crate::{Item, Source, Tracksy};

impl Tracksy {
    pub fn register_downloader(&self, config: DownloaderConfig) -> Result<(), DownloadError> {
        self.downloaders.configure(config)
    }

    pub fn register_download_provider(
        &self,
        provider: impl DownloadProvider + 'static,
    ) -> Result<(), DownloadError> {
        self.downloaders.register(provider)
    }

    pub fn downloaders(&self) -> Result<Vec<DownloaderInfo>, DownloadError> {
        self.downloaders.list()
    }

    pub fn download_candidates(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<Vec<DownloadCandidate>, DownloadError> {
        self.downloaders.candidates(item, options)
    }

    pub async fn download(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        self.downloaders.download(item, options).await
    }

    pub async fn download_source(
        &self,
        source: &Source,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        self.downloaders.download_source(source, options).await
    }

    /// Resolve a direct playable audio stream URL for a track without downloading it.
    pub async fn stream(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<StreamOutcome, DownloadError> {
        if options.downloader.is_none() {
            for source in &item.sources {
                if source.provider == crate::SourcePlatform::Soundcloud
                    && options
                        .source
                        .is_none_or(|p| p == crate::SourcePlatform::Soundcloud)
                    && let Some(stream) =
                        self.soundcloud.stream_url(&self.http, source, options).await
                {
                    return Ok(StreamOutcome {
                        stream: Some(stream),
                        failures: Vec::new(),
                    });
                }
            }
        }
        self.downloaders.stream(item, options).await
    }

    /// Resolve a direct playable audio stream URL for a single source without downloading it.
    pub async fn stream_source(
        &self,
        source: &Source,
        options: &DownloadOptions,
    ) -> Result<StreamOutcome, DownloadError> {
        if options.downloader.is_none()
            && source.provider == crate::SourcePlatform::Soundcloud
            && options
                .source
                .is_none_or(|p| p == crate::SourcePlatform::Soundcloud)
            && let Some(stream) =
                self.soundcloud.stream_url(&self.http, source, options).await
        {
            return Ok(StreamOutcome {
                stream: Some(stream),
                failures: Vec::new(),
            });
        }
        self.downloaders.stream_source(source, options).await
    }
}
