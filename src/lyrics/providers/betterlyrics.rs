use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut params = vec![("s", query.title.clone()), ("a", query.artist.clone())];
    if let Some(secs) = query.duration_secs() {
        params.push(("d", secs.to_string()));
    }
    if let Some(album) = &query.album
        && !album.is_empty()
    {
        params.push(("al", album.clone()));
    }
    let data: Value = http
        .get("https://lyrics-api.boidu.dev/getLyrics")
        .query(&params)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let ttml = data["ttml"].as_str()?;
    format::from_ttml(LyricsProvider::BetterLyrics, ttml)
}
