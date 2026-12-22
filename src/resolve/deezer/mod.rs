mod pages;
use super::{Link, Resolved, ResourceKind};
use crate::{Error, Item, Kind};
use futures::{StreamExt, stream};
use serde_json::Value;

/// Albums fetched concurrently for an artist. Batching keeps `--max-tracks` cheap.
const ALBUM_BATCH: usize = 8;

pub(super) async fn resolve(
    http: &reqwest::Client,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let resource = match link.kind {
        ResourceKind::Track => "track",
        ResourceKind::Album => "album",
        ResourceKind::Artist => "artist",
    };
    let info: Value = http
        .get(format!("https://api.deezer.com/{resource}/{}", link.id))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if info.get("error").is_some() {
        return Err(Error::Resolve("Deezer could not resolve the link".into()));
    }
    let title = info[if link.kind == ResourceKind::Artist {
        "name"
    } else {
        "title"
    }]
    .as_str()
    .ok_or(Error::InvalidResponse)?
    .to_owned();
    let mut tracks = Vec::new();
    match link.kind {
        ResourceKind::Track => tracks.push(crate::metadata::deezer::parse(&info, Kind::Track)?),
        ResourceKind::Album => tracks = album(http, &link.id, &info, limit).await?,
        ResourceKind::Artist => {
            let albums = pages::get(
                http,
                &format!("https://api.deezer.com/artist/{}/albums?limit=100", link.id),
                None,
            )
            .await?;
            let mut ids = Vec::new();
            for release in &albums {
                let id = release["id"]
                    .as_u64()
                    .ok_or(Error::InvalidResponse)?
                    .to_string();
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
            let mut start = 0;
            while start < ids.len() {
                let end = (start + ALBUM_BATCH).min(ids.len());
                let fetched: Vec<_> = stream::iter((start..end).map(|index| {
                    let id = &ids[index];
                    async move {
                        let result = async {
                            let info: Value = http
                                .get(format!("https://api.deezer.com/album/{id}"))
                                .send()
                                .await?
                                .error_for_status()?
                                .json()
                                .await?;
                            album(http, id, &info, limit).await
                        }
                        .await;
                        (index, result)
                    }
                }))
                .buffer_unordered(ALBUM_BATCH)
                .collect()
                .await;
                let mut fetched = fetched;
                fetched.sort_by_key(|(index, _)| *index);
                for (_, result) in fetched {
                    tracks.extend(result?);
                }
                start = end;
                if limit.is_some_and(|limit| tracks.len() >= limit) {
                    break;
                }
            }
        }
    }
    let limited = limit.is_some_and(|limit| tracks.len() >= limit);
    Ok(Resolved {
        title,
        kind: link.kind,
        tracks,
        limited,
    })
}

async fn album(
    http: &reqwest::Client,
    id: &str,
    album: &Value,
    limit: Option<usize>,
) -> Result<Vec<Item>, Error> {
    let embedded = album["tracks"]["data"].as_array();
    let total = album["nb_tracks"].as_u64().map(|n| n as usize);
    let rows = match (embedded, total) {
        (Some(data), Some(nb)) if !data.is_empty() && (data.len() >= nb || limit.is_some_and(|l| data.len() >= l)) => {
            let mut list = data.clone();
            if let Some(limit) = limit {
                list.truncate(limit);
            }
            list
        }
        _ => {
            pages::get(
                http,
                &format!("https://api.deezer.com/album/{id}/tracks?limit=100"),
                limit,
            )
            .await?
        }
    };
    rows.into_iter()
        .map(|mut row| {
            row["album"] = serde_json::json!({"title":album["title"],"cover_xl":album["cover_xl"],"release_date":album["release_date"]});
            crate::metadata::deezer::parse(&row, Kind::Track)
        })
        .collect()
}
