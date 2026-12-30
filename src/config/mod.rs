mod downloaders;
mod options;

pub use downloaders::default_downloaders;
pub use options::{
    CollectionOverrides, EnrichOptions, LyricsInput, LyricsOptions, ResolveOptions, ResolvedSearch,
    RunOptions, SearchOptions,
};

use crate::downloaders::{DownloadOptions, DownloaderConfig};
use crate::lyrics::LyricsConfig;
use crate::pipeline::{CollectionOptions, Naming, QueryMode, ResolveRequest};
use crate::{Error, METADATA_PROVIDERS, SourcePlatform, Tracksy};
use serde::{Deserialize, Serialize};
use std::time::Duration;

fn default_jobs() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get().clamp(1, 8))
        .unwrap_or(4)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ClientConfig {
    pub providers: Option<Vec<SourcePlatform>>,
    pub sources: Option<Vec<SourcePlatform>>,
    pub downloaders: Option<Vec<DownloaderConfig>>,
    pub country: String,
    pub search_timeout_ms: u32,
    pub search_limit: u8,
    pub jobs: usize,
    pub enrich: bool,
    pub naming: Naming,
    pub download: DownloadOptions,
    pub lyrics: LyricsConfig,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            providers: None,
            sources: None,
            downloaders: None,
            country: "US".into(),
            search_timeout_ms: 8000,
            search_limit: 10,
            jobs: default_jobs(),
            enrich: true,
            naming: Naming::default(),
            download: DownloadOptions::default(),
            lyrics: LyricsConfig::default(),
        }
    }
}

impl ClientConfig {
    pub fn effective_providers(&self) -> Vec<SourcePlatform> {
        self.providers
            .clone()
            .unwrap_or_else(|| METADATA_PROVIDERS.to_vec())
    }

    pub fn resolved_downloaders(&self) -> Result<Vec<DownloaderConfig>, Error> {
        downloaders::resolve(self.downloaders.as_deref(), self.sources.as_deref())
    }

    pub fn validate(&self) -> Result<(), Error> {
        if self.country.len() != 2 || !self.country.bytes().all(|b| b.is_ascii_alphabetic()) {
            return Err(Error::Resolve("country must be two ASCII letters".into()));
        }
        if !(1..=16).contains(&self.jobs) || !(1..=50).contains(&self.search_limit) {
            return Err(Error::Resolve(
                "jobs must be 1-16 and searchLimit must be 1-50".into(),
            ));
        }
        crate::pipeline::validate(&self.naming.single)
            .map_err(|error| Error::Resolve(format!("invalid single template: {error}")))?;
        crate::pipeline::validate(&self.naming.collection)
            .map_err(|error| Error::Resolve(format!("invalid collection template: {error}")))?;
        Ok(())
    }

    pub fn resolve_request(&self, input: &str) -> ResolveRequest {
        ResolveRequest {
            input: input.to_owned(),
            mode: QueryMode::Track,
            artist: None,
            pick: 1,
            max_tracks: None,
            country: self.country.clone(),
            providers: self.effective_providers(),
            search_limit: self.search_limit,
        }
    }

    pub fn collection_options(&self) -> CollectionOptions {
        CollectionOptions {
            naming: self.naming.clone(),
            jobs: self.jobs,
            enrich: self.enrich,
            country: self.country.clone(),
            providers: self.providers.clone(),
            download: self.download.clone(),
            lyrics: self.lyrics.clone(),
            progress: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo {
    pub providers: Vec<SourcePlatform>,
    pub sources: Option<Vec<SourcePlatform>>,
    pub country: String,
    pub search_timeout_ms: u32,
    pub search_limit: u8,
    pub jobs: usize,
    pub enrich: bool,
    pub naming: Naming,
    pub download: DownloadOptions,
    pub lyrics: LyricsConfig,
}

impl From<&ClientConfig> for ClientInfo {
    fn from(config: &ClientConfig) -> Self {
        Self {
            providers: config.effective_providers(),
            sources: config.sources.clone(),
            country: config.country.clone(),
            search_timeout_ms: config.search_timeout_ms,
            search_limit: config.search_limit,
            jobs: config.jobs,
            enrich: config.enrich,
            naming: config.naming.clone(),
            download: config.download.clone(),
            lyrics: config.lyrics.clone(),
        }
    }
}

impl Tracksy {
    pub fn from_config(config: ClientConfig) -> Result<Self, Error> {
        config.validate()?;
        let mut client = Self::with_timeout(Duration::from_millis(u64::from(
            config.search_timeout_ms,
        )))?;
        for downloader in config.resolved_downloaders()? {
            client
                .register_downloader(downloader)
                .map_err(|error| Error::Resolve(error.to_string()))?;
        }
        client.downloaders.priority = config.sources.clone().unwrap_or_default();
        client.config = config;
        Ok(client)
    }

    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    pub fn info(&self) -> ClientInfo {
        ClientInfo::from(&self.config)
    }
}
