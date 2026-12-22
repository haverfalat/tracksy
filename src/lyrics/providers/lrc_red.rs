use super::duration_matches;
use crate::lyrics::{Lyrics, LyricsLine, LyricsProvider, LyricsQuery, LyricsWord, SyncLevel, format};
use serde_json::Value;

pub(super) async fn fetch(http: &reqwest::Client, query: &LyricsQuery) -> Option<Lyrics> {
    if let Some(isrc) = query.isrc.as_deref().filter(|s| !s.trim().is_empty())
        && let Some(lyrics) = fetch_by_isrc(http, isrc).await
    {
        return Some(lyrics);
    }
    let mut params = vec![("title", query.title.clone()), ("artist", query.artist.clone())];
    if let Some(secs) = query.duration_secs() {
        params.push(("duration", secs.to_string()));
    }
    let matched: Value = http
        .get("https://lrc.red/match.json")
        .query(&params)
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
    let hit = matched["hits"].as_array()?.iter().find(|hit| {
        let title_ok = hit["title"]
            .as_str()
            .is_some_and(|t| crate::metadata::normalize_name(t) == wanted_title);
        let artist_ok = wanted_artist.is_empty()
            || hit["artist"]
                .as_str()
                .is_some_and(|a| crate::metadata::normalize_name(a).contains(&wanted_artist));
        let dur_ok = hit["duration"]
            .as_f64()
            .map(|d| duration_matches(query.duration_secs(), d))
            .unwrap_or(true);
        title_ok && artist_ok && dur_ok
    })?;
    let isrc = hit["isrc"].as_str()?;
    fetch_by_isrc(http, isrc).await
}

async fn fetch_by_isrc(http: &reqwest::Client, isrc: &str) -> Option<Lyrics> {
    let url = format!("https://lrc.red/s/{isrc}.song.json");
    let data: Value = http
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    parse_song(&data)
}

fn parse_song(data: &Value) -> Option<Lyrics> {
    let block = &data["lyrics"];
    let raw_lines = block["lines"].as_array()?;
    let mut lines = Vec::new();
    let mut has_words = false;

    for row in raw_lines {
        let text = row["text"].as_str().unwrap_or_default().trim().to_owned();
        if text.is_empty() {
            continue;
        }
        let start_ms = row["begin"].as_f64().map(secs_to_ms);
        let end_ms = row["end"].as_f64().map(secs_to_ms);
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
                let start = syllables.first().and_then(|s| s["begin"].as_f64()).map(secs_to_ms);
                let end = syllables.last().and_then(|s| s["end"].as_f64()).map(secs_to_ms);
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
        if !words.is_empty() {
            has_words = true;
        }
        lines.push(LyricsLine {
            start_ms,
            end_ms,
            text,
            words,
        });
    }
    if lines.is_empty() {
        return None;
    }
    let plain = format::to_plain(&lines);
    let lrc = format::to_lrc(&lines);
    let sync = if has_words {
        SyncLevel::Word
    } else if lrc.is_some() {
        SyncLevel::Line
    } else {
        SyncLevel::Plain
    };
    Some(Lyrics {
        provider: LyricsProvider::LrcRed,
        sync,
        plain,
        lrc,
        lines,
        instrumental: false,
    })
}

fn secs_to_ms(secs: f64) -> u64 {
    (secs.max(0.0) * 1000.0).round() as u64
}
