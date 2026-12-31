use crate::{Error, Item, Kind, Provider, SearchResult, metadata, search};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Tracksy {
    pub(crate) http: reqwest::Client,
    pub(crate) downloaders: crate::downloaders::Registry,
    pub(crate) search_timeout: Duration,
    pub(crate) config: crate::config::ClientConfig,
    pub(crate) soundcloud: metadata::soundcloud::Soundcloud,
    pub(crate) spotify: metadata::spotify::Spotify,
    pub(crate) musicbrainz: metadata::musicbrainz::MusicBrainz,
    youtube_searches: Arc<tokio::sync::Semaphore>,
    pub(crate) cover_cache: Arc<Mutex<HashMap<String, Option<Vec<u8>>>>>,
}

impl Tracksy {
    /// Create a client with all default providers, downloaders (`yt-dlp`, `lucida`),
    /// enrichment, fallback retries, and no-auth lyrics enabled.
    /// Equivalent to `Tracksy::from_config(ClientConfig::default())`.
    pub fn new() -> Result<Self, Error> {
        Self::from_config(crate::ClientConfig::default())
    }

    /// Low-level constructor with no default downloaders registered.
    /// Set the maximum wait for each provider, including anonymous setup.
    /// A timed-out provider is reported in SearchResult::failures.
    pub fn with_timeout(search_timeout: Duration) -> Result<Self, Error> {
        if search_timeout.is_zero() {
            return Err(Error::InvalidTimeout);
        }
        Ok(Self {
            downloaders: Default::default(),
            search_timeout,
            config: crate::config::ClientConfig {
                search_timeout_ms: search_timeout.as_millis().min(u32::MAX as u128) as u32,
                ..Default::default()
            },
            soundcloud: Default::default(),
            spotify: Default::default(),
            musicbrainz: Default::default(),
            youtube_searches: Arc::new(tokio::sync::Semaphore::new(2)),
            cover_cache: Default::default(),
            http: reqwest::Client::builder()
                .user_agent("tracksy/0.1")
                .tcp_nodelay(true)
                .pool_max_idle_per_host(16)
                .timeout(Duration::from_secs(8))
                .build()?,
        })
    }

    /// Search each selected provider concurrently. Limit applies to each provider.
    /// Country is an ISO 3166-1 alpha-2 storefront code for iTunes and YouTube Music.
    pub async fn search(
        &self,
        query: &str,
        kind: Kind,
        limit: u8,
        country: &str,
        providers: &[Provider],
    ) -> Result<SearchResult, Error> {
        self.search_with_budget(query, kind, limit, country, providers, self.search_timeout)
            .await
    }

    pub(crate) async fn search_with_budget(
        &self,
        query: &str,
        kind: Kind,
        limit: u8,
        country: &str,
        providers: &[Provider],
        budget: Duration,
    ) -> Result<SearchResult, Error> {
        if query.trim().is_empty()
            || query.chars().count() > 500
            || !(1..=50).contains(&limit)
            || country.len() != 2
            || !country.bytes().all(|b| b.is_ascii_alphabetic())
        {
            return Err(Error::InvalidSearch);
        }
        let mut selected = Vec::new();
        for provider in providers {
            if !selected.contains(provider) {
                selected.push(*provider);
            }
        }
        let searches = selected.into_iter().map(|provider| {
            (
                provider,
                self.search_provider(provider, query, kind, limit, country),
            )
        });
        Ok(search::collect(searches, budget).await)
    }

    async fn search_provider(
        &self,
        provider: Provider,
        query: &str,
        kind: Kind,
        limit: u8,
        country: &str,
    ) -> Result<Vec<Item>, Error> {
        match provider {
            Provider::Deezer => metadata::deezer::search(&self.http, query, kind, limit).await,
            Provider::Itunes => {
                metadata::itunes::search(&self.http, query, kind, limit, country).await
            }
            Provider::Soundcloud => self.soundcloud.search(&self.http, query, kind, limit).await,
            Provider::YoutubeMusic => {
                let _slot = self
                    .youtube_searches
                    .acquire()
                    .await
                    .expect("private semaphore stays open");
                metadata::youtube::search(&self.http, query, kind, limit, country).await
            }
            Provider::Spotify => self.spotify.search(&self.http, query, kind, limit).await,
            Provider::Musicbrainz => self.musicbrainz.search(&self.http, query, kind, limit).await,
            _ => Err(Error::UnsupportedProvider(provider)),
        }
    }
}
