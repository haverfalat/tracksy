use super::duration_matches;
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut params = vec![("song", query.title.clone()), ("artist", query.artist.clone())];
    if let Some(secs) = query.duration_secs() {
        params.push(("duration", secs.to_string()));
    }
    if let Some(album) = &query.album
        && !album.is_empty()
    {
        params.push(("album", album.clone()));
    }
    let root: Value = http
        .get("https://unison.boidu.dev/lyrics")
        .query(&params)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let data = root["data"].as_object()?;
    if let Some(dur) = data.get("duration").and_then(Value::as_f64)
        && !duration_matches(query.duration_secs(), dur)
    {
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
