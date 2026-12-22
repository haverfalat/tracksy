use super::duration_matches;
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut params = vec![("title", query.title.clone()), ("artist", query.artist.clone())];
    if let Some(secs) = query.duration_secs() {
        params.push(("duration", secs.to_string()));
    }
    let root: Value = http
        .get("https://api.megalobiz.com/api/public/v1/search")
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
    let hit = results.iter().find(|row| {
        row["lrc_url"].as_str().is_some()
            && row["duration"]
                .as_f64()
                .map(|d| duration_matches(query.duration_secs(), d))
                .unwrap_or(true)
    })?;
    let url = hit["lrc_url"].as_str()?;
    let body = http
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    if let Ok(json) = serde_json::from_str::<Value>(&body)
        && let Some(lrc) = json["lrc"].as_str().or_else(|| json["lyrics"].as_str())
    {
        return format::from_lrc(LyricsProvider::Megalobiz, lrc);
    }
    format::from_lrc(LyricsProvider::Megalobiz, &body)
}
