use crate::downloaders::DownloadOptions;
use crate::{Error, Item, Kind, Tracksy};
use tokio::time::{Instant, timeout_at};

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
        let mut queries: Vec<_> = track
            .artists
            .iter()
            .map(|artist| format!("{artist} {}", track.title))
            .collect();
        queries.push(track.title.clone());
        let deadline = Instant::now() + self.search_timeout;
        let mut attempted = std::collections::HashSet::new();
        for query in queries {
            if !attempted.insert(query.clone()) {
                continue;
            }
            let result = match timeout_at(
                deadline,
                self.search(&query, Kind::Track, 10, country, providers),
            )
            .await
            {
                Ok(result) => result?,
                Err(_) => break,
            };
            for item in result.items {
                if !item
                    .sources
                    .iter()
                    .any(|source| identities.contains(source))
                    && !crate::dedup::same_recording_loose(&track, &item)
                {
                    continue;
                }
                merge(&mut track, item);
            }
            let usable = match options {
                Some(options) => self
                    .download_candidates(&track, options)
                    .is_ok_and(|routes| !routes.is_empty()),
                None => track.sources.len() > identities.len(),
            };
            if usable {
                break;
            }
        }
        Ok(track)
    }
}

fn merge(track: &mut Item, item: Item) {
    for source in item.sources {
        if !track.sources.contains(&source) {
            track.sources.push(source);
        }
    }
    if track.album.is_none() {
        track.album = item.album;
    }
    if track.isrc.is_none() {
        track.isrc = item.isrc;
    }
    if track.release_date.is_none() {
        track.release_date = item.release_date;
    }
    if track.artwork_url.is_none() {
        track.artwork_url = item.artwork_url;
    }
}
