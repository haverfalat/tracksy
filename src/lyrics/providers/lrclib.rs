use super::{QueryMatcher, get_json};
use crate::lyrics::{Lyrics, LyricsProvider, LyricsQuery, SyncLevel, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    let mut req = http.get("https://lrclib.net/api/get").query(&[
        ("track_name", query.title.as_str()),
        ("artist_name", query.artist.as_str()),
    ]);
    if let Some(album) = query.album.as_deref().filter(|s| !s.is_empty()) {
        req = req.query(&[("album_name", album)]);
    }
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("duration", secs)]);
    }
    if let Some(data) = get_json::<Value>(req).await
        && let Some(lyrics) = parse_entry(&data)
    {
        return Some(lyrics);
    }

    let search = format!("{} {}", query.artist, query.title);
    let rows: Vec<Value> = get_json(
        http.get("https://lrclib.net/api/search")
            .query(&[("q", search.trim())]),
    )
    .await?;
    let matcher = QueryMatcher::new(query);
    rows.iter()
        .filter(|row| {
            matcher.matches(
                row["trackName"].as_str(),
                row["artistName"].as_str(),
                row["duration"].as_f64(),
            )
        })
        .find_map(parse_entry)
}

fn parse_entry(data: &Value) -> Option<Lyrics> {
    if data["instrumental"].as_bool() == Some(true) {
        return Some(Lyrics {
            attribution: None,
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
