use super::{Registry, planning::check_track};
use crate::downloaders::{
    DownloadError, DownloadFailure, DownloadOptions, DownloadOutcome, output,
};
use crate::{Item, Source};

impl Registry {
    pub async fn download(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        check_track(item)?;
        self.download_sources(&item.sources, options).await
    }

    pub async fn download_source(
        &self,
        source: &Source,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        self.download_sources(std::slice::from_ref(source), options)
            .await
    }

    async fn download_sources(
        &self,
        sources: &[Source],
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        let plan = self.plan(sources, options)?;
        if plan.is_empty() {
            return Err(DownloadError::NoCompatibleSource);
        }
        let deadline = output::deadline(options);
        let mut failures = Vec::new();
        for (provider, source) in plan {
            match output::download(provider.as_ref(), &source, options, deadline).await {
                Ok(download) => {
                    return Ok(DownloadOutcome {
                        download: Some(download),
                        failures,
                    });
                }
                Err(error) => {
                    let timed_out = matches!(error, DownloadError::Timeout);
                    failures.push(DownloadFailure {
                        downloader: provider.info().id,
                        source,
                        message: error.to_string(),
                    });
                    if !options.fallback || timed_out {
                        break;
                    }
                }
            }
        }
        Ok(DownloadOutcome {
            download: None,
            failures,
        })
    }
}
