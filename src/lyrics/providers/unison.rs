use super::{duration_opt_matches, get_json};
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut req = http
        .get("https://unison.boidu.dev/lyrics")
        .query(&[("song", query.title.as_str()), ("artist", query.artist.as_str())]);
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("duration", secs)]);
    }
    if let Some(album) = query.album.as_deref().filter(|s| !s.is_empty()) {
        req = req.query(&[("album", album)]);
    }
    let root: Value = get_json(req).await?;
    let data = root["data"].as_object()?;
    if !duration_opt_matches(
        query.duration_secs(),
        data.get("duration").and_then(Value::as_f64),
    ) {
        return None;
    }
    let content = data.get("lyrics").and_then(Value::as_str)?;
    match data.get("format").and_then(Value::as_str) {
        Some("ttml") => format::from_ttml(LyricsProvider::Unison, content),
        Some("lrc") => format::from_lrc(LyricsProvider::Unison, content),
        _ => format::from_lrc(LyricsProvider::Unison, content)
            .or_else(|| format::from_plain(LyricsProvider::Unison, content)),
    }
}
