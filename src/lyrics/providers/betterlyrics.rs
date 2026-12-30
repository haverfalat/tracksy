use super::get_json;
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut req = http
        .get("https://lyrics-api.boidu.dev/getLyrics")
        .query(&[("s", query.title.as_str()), ("a", query.artist.as_str())]);
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("d", secs)]);
    }
    if let Some(album) = query.album.as_deref().filter(|s| !s.is_empty()) {
        req = req.query(&[("al", album)]);
    }
    let data: Value = get_json(req).await?;
    format::from_ttml(LyricsProvider::BetterLyrics, data["ttml"].as_str()?)
}
