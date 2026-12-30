use super::{QueryMatcher, get_json};
use crate::lyrics::{Lyrics, LyricsLine, LyricsProvider, LyricsQuery, LyricsWord, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    if let Some(isrc) = query.isrc.as_deref().filter(|s| !s.trim().is_empty())
        && let Some(lyrics) = fetch_by_isrc(http, isrc).await
    {
        return Some(lyrics);
    }
    let mut req = http
        .get("https://lrc.red/match.json")
        .query(&[("title", query.title.as_str()), ("artist", query.artist.as_str())]);
    if let Some(secs) = query.duration_secs() {
        req = req.query(&[("duration", secs)]);
    }
    let matched: Value = get_json(req).await?;
    let matcher = QueryMatcher::new(query);
    let hit = matched["hits"].as_array()?.iter().find(|hit| {
        matcher.matches(
            hit["title"].as_str(),
            hit["artist"].as_str(),
            hit["duration"].as_f64(),
        )
    })?;
    fetch_by_isrc(http, hit["isrc"].as_str()?).await
}

async fn fetch_by_isrc(http: &reqwest::Client, isrc: &str) -> Option<Lyrics> {
    let data: Value = get_json(http.get(format!("https://lrc.red/s/{isrc}.song.json"))).await?;
    parse_song(&data)
}

fn parse_song(data: &Value) -> Option<Lyrics> {
    let raw_lines = data["lyrics"]["lines"].as_array()?;
    let mut lines = Vec::new();

    for row in raw_lines {
        let text = row["text"].as_str().unwrap_or_default().trim().to_owned();
        if text.is_empty() {
            continue;
        }
        let start_ms = row["begin"].as_f64().and_then(format::secs_to_ms);
        let end_ms = row["end"].as_f64().and_then(format::secs_to_ms);
        let mut words = Vec::new();
        if let Some(groups) = row["words"].as_array() {
            for group in groups {
                let Some(syllables) = group.as_array() else {
                    continue;
                };
                let word_text: String = syllables
                    .iter()
                    .filter_map(|s| s["text"].as_str())
                    .collect();
                let start = syllables
                    .first()
                    .and_then(|s| s["begin"].as_f64())
                    .and_then(format::secs_to_ms);
                let end = syllables
                    .last()
                    .and_then(|s| s["end"].as_f64())
                    .and_then(format::secs_to_ms);
                if let (Some(start_ms), Some(end_ms)) = (start, end)
                    && !word_text.trim().is_empty()
                {
                    words.push(LyricsWord {
                        start_ms,
                        end_ms,
                        text: word_text.trim().to_owned(),
                    });
                }
            }
        }
        lines.push(LyricsLine {
            start_ms,
            end_ms,
            text,
            words,
        });
    }
    format::from_lines(LyricsProvider::LrcRed, lines)
}
