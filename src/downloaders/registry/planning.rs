use super::{Registered, Registry};
use crate::downloaders::{DownloadCandidate, DownloadError, DownloadOptions, validation};
use crate::{Item, Kind, Source};

impl Registry {
    pub fn candidates(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<Vec<DownloadCandidate>, DownloadError> {
        check_track(item)?;
        Ok(self
            .plan(&item.sources, options)?
            .into_iter()
            .map(|(provider, source)| DownloadCandidate {
                downloader: provider.info().id,
                source,
            })
            .collect())
    }

    pub(super) fn plan(
        &self,
        sources: &[Source],
        options: &DownloadOptions,
    ) -> Result<Vec<(Registered, Source)>, DownloadError> {
        validation::options(options)?;
        let mut plan = Vec::new();
        for provider in self.snapshot()? {
            let info = provider.info();
            if options.downloader.as_ref().is_some_and(|id| id != &info.id)
                || !info.formats.contains(&options.format)
                || !info.qualities.contains(&options.quality)
            {
                continue;
            }
            for platform in info.sources {
                for source in sources.iter().filter(|source| source.provider == platform) {
                    if options.source.is_some_and(|selected| selected != platform) {
                        continue;
                    }
                    validation::source(source)?;
                    if !plan
                        .iter()
                        .any(|(registered, existing): &(Registered, Source)| {
                            registered.info().id == info.id && existing == source
                        })
                    {
                        plan.push((provider.clone(), source.clone()));
                    }
                }
            }
        }
        Ok(plan)
    }
}

pub(super) fn check_track(item: &Item) -> Result<(), DownloadError> {
    if item.kind != Kind::Track {
        return Err(DownloadError::InvalidOptions(
            "download accepts a single track".into(),
        ));
    }
    Ok(())
}
