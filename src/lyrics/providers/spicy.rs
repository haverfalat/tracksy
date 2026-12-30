use crate::Error;
use crate::lyrics::{
    Attribution, Contributor, Lyrics, LyricsConfig, LyricsLine, LyricsProvider, LyricsQuery,
    LyricsWord, SyncLevel, format,
};
use crate::metadata::spotify::is_valid_id as spotify_id;
use serde::Deserialize;
use serde_json::Value;

const API: &str = "https://api.spicylyrics.org/v1";

fn identifier(q: &LyricsQuery) -> Option<&str> {
    q.spotify_id
        .as_deref()
        .filter(|id| spotify_id(id))
        .or_else(|| {
            q.isrc.as_deref().filter(|id| {
                id.len() == 12
                    && id.bytes().take(2).all(|c| c.is_ascii_alphabetic())
                    && id.bytes().all(|c| c.is_ascii_alphanumeric())
                    && id.bytes().skip(5).all(|c| c.is_ascii_digit())
            })
        })
        .or_else(|| {
            q.apple_music_id
                .as_deref()
                .filter(|id| (1..=20).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_digit()))
        })
}

async fn get(request: reqwest::RequestBuilder, key: &str) -> Result<Option<Value>, Error> {
    let response = request
        .bearer_auth(key)
        .send()
        .await
        .map_err(|e| Error::Http(e.without_url()))?;
    match response.status().as_u16() {
        404 => Ok(None),
        200 => response
            .json()
            .await
            .map(Some)
            .map_err(|_| Error::InvalidResponse),
        401 | 403 => Err(Error::Resolve(
            "Spicy Lyrics rejected the developer key or its permissions".into(),
        )),
        429 => Err(Error::Resolve("Spicy Lyrics rate limit reached".into())),
        status => Err(Error::Resolve(format!(
            "Spicy Lyrics returned HTTP {status}"
        ))),
    }
}

pub(super) async fn fetch(
    http: &reqwest::Client,
    q: &LyricsQuery,
    config: &LyricsConfig,
) -> Result<Option<Lyrics>, Error> {
    let key = config
        .spicy_lyrics
        .as_ref()
        .map(|c| c.secret_key.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::Resolve("Spicy Lyrics requires a developer key".into()))?;
    lookup(http, q, key, API).await
}

async fn lookup(
    http: &reqwest::Client,
    q: &LyricsQuery,
    key: &str,
    api: &str,
) -> Result<Option<Lyrics>, Error> {
    let id = if let Some(id) = identifier(q) {
        id.to_owned()
    } else {
        if q.title.trim().is_empty() || q.artist.trim().is_empty() {
            return Ok(None);
        }
        let mut req = http
            .get(format!("{api}/tracks/search"))
            .query(&[("title", q.title.trim()), ("artist", q.artist.trim())]);
        if let Some(ms) = q.duration_ms.filter(|ms| *ms > 0) {
            req = req.query(&[("duration", ms as f64 / 1000.)]);
        }
        if let Some(album) = q.album.as_deref().filter(|s| !s.is_empty()) {
            req = req.query(&[("album", album)]);
        }
        let Some(result) = get(req, key).await? else {
            return Ok(None);
        };
        let rows = result["Body"]["results"]
            .as_array()
            .ok_or(Error::InvalidResponse)?;
        let Some(first) = rows.first().filter(|row| row["tier"] == "exact") else {
            return Ok(None);
        };
        first["id"]
            .as_str()
            .filter(|id| spotify_id(id))
            .ok_or(Error::InvalidResponse)?
            .to_owned()
    };
    let Some(result) = get(http.get(format!("{api}/lyrics/{id}")), key).await? else {
        return Ok(None);
    };
    parse(&result["Body"])
        .map(Some)
        .ok_or(Error::InvalidResponse)
}

fn ms(value: &Value) -> Option<u64> {
    format::secs_to_ms(value.as_f64()?)
}

fn syllables(row: &Value) -> Option<LyricsLine> {
    let mut words: Vec<LyricsWord> = Vec::new();
    let mut join = false;
    for part in row["Lead"]["Syllables"].as_array()? {
        let text = part["Text"].as_str()?.trim();
        if text.is_empty() {
            continue;
        }
        let start_ms = ms(&part["StartTime"])?;
        let end_ms = ms(&part["EndTime"])?;
        if end_ms < start_ms {
            return None;
        }
        if join && let Some(last) = words.last_mut() {
            last.text.push_str(text);
            last.end_ms = end_ms;
        } else {
            words.push(LyricsWord {
                start_ms,
                end_ms,
                text: text.into(),
            });
        }
        join = part["IsPartOfWord"].as_bool().unwrap_or(false);
    }
    Some(LyricsLine {
        start_ms: Some(words.first()?.start_ms),
        end_ms: Some(words.last()?.end_ms),
        text: format::join_words(&words),
        words,
    })
}

fn contributor(value: &Value) -> Option<Contributor> {
    let person = Contributor::deserialize(value).ok()?;
    let url = reqwest::Url::parse(&person.url).ok()?;
    (url.scheme() == "https" && !person.username.trim().is_empty()).then_some(person)
}

fn parse(body: &Value) -> Option<Lyrics> {
    let source = body["source"].as_str()?;
    let (uploader, maker) = match source {
        "spicy_lyrics" => {
            let credits = &body["UploadAttribution"];
            (
                Some(contributor(&credits["Uploader"])?),
                if credits["Maker"].is_null() {
                    None
                } else {
                    Some(contributor(&credits["Maker"])?)
                },
            )
        }
        "apple_music" => (None, None),
        _ => return None,
    };
    parse_content(
        body,
        Attribution {
            source: source.into(),
            uploader,
            maker,
        },
    )
}

fn parse_content(body: &Value, attribution: Attribution) -> Option<Lyrics> {
    let sync = match body["Type"].as_str()? {
        "Static" => SyncLevel::Plain,
        "Line" => SyncLevel::Line,
        "Syllable" => SyncLevel::Word,
        _ => return None,
    };
    let rows = body["Content"]
        .as_array()
        .or_else(|| body["Lines"].as_array())?;
    let mut lines = Vec::new();
    for row in rows {
        if row["Type"] == "Interlude" {
            continue;
        }
        if sync == SyncLevel::Word {
            if let Some(line) = syllables(row) {
                lines.push(line);
            }
        } else if let Some(text) = row["Text"].as_str().filter(|s| !s.trim().is_empty()) {
            lines.push(LyricsLine {
                start_ms: ms(&row["StartTime"]),
                end_ms: ms(&row["EndTime"]),
                text: text.into(),
                words: vec![],
            });
        }
    }
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics {
        provider: LyricsProvider::SpicyLyrics,
        sync,
        plain: format::to_plain(&lines),
        lrc: format::to_lrc(&lines),
        lines,
        instrumental: false,
        attribution: Some(attribution),
    })
}

#[cfg(test)]
#[path = "../../../tests/unit/providers/spicy.rs"]
mod tests;
