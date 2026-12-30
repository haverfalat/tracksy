use super::ClientConfig;
use crate::downloaders::DownloadOptions;
use crate::lyrics::{LyricsConfig, LyricsProvider, LyricsQuery};
use crate::pipeline::{CollectionOptions, Naming, QueryMode, ResolveRequest, RunRequest};
use crate::{Item, Kind, SourcePlatform};
use serde::Deserialize;

pub struct ResolvedSearch {
    pub kind: Kind,
    pub limit: u8,
    pub country: String,
    pub providers: Vec<SourcePlatform>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct SearchOptions {
    pub kind: Option<Kind>,
    pub limit: Option<u8>,
    pub country: Option<String>,
    pub providers: Option<Vec<SourcePlatform>>,
}

impl SearchOptions {
    pub fn apply(self, base: &ClientConfig) -> ResolvedSearch {
        ResolvedSearch {
            kind: self.kind.unwrap_or(Kind::Track),
            limit: self.limit.unwrap_or(base.search_limit),
            country: self.country.unwrap_or_else(|| base.country.clone()),
            providers: self.providers.unwrap_or_else(|| base.effective_providers()),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct EnrichOptions {
    pub country: Option<String>,
    pub providers: Option<Vec<SourcePlatform>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LyricsOptions {
    pub providers: Option<Vec<LyricsProvider>>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum LyricsInput {
    Track(Box<Item>),
    Query(LyricsQuery),
}

impl LyricsInput {
    pub fn into_query(self) -> LyricsQuery {
        match self {
            Self::Track(track) => LyricsQuery::from_track(&track),
            Self::Query(query) => query,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ResolveOptions {
    pub mode: Option<QueryMode>,
    pub artist: Option<String>,
    pub pick: Option<u32>,
    #[serde(alias = "max_tracks")]
    pub max_tracks: Option<usize>,
    pub country: Option<String>,
    pub providers: Option<Vec<SourcePlatform>>,
    #[serde(alias = "search_limit")]
    pub search_limit: Option<u8>,
}

impl ResolveOptions {
    pub fn apply(self, input: &str, base: &ClientConfig) -> ResolveRequest {
        let mut request = base.resolve_request(input);
        if let Some(mode) = self.mode {
            request.mode = mode;
        }
        if let Some(artist) = self.artist {
            request.artist = Some(artist);
        }
        if let Some(pick) = self.pick {
            request.pick = pick;
        }
        if let Some(max_tracks) = self.max_tracks {
            request.max_tracks = Some(max_tracks);
        }
        if let Some(country) = self.country {
            request.country = country;
        }
        if let Some(providers) = self.providers {
            request.providers = providers;
        }
        if let Some(search_limit) = self.search_limit {
            request.search_limit = search_limit;
        }
        request
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct CollectionOverrides {
    pub naming: Option<Naming>,
    pub jobs: Option<usize>,
    pub enrich: Option<bool>,
    pub country: Option<String>,
    pub providers: Option<Vec<SourcePlatform>>,
    pub download: Option<DownloadOptions>,
    pub lyrics: Option<LyricsConfig>,
}

impl CollectionOverrides {
    pub fn apply(self, base: &ClientConfig) -> CollectionOptions {
        let mut options = base.collection_options();
        if let Some(naming) = self.naming {
            options.naming = naming;
        }
        if let Some(jobs) = self.jobs {
            options.jobs = jobs;
        }
        if let Some(enrich) = self.enrich {
            options.enrich = enrich;
        }
        if let Some(country) = self.country {
            options.country = country;
        }
        if let Some(providers) = self.providers {
            options.providers = Some(providers);
        }
        if let Some(download) = self.download {
            options.download = download;
        }
        if let Some(lyrics) = self.lyrics {
            options.lyrics = lyrics;
        }
        options
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct RunOptions {
    pub resolve: Option<ResolveOptions>,
    pub collection: Option<CollectionOverrides>,
}

impl RunOptions {
    pub fn apply(self, input: &str, base: &ClientConfig) -> RunRequest {
        RunRequest {
            resolve: self
                .resolve
                .map(|opts| opts.apply(input, base))
                .unwrap_or_else(|| base.resolve_request(input)),
            options: self
                .collection
                .map(|opts| opts.apply(base))
                .unwrap_or_else(|| base.collection_options()),
        }
    }
}
