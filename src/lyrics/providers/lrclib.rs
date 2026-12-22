use super::duration_matches;
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, SyncLevel, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut params = vec![
        ("track_name", query.title.clone()),
        ("artist_name", query.artist.clone()),
    ];
    if let Some(album) = &query.album
        && !album.is_empty()
    {
        params.push(("album_name", album.clone()));
    }
    if let Some(secs) = query.duration_secs() {
        params.push(("duration", secs.to_string()));
    }
    if let Ok(resp) = http.get("https://lrclib.net/api/get").query(&params).send().await
        && resp.status().is_success()
        && let Ok(data) = resp.json::<Value>().await
        && let Some(lyrics) = parse_entry(&data)
    {
        return Some(lyrics);
    }

    let search = format!("{} {}", query.artist, query.title);
    let rows: Vec<Value> = http
        .get("https://lrclib.net/api/search")
        .query(&[("q", search.trim())])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let wanted_title = crate::metadata::normalize_name(&query.title);
    let wanted_artist = crate::metadata::normalize_name(&query.artist);
    for row in &rows {
        let title_ok = row["trackName"]
            .as_str()
            .is_some_and(|t| crate::metadata::normalize_name(t) == wanted_title);
        let artist_ok = wanted_artist.is_empty()
            || row["artistName"]
                .as_str()
                .is_some_and(|a| crate::metadata::normalize_name(a).contains(&wanted_artist));
        let dur_ok = row["duration"]
            .as_f64()
            .map(|d| duration_matches(query.duration_secs(), d))
            .unwrap_or(true);
        if title_ok && artist_ok && dur_ok
            && let Some(lyrics) = parse_entry(row)
        {
            return Some(lyrics);
        }
    }
    None
}

fn parse_entry(data: &Value) -> Option<Lyrics> {
    if data["instrumental"].as_bool() == Some(true) {
        return Some(Lyrics {
            provider: LyricsProvider::Lrclib,
            sync: SyncLevel::Plain,
            plain: String::new(),
            lrc: None,
            lines: Vec::new(),
            instrumental: true,
        });
    }
    if let Some(synced) = data["syncedLyrics"].as_str().filter(|s| !s.trim().is_empty())
        && let Some(lyrics) = format::from_lrc(LyricsProvider::Lrclib, synced)
    {
        return Some(lyrics);
    }
    let plain = data["plainLyrics"].as_str().filter(|s| !s.trim().is_empty())?;
    format::from_plain(LyricsProvider::Lrclib, plain)
}
