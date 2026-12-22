use super::Registry;
use crate::downloaders::{
    DownloadError, DownloadProvider, DownloaderConfig, DownloaderInfo, providers,
};
use std::sync::Arc;

impl Registry {
    pub fn register(&self, provider: impl DownloadProvider + 'static) -> Result<(), DownloadError> {
        let info = provider.info();
        if info.id.trim().is_empty()
            || info.sources.is_empty()
            || info.formats.is_empty()
            || info.qualities.is_empty()
        {
            return Err(DownloadError::InvalidOptions(
                "downloader ID and capabilities must be nonempty".into(),
            ));
        }
        let mut providers = self
            .providers
            .write()
            .map_err(|_| DownloadError::RegistryLock)?;
        if providers
            .iter()
            .any(|provider| provider.info().id == info.id)
        {
            return Err(DownloadError::DuplicateProvider(info.id));
        }
        providers.push(Arc::new(provider));
        Ok(())
    }

    pub fn configure(&self, config: DownloaderConfig) -> Result<(), DownloadError> {
        match config {
            DownloaderConfig::Lucida {
                id,
                sources,
                options,
            } => self.register(providers::lucida::Lucida::new(id, sources, options)?),
            DownloaderConfig::YtDlp {
                id,
                sources,
                options,
            } => self.register(providers::yt_dlp::YtDlp::new(id, sources, options)?),
        }
    }

    pub fn list(&self) -> Result<Vec<DownloaderInfo>, DownloadError> {
        Ok(self
            .snapshot()?
            .iter()
            .map(|provider| provider.info())
            .collect())
    }
}
