use super::{Registered, Registry};
use crate::downloaders::{DownloadCandidate, DownloadError, DownloadOptions, validation};
use crate::{Item, Kind, Source};
use std::collections::HashSet;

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
        let mut seen = HashSet::new();
        for provider in self.snapshot()? {
            let info = provider.info();
            if options.downloader.as_ref().is_some_and(|id| id != &info.id)
                || !info.formats.contains(&options.format)
                || !info.qualities.contains(&options.quality)
            {
                continue;
            }
            for platform in info.sources {
                if options.source.is_some_and(|selected| selected != platform) {
                    continue;
                }
                for source in sources.iter().filter(|source| source.provider == platform) {
                    validation::source(source)?;
                    if seen.insert((info.id.clone(), source.provider, source.id.clone())) {
                        plan.push((provider.clone(), source.clone()));
                    }
                }
            }
        }
        if !self.priority.is_empty() {
            plan.sort_by_key(|(_, source)| self.priority_rank(source.provider));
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
