use super::{Link, Resolved, ResourceKind};
use crate::metadata::json::string;
use crate::metadata::soundcloud::{Soundcloud, parse};
use crate::{Error, Kind};
use serde_json::Value;
use std::collections::HashMap;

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
    if data["kind"] == "user" {
        let id = data["id"].as_u64().ok_or(Error::InvalidResponse)?;
        let title = data["username"]
            .as_str()
            .ok_or(Error::InvalidResponse)?
            .to_owned();
        let mut tracks = soundcloud
            .user_tracks(http, id, limit.map(|n| n.saturating_add(1)))
            .await?;
        let limited = super::truncate_tracks(&mut tracks, limit);
        return Ok(Resolved {
            title,
            kind: ResourceKind::Artist,
            limited,
            tracks,
        });
    }
    from_data(http, soundcloud, &data, limit).await
}

/// Build a resolved queue from a SoundCloud track or playlist API object.
pub(super) async fn from_data(
    http: &reqwest::Client,
    soundcloud: &Soundcloud,
    data: &Value,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let title = string(data, "/title").ok_or(Error::InvalidResponse)?;
    match data["kind"].as_str() {
        Some("track") => Ok(Resolved {
            title,
            kind: ResourceKind::Track,
            tracks: vec![parse(data, Kind::Track, None, None)?],
            limited: false,
        }),
        Some("playlist" | "system-playlist") => {
            let playlist = data["is_album"] == false
                && !matches!(
                    data["set_type"].as_str(),
                    Some("album" | "ep" | "single" | "compilation")
                );
            let rows = data["tracks"].as_array().ok_or(Error::InvalidResponse)?;
            // Playlist resolution can return shallow entries for later tracks.
            let shallow: Vec<u64> = rows
                .iter()
                .filter(|row| row["title"].as_str().is_none())
                .filter_map(|row| row["id"].as_u64())
                .collect();
            let hydrated: HashMap<u64, Value> = if shallow.is_empty() {
                HashMap::new()
            } else {
                soundcloud
                    .tracks(http, &shallow)
                    .await?
                    .into_iter()
                    .filter_map(|track| Some((track["id"].as_u64()?, track)))
                    .collect()
            };
            let mut tracks = Vec::new();
            let mut limited = false;
            for row in rows {
                let row = if row["title"].as_str().is_none()
                    && let Some(id) = row["id"].as_u64()
                    && let Some(full) = hydrated.get(&id)
                {
                    full
                } else {
                    row
                };
                // Sets may reference unavailable or deleted tracks; skip those rows.
                if let Ok(track) = parse(
                    row,
                    Kind::Track,
                    (!playlist).then_some(title.as_str()),
                    None,
                ) {
                    if limit.is_some_and(|cap| tracks.len() >= cap) {
                        limited = true;
                        break;
                    }
                    tracks.push(track);
                }
            }
            Ok(Resolved {
                title,
                kind: if playlist {
                    ResourceKind::Playlist
                } else {
                    ResourceKind::Album
                },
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
