use crate::downloaders::DownloadOptions;
use crate::{Error, Item, Kind, Tracksy};
use tokio::time::Instant;

impl Tracksy {
    /// Add matching sources while retaining the original recording and album metadata.
    pub async fn enrich_track(&self, track: Item, country: &str) -> Result<Item, Error> {
        self.enrich_track_with_providers(track, country, crate::METADATA_PROVIDERS)
            .await
    }

    /// Add matching sources using only the specified metadata providers.
    pub async fn enrich_track_with_providers(
        &self,
        track: Item,
        country: &str,
        providers: &[crate::SourcePlatform],
    ) -> Result<Item, Error> {
        self.enrich(track, country, None, providers).await
    }

    pub(crate) async fn enrich_for_download(
        &self,
        track: Item,
        country: &str,
        options: &DownloadOptions,
        providers: &[crate::SourcePlatform],
    ) -> Result<Item, Error> {
        self.enrich(track, country, Some(options), providers).await
    }

    async fn enrich(
        &self,
        mut track: Item,
        country: &str,
        options: Option<&DownloadOptions>,
        providers: &[crate::SourcePlatform],
    ) -> Result<Item, Error> {
        let identities = track.sources.clone();
        let deadline = Instant::now() + self.search_timeout;
        let isrc = track
            .isrc
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric()))
            .map(str::to_owned);
        let want_mb = isrc.is_some()
            && providers.contains(&crate::SourcePlatform::Musicbrainz)
            && (track.release_date.is_none()
                || track.album.is_none()
                || track.artwork_url.is_none()
                || track.sources.len() <= 1);
        let want_deezer = isrc.is_some()
            && providers.contains(&crate::SourcePlatform::Deezer)
            && !track
                .sources
                .iter()
                .any(|s| s.provider == crate::SourcePlatform::Deezer);
        let mut queries: Vec<_> = track
            .artists
            .iter()
            .map(|artist| format!("{artist} {}", track.title))
            .collect();
        queries.push(track.title.clone());
        let mut lookup_errors = Vec::new();
        let mut attempted = std::collections::HashSet::new();
        let first_query = queries.first().cloned();
        if let Some(first) = first_query {
            attempted.insert(first.clone());
            let budget = deadline.saturating_duration_since(Instant::now());
            if !budget.is_zero() {
                let isrc_ref = isrc.as_deref();
                let (mb_item, dz_item, search_res) = tokio::join!(
                    async {
                        let code = isrc_ref.filter(|_| want_mb)?;
                        tokio::time::timeout(budget, self.musicbrainz.lookup_isrc(&self.http, code))
                            .await
                            .ok()?
                            .ok()?
                    },
                    async {
                        let code = isrc_ref.filter(|_| want_deezer)?;
                        tokio::time::timeout(
                            budget,
                            crate::metadata::deezer::lookup_isrc(&self.http, code),
                        )
                        .await
                        .ok()?
                        .ok()?
                    },
                    self.search_with_budget(&first, Kind::Track, 10, country, providers, budget),
                );
                if let Some(item) = dz_item {
                    crate::dedup::merge_metadata(&mut track, item);
                }
                if let Some(item) = mb_item {
                    crate::dedup::merge_metadata(&mut track, item);
                }
                let result = search_res?;
                for failure in result.failures {
                    if !lookup_errors
                        .iter()
                        .any(|f: &crate::ProviderFailure| f.provider == failure.provider)
                    {
                        lookup_errors.push(failure);
                    }
                }
                for item in result.items {
                    if !item
                        .sources
                        .iter()
                        .any(|source| identities.contains(source))
                        && !crate::dedup::same_recording_loose(&track, &item)
                    {
                        continue;
                    }
                    crate::dedup::merge_metadata(&mut track, item);
                }
            }
        }
        let usable = match options {
            Some(options) => self
                .download_candidates(&track, options)
                .is_ok_and(|routes| routes.len() >= if options.fallback { 2 } else { 1 }),
            None => track.sources.len() > identities.len(),
        };
        for query in queries {
            if usable {
                break;
            }
            if !attempted.insert(query.clone()) {
                continue;
            }
            // Time out individual providers so a stalled lookup cannot discard
            // matches already returned by the other catalogs.
            let budget = deadline.saturating_duration_since(Instant::now());
            if budget.is_zero() {
                break;
            }
            let result = self
                .search_with_budget(&query, Kind::Track, 10, country, providers, budget)
                .await?;
            for failure in result.failures {
                if !lookup_errors
                    .iter()
                    .any(|f: &crate::ProviderFailure| f.provider == failure.provider)
                {
                    lookup_errors.push(failure);
                }
            }
            for item in result.items {
                if !item
                    .sources
                    .iter()
                    .any(|source| identities.contains(source))
                    && !crate::dedup::same_recording_loose(&track, &item)
                {
                    continue;
                }
                crate::dedup::merge_metadata(&mut track, item);
            }
            let usable = match options {
                Some(options) => self
                    .download_candidates(&track, options)
                    .is_ok_and(|routes| routes.len() >= if options.fallback { 2 } else { 1 }),
                None => track.sources.len() > identities.len(),
            };
            if usable {
                break;
            }
        }
        if let Some(options) = options
            && !lookup_errors.is_empty()
            && self
                .download_candidates(&track, options)
                .is_ok_and(|routes| routes.is_empty())
        {
            let downloaders = self.downloaders().unwrap_or_default();
            let errors: Vec<_> = lookup_errors
                .iter()
                .filter(|failure| {
                    options.source.is_none_or(|p| p == failure.provider)
                        && downloaders.iter().any(|d| {
                            options.downloader.as_ref().is_none_or(|id| id == &d.id)
                                && d.sources.contains(&failure.provider)
                                && d.formats.contains(&options.format)
                                && d.qualities.contains(&options.quality)
                        })
                })
                .map(|f| format!("{:?} search failed: {}", f.provider, f.message))
                .collect();
            if !errors.is_empty() {
                return Err(Error::Resolve(format!(
                    "no matching download source | {}",
                    errors.join(" | ")
                )));
            }
        }
        Ok(track)
    }
}
