use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourcePlatform {
    Deezer,
    Itunes,
    Soundcloud,
    YoutubeMusic,
    Spotify,
    Musicbrainz,
    Qobuz,
    Tidal,
    AmazonMusic,
    Yandex,
    Grilledcheese,
}

/// Compatibility name used by the search API.
pub type Provider = SourcePlatform;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Track,
    Album,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub provider: Provider,
    pub id: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub release_date: Option<String>,
    pub kind: Kind,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub isrc: Option<String>,
    pub artwork_url: Option<String>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProviderFailure {
    pub provider: Provider,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub items: Vec<Item>,
    pub failures: Vec<ProviderFailure>,
}
