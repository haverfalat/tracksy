pub mod format;
mod models;
mod providers;

pub use models::{
    ALL_PROVIDERS, Attribution, Contributor, DEFAULT_PROVIDERS, Lyrics, LyricsConfig, LyricsLine,
    LyricsProvider, LyricsQuery, LyricsWord, SpicyLyricsConfig, SyncLevel,
};

use crate::{Error, Item, Tracksy};

impl Tracksy {
    pub async fn lyrics(
        &self,
        query: &LyricsQuery,
        providers: Option<&[LyricsProvider]>,
    ) -> Option<Lyrics> {
        self.try_lyrics(query, providers).await.ok().flatten()
    }

    pub async fn try_lyrics(
        &self,
        query: &LyricsQuery,
        providers: Option<&[LyricsProvider]>,
    ) -> Result<Option<Lyrics>, Error> {
        if query.title.trim().is_empty()
            && query.spotify_id.is_none()
            && query.apple_music_id.is_none()
            && query.isrc.is_none()
        {
            return Ok(None);
        }
        let selected = match providers {
            Some(list) if !list.is_empty() => list.to_vec(),
            _ => self.config.lyrics.effective_providers(),
        };
        providers::fetch(&self.http, query, &selected, &self.config.lyrics).await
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
