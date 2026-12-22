pub mod format;
mod models;
mod providers;

pub use models::{
    DEFAULT_PROVIDERS, Lyrics, LyricsConfig, LyricsLine, LyricsProvider, LyricsQuery, LyricsWord,
    SyncLevel,
};

use crate::{Item, Tracksy};

impl Tracksy {
    pub async fn lyrics(
        &self,
        query: &LyricsQuery,
        providers: Option<&[LyricsProvider]>,
    ) -> Option<Lyrics> {
        if query.title.trim().is_empty() {
            return None;
        }
        let selected = match providers {
            Some(list) if !list.is_empty() => list.to_vec(),
            _ => self.config.lyrics.effective_providers(),
        };
        providers::fetch(&self.http, query, &selected).await
    }

    pub async fn lyrics_for_track(
        &self,
        track: &Item,
        providers: Option<&[LyricsProvider]>,
    ) -> Option<Lyrics> {
        let query = LyricsQuery::from_track(track);
        self.lyrics(&query, providers).await
    }
}
