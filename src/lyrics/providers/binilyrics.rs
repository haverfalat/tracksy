use super::{duration_opt_matches, get_json, get_text};
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut req = http
        .get("https://lyrics-api.binimum.org/")
        .query(&[("track", query.title.as_str()), ("artist", query.artist.as_str())]);
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("duration", secs)]);
    }
    if let Some(album) = query.album.as_deref().filter(|s| !s.is_empty()) {
        req = req.query(&[("album", album)]);
    }
    if let Some(isrc) = query.isrc.as_deref().filter(|s| !s.is_empty()) {
        req = req.query(&[("isrc", isrc)]);
    }
    let root: Value = get_json(req).await?;
    let best = root["results"]
        .as_array()?
        .iter()
        .filter(|row| {
            row["lyricsUrl"].as_str().is_some()
                && duration_opt_matches(query.duration_secs(), row["duration"].as_f64())
        })
        .max_by_key(|row| u8::from(row["timing_type"].as_str() == Some("word")))?;
    let ttml = get_text(http.get(best["lyricsUrl"].as_str()?)).await?;
    format::from_ttml(LyricsProvider::BiniLyrics, &ttml)
}
