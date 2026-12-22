use super::{Link, Resolved, ResourceKind};
use crate::metadata::soundcloud::{Soundcloud, parse};
use crate::{Error, Kind};
use serde_json::Value;

pub(super) async fn resolve(
    http: &reqwest::Client,
    soundcloud: &Soundcloud,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let mut url = reqwest::Url::parse(&link.url).map_err(|_| Error::InvalidResponse)?;
    // Tracking parameters such as ?in= and ?si= are not part of the resource identity.
    url.set_query(None);
    let data = soundcloud.resolve_url(http, url.as_str()).await?;
    from_data(http, soundcloud, &data, limit).await
}

/// Build a resolved queue from a SoundCloud track or playlist API object.
pub(super) async fn from_data(
    http: &reqwest::Client,
    soundcloud: &Soundcloud,
    data: &Value,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let title = data["title"]
        .as_str()
        .filter(|title| !title.is_empty())
        .ok_or(Error::InvalidResponse)?
        .to_owned();
    match data["kind"].as_str() {
        Some("track") => Ok(Resolved {
            title,
            kind: ResourceKind::Track,
            tracks: vec![parse(data, Kind::Track, None, None)?],
            limited: false,
        }),
        Some("playlist" | "system-playlist") => {
            let mut rows = data["tracks"]
                .as_array()
                .ok_or(Error::InvalidResponse)?
                .clone();
            // Playlist resolution can return shallow entries for later tracks.
            let shallow: Vec<u64> = rows
                .iter()
                .filter(|row| row["title"].as_str().is_none())
                .filter_map(|row| row["id"].as_u64())
                .collect();
            if !shallow.is_empty() {
                let fetched = soundcloud.tracks(http, &shallow).await?;
                for row in &mut rows {
                    if row["title"].as_str().is_none()
                        && let Some(id) = row["id"].as_u64()
                        && let Some(full) = fetched
                            .iter()
                            .find(|track| track["id"].as_u64() == Some(id))
                    {
                        *row = full.clone();
                    }
                }
            }
            let mut tracks = Vec::new();
            for row in &rows {
                // Sets may reference unavailable or deleted tracks; skip those rows.
                if let Ok(track) = parse(row, Kind::Track, Some(&title), None) {
                    tracks.push(track);
                }
                if limit.is_some_and(|limit| tracks.len() >= limit) {
                    break;
                }
            }
            let limited = limit.is_some_and(|limit| tracks.len() >= limit);
            Ok(Resolved {
                title,
                kind: ResourceKind::Album,
                tracks,
                limited,
            })
        }
        _ => Err(Error::Resolve(
            "SoundCloud link is neither a track nor a set".into(),
        )),
    }
}

#[cfg(test)]
#[path = "../../tests/unit/resolve_soundcloud.rs"]
mod tests;
