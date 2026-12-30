use super::{duration_opt_matches, get_json, get_text};
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut req = http
        .get("https://api.megalobiz.com/api/public/v1/search")
        .query(&[("title", query.title.as_str()), ("artist", query.artist.as_str())]);
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("duration", secs)]);
    }
    let root: Value = get_json(req).await?;
    let hit = root["results"].as_array()?.iter().find(|row| {
        row["lrc_url"].as_str().is_some()
            && duration_opt_matches(query.duration_secs(), row["duration"].as_f64())
    })?;
    let body = get_text(http.get(hit["lrc_url"].as_str()?)).await?;
    if let Ok(json) = serde_json::from_str::<Value>(&body)
        && let Some(lrc) = json["lrc"].as_str().or_else(|| json["lyrics"].as_str())
    {
        return format::from_lrc(LyricsProvider::Megalobiz, lrc);
    }
    format::from_lrc(LyricsProvider::Megalobiz, &body)
}
