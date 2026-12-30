use crate::Item;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricsProvider {
    BetterLyrics,
    LrcRed,
    Lrclib,
    BiniLyrics,
    Unison,
    Megalobiz,
    #[serde(alias = "spicylyrics")]
    SpicyLyrics,
}

pub const ALL_PROVIDERS: &[LyricsProvider] = &[
    LyricsProvider::BetterLyrics,
    LyricsProvider::LrcRed,
    LyricsProvider::Lrclib,
    LyricsProvider::BiniLyrics,
    LyricsProvider::Unison,
    LyricsProvider::Megalobiz,
    LyricsProvider::SpicyLyrics,
];

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SpicyLyricsConfig {
    pub secret_key: String,
}

impl std::fmt::Debug for SpicyLyricsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SpicyLyricsConfig([redacted])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contributor {
    pub username: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribution {
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploader: Option<Contributor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker: Option<Contributor>,
}

pub const DEFAULT_PROVIDERS: &[LyricsProvider] = &[
    LyricsProvider::BetterLyrics,
    LyricsProvider::LrcRed,
    LyricsProvider::Lrclib,
    LyricsProvider::BiniLyrics,
    LyricsProvider::Unison,
    LyricsProvider::Megalobiz,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncLevel {
    Word,
    Line,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsWord {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsLine {
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<LyricsWord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    pub provider: LyricsProvider,
    pub sync: SyncLevel,
    pub plain: String,
    pub lrc: Option<String>,
    pub lines: Vec<LyricsLine>,
    #[serde(default)]
    pub instrumental: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<Attribution>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LyricsQuery {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    #[serde(alias = "duration_ms")]
    pub duration_ms: Option<u64>,
    pub isrc: Option<String>,
    #[serde(alias = "spotify_id")]
    pub spotify_id: Option<String>,
    #[serde(alias = "apple_music_id")]
    pub apple_music_id: Option<String>,
}

impl LyricsQuery {
    pub fn from_track(track: &Item) -> Self {
        Self {
            title: track.title.clone(),
            artist: track.artists.first().cloned().unwrap_or_default(),
            album: track.album.clone(),
            duration_ms: track.duration_ms,
            isrc: track.isrc.clone(),
            spotify_id: track
                .sources
                .iter()
                .find(|s| s.provider == crate::Provider::Spotify)
                .map(|s| s.id.clone()),
            apple_music_id: track
                .sources
                .iter()
                .find(|s| s.provider == crate::Provider::Itunes)
                .map(|s| s.id.clone()),
        }
    }

    pub fn duration_secs(&self) -> Option<u64> {
        self.duration_ms.map(|ms| ms.saturating_add(500) / 1000)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LyricsConfig {
    pub providers: Option<Vec<LyricsProvider>>,
    pub embed: bool,
    pub save_lrc: bool,
    #[serde(skip_serializing, alias = "spicy_lyrics")]
    pub spicy_lyrics: Option<SpicyLyricsConfig>,
}

impl Default for LyricsConfig {
    fn default() -> Self {
        Self {
            providers: None,
            embed: true,
            save_lrc: false,
            spicy_lyrics: None,
        }
    }
}

impl LyricsConfig {
    pub fn effective_providers(&self) -> Vec<LyricsProvider> {
        self.providers
            .clone()
            .unwrap_or_else(|| DEFAULT_PROVIDERS.to_vec())
    }
}
