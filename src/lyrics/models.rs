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
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LyricsQuery {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    #[serde(alias = "duration_ms")]
    pub duration_ms: Option<u64>,
    pub isrc: Option<String>,
}

impl LyricsQuery {
    pub fn from_track(track: &Item) -> Self {
        Self {
            title: track.title.clone(),
            artist: track.artists.first().cloned().unwrap_or_default(),
            album: track.album.clone(),
            duration_ms: track.duration_ms,
            isrc: track.isrc.clone(),
        }
    }

    pub fn duration_secs(&self) -> Option<u64> {
        self.duration_ms.map(|ms| (ms + 500) / 1000)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LyricsConfig {
    pub providers: Option<Vec<LyricsProvider>>,
    pub embed: bool,
    pub save_lrc: bool,
}

impl Default for LyricsConfig {
    fn default() -> Self {
        Self {
            providers: None,
            embed: true,
            save_lrc: false,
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
