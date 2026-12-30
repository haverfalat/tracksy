use super::json::{get_json, string};
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::Instant;

const API: &str = "https://musicbrainz.org/ws/2";
const USER_AGENT: &str = concat!(
    "tracksy/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/haverfalat/tracksy)"
);
const MIN_INTERVAL: Duration = Duration::from_millis(1100);

#[derive(Clone, Default)]
pub(crate) struct MusicBrainz {
    last_request: Arc<Mutex<Option<Instant>>>,
}

impl MusicBrainz {
    pub(crate) async fn get_json(
        &self,
        http: &reqwest::Client,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<Value, Error> {
        {
            let mut last = self.last_request.lock().await;
            if let Some(prev) = *last {
                let elapsed = prev.elapsed();
                if elapsed < MIN_INTERVAL {
                    tokio::time::sleep(MIN_INTERVAL - elapsed).await;
                }
            }
            *last = Some(Instant::now());
        }
        get_json(
            http.get(format!("{API}/{path}"))
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .header(reqwest::header::ACCEPT, "application/json")
                .query(query)
                .query(&[("fmt", "json")]),
        )
        .await
    }

    pub(crate) async fn search(
        &self,
        http: &reqwest::Client,
        query: &str,
        kind: Kind,
        limit: u8,
    ) -> Result<Vec<Item>, Error> {
        let limit = limit.to_string();
        let (endpoint, list_key) = match kind {
            Kind::Track => ("recording", "recordings"),
            Kind::Album => ("release", "releases"),
        };
        let data = self
            .get_json(http, endpoint, &[("query", query), ("limit", &limit)])
            .await?;
        let rows = data[list_key].as_array().ok_or(Error::InvalidResponse)?;
        Ok(rows
            .iter()
            .filter_map(|row| match kind {
                Kind::Track => parse_recording(row, None).ok(),
                Kind::Album => parse_release(row).ok(),
            })
            .collect())
    }

    pub(crate) async fn lookup_isrc(
        &self,
        http: &reqwest::Client,
        isrc: &str,
    ) -> Result<Option<Item>, Error> {
        let data = self
            .get_json(
                http,
                &format!("isrc/{isrc}"),
                &[("inc", "artist-credits+releases+url-rels")],
            )
            .await?;
        let Some(first) = data["recordings"].as_array().and_then(|rows| rows.first()) else {
            return Ok(None);
        };
        Ok(parse_recording(first, None).ok())
    }
}

pub(crate) fn is_valid_mbid(id: &str) -> bool {
    let bytes = id.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => *b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

fn artists_from_credit(value: &Value) -> Vec<String> {
    value["artist-credit"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| string(entry, "/artist/name").or_else(|| string(entry, "/name")))
        .collect()
}

fn isrc_from(value: &Value) -> Option<String> {
    value["isrcs"].as_array()?.iter().find_map(|entry| {
        entry
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| string(entry, "/id"))
    })
}

fn related_sources(value: &Value) -> Vec<Source> {
    let mut sources = Vec::new();
    for rel in value["relations"].as_array().into_iter().flatten() {
        let Some(url) = string(rel, "/url/resource") else {
            continue;
        };
        if let Ok(link) = crate::resolve::Link::parse(&url)
            && link.platform != Provider::Musicbrainz
            && link.kind == crate::resolve::ResourceKind::Track
        {
            let source = Source {
                provider: link.platform,
                id: link.id,
                url: link.url,
            };
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    sources
}

pub(crate) fn parse_recording(
    row: &Value,
    fallback_release: Option<(&str, Option<&str>, Option<&str>)>,
) -> Result<Item, Error> {
    let id = string(row, "/id")
        .filter(|id| is_valid_mbid(id))
        .ok_or(Error::InvalidResponse)?;
    let title = string(row, "/title").ok_or(Error::InvalidResponse)?;
    let artists = artists_from_credit(row);
    let release = row["releases"].as_array().and_then(|rows| rows.first());
    let release_id = release
        .and_then(|r| string(r, "/id"))
        .or_else(|| fallback_release.map(|(rid, _, _)| rid.to_owned()));
    let album = release
        .and_then(|r| string(r, "/title"))
        .or_else(|| fallback_release.and_then(|(_, title, _)| title.map(str::to_owned)));
    let release_date = string(row, "/first-release-date")
        .or_else(|| release.and_then(|r| string(r, "/date")))
        .or_else(|| fallback_release.and_then(|(_, _, date)| date.map(str::to_owned)));
    let artwork_url = release_id
        .filter(|rid| is_valid_mbid(rid))
        .map(|rid| format!("https://coverartarchive.org/release/{rid}/front-500"));
    let mut sources = vec![Source {
        provider: Provider::Musicbrainz,
        url: format!("https://musicbrainz.org/recording/{id}"),
        id,
    }];
    sources.extend(related_sources(row));
    Ok(Item {
        release_date,
        kind: Kind::Track,
        title,
        artists,
        album,
        duration_ms: row["length"].as_u64(),
        isrc: isrc_from(row),
        artwork_url,
        sources,
    })
}

fn parse_release(row: &Value) -> Result<Item, Error> {
    let id = string(row, "/id")
        .filter(|id| is_valid_mbid(id))
        .ok_or(Error::InvalidResponse)?;
    let title = string(row, "/title").ok_or(Error::InvalidResponse)?;
    Ok(Item {
        release_date: string(row, "/date"),
        kind: Kind::Album,
        title: title.clone(),
        artists: artists_from_credit(row),
        album: Some(title),
        duration_ms: None,
        isrc: None,
        artwork_url: Some(format!(
            "https://coverartarchive.org/release/{id}/front-500"
        )),
        sources: vec![Source {
            provider: Provider::Musicbrainz,
            url: format!("https://musicbrainz.org/release/{id}"),
            id,
        }],
    })
}

#[cfg(test)]
#[path = "../../tests/unit/providers/musicbrainz.rs"]
mod tests;
