use super::duration_matches;
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut params = vec![("track", query.title.clone()), ("artist", query.artist.clone())];
    if let Some(secs) = query.duration_secs() {
        params.push(("duration", secs.to_string()));
    }
    if let Some(album) = &query.album
        && !album.is_empty()
    {
        params.push(("album", album.clone()));
    }
    if let Some(isrc) = &query.isrc
        && !isrc.is_empty()
    {
        params.push(("isrc", isrc.clone()));
    }
    let root: Value = http
        .get("https://lyrics-api.binimum.org/")
        .query(&params)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let results = root["results"].as_array()?;
    let best = results
        .iter()
        .filter(|row| {
            row["lyricsUrl"].as_str().is_some()
                && row["duration"]
                    .as_f64()
                    .map(|d| duration_matches(query.duration_secs(), d))
                    .unwrap_or(true)
        })
        .max_by_key(|row| u8::from(row["timing_type"].as_str() == Some("word")))?;
    let url = best["lyricsUrl"].as_str()?;
    let ttml = http
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    format::from_ttml(LyricsProvider::BiniLyrics, &ttml)
}
