mod pages;
use super::{Link, Resolved, ResourceKind, truncate_tracks};
use crate::metadata::json::get_json;
use crate::{Error, Item, Kind};
use futures::{StreamExt, stream};
use serde_json::Value;
use std::collections::HashSet;

/// Albums fetched concurrently for an artist. Batching keeps `--max-tracks` cheap.
const ALBUM_BATCH: usize = 8;

async fn fetch_resource(http: &reqwest::Client, path: &str) -> Result<Value, Error> {
    let info: Value = get_json(http.get(format!("https://api.deezer.com/{path}"))).await?;
    if info.get("error").is_some() {
        return Err(Error::Resolve("Deezer could not resolve the link".into()));
    }
    Ok(info)
}

pub(super) async fn resolve(
    http: &reqwest::Client,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let resource = match link.kind {
        ResourceKind::Track => "track",
        ResourceKind::Album => "album",
        ResourceKind::Playlist => "playlist",
        ResourceKind::Artist => "artist",
    };
    let info = fetch_resource(http, &format!("{resource}/{}", link.id)).await?;
    let title = info[if link.kind == ResourceKind::Artist {
        "name"
    } else {
        "title"
    }]
    .as_str()
    .ok_or(Error::InvalidResponse)?
    .to_owned();
    let mut tracks = Vec::new();
    let mut limited = false;
    match link.kind {
        ResourceKind::Track => tracks.push(crate::metadata::deezer::parse(&info, Kind::Track)?),
        ResourceKind::Album => (tracks, limited) = album(http, &link.id, &info, limit).await?,
        ResourceKind::Playlist => {
            let (rows, more) = pages::get(
                http,
                &format!(
                    "https://api.deezer.com/playlist/{}/tracks?limit=100",
                    link.id
                ),
                limit,
            )
            .await?;
            limited = more;
            tracks = rows
                .iter()
                .map(|row| crate::metadata::deezer::parse(row, Kind::Track))
                .collect::<Result<_, _>>()?;
        }
        ResourceKind::Artist => {
            let (albums, _) = pages::get(
                http,
                &format!("https://api.deezer.com/artist/{}/albums?limit=100", link.id),
                None,
            )
            .await?;
            let mut ids = Vec::new();
            let mut seen = HashSet::new();
            for release in &albums {
                let id = release["id"]
                    .as_u64()
                    .ok_or(Error::InvalidResponse)?
                    .to_string();
                if seen.insert(id.clone()) {
                    ids.push(id);
                }
            }
            for (batch_idx, batch) in ids.chunks(ALBUM_BATCH).enumerate() {
                let requests: Vec<_> = batch
                    .iter()
                    .map(|id| async move {
                        let info = fetch_resource(http, &format!("album/{id}")).await?;
                        album(http, id, &info, limit).await
                    })
                    .collect();
                let fetched: Vec<_> = stream::iter(requests)
                    .buffered(ALBUM_BATCH)
                    .collect()
                    .await;
                for result in fetched {
                    let (album_tracks, more) = result?;
                    tracks.extend(album_tracks);
                    limited |= more;
                }
                if limit.is_some_and(|cap| tracks.len() >= cap) {
                    if (batch_idx + 1) * ALBUM_BATCH < ids.len() {
                        limited = true;
                    }
                    break;
                }
            }
        }
    }
    limited |= truncate_tracks(&mut tracks, limit);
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
) -> Result<(Vec<Item>, bool), Error> {
    let embedded = album["tracks"]["data"].as_array();
    let total = album["nb_tracks"].as_u64().map(|n| n as usize);
    let (rows, limited) = match (embedded, total) {
        (Some(data), Some(nb))
            if !data.is_empty() && (data.len() >= nb || limit.is_some_and(|l| data.len() >= l)) =>
        {
            let mut list = data.clone();
            let more = limit.is_some_and(|l| nb > l || list.len() > l);
            if let Some(limit) = limit {
                list.truncate(limit);
            }
            (list, more)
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
    let tracks = rows
        .into_iter()
        .map(|mut row| {
            row["album"] = serde_json::json!({"title":album["title"],"cover_xl":album["cover_xl"],"release_date":album["release_date"]});
            crate::metadata::deezer::parse(&row, Kind::Track)
        })
        .collect::<Result<_, _>>()?;
    Ok((tracks, limited))
}
