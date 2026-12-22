use super::{
    DownloadCandidate, DownloadError, DownloadOptions, DownloadOutcome, DownloadProvider,
    DownloaderConfig, DownloaderInfo,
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
}
