mod mapping;
mod playlist;
use super::{Link, Resolved, ResourceKind, truncate_tracks};
use crate::Error;
use crate::metadata::spotify::pad_id;
use futures::{StreamExt, stream};
use std::collections::HashSet;

/// Albums fetched concurrently for an artist. Batching keeps `--max-tracks` cheap.
const ALBUM_BATCH: usize = 8;

pub(super) async fn resolve(
    tracksy: &crate::Tracksy,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let client = tracksy.spotify.client();
    let (title, mut tracks, mut limited) = match link.kind {
        ResourceKind::Playlist => return playlist::resolve(&tracksy.http, &link.id, limit).await,
        ResourceKind::Track => {
            let track = client.track(&link.id).await?;
            (track.name.clone(), vec![mapping::track(&track)?], false)
        }
        ResourceKind::Album => {
            let album = client.album(&link.id).await?;
            let (tracks, more) = album_tracks(client, &album, limit).await?;
            (album.name.clone(), tracks, more)
        }
        ResourceKind::Artist => {
            let artist = client.artist(&link.id).await?;
            let mut ids = Vec::new();
            let mut seen = HashSet::new();
            for group in artist
                .album_group
                .iter()
                .chain(&artist.single_group)
                .chain(&artist.compilation_group)
                .chain(&artist.appears_on_group)
            {
                for reference in &group.album {
                    let id = spotify_anon::model::gid_to_id(&reference.gid)
                        .map(|id| pad_id(&id))
                        .ok_or(Error::InvalidResponse)?;
                    if seen.insert(id.clone()) {
                        ids.push(id);
                    }
                }
            }
            let wanted = crate::metadata::normalize_name(&artist.name);
            let mut tracks = Vec::new();
            let mut limited = false;
            for (batch_idx, batch) in ids.chunks(ALBUM_BATCH).enumerate() {
                let wanted = &wanted;
                let requests: Vec<_> = batch
                    .iter()
                    .map(|id| async move {
                        let album = client.album(id).await?;
                        let (mapped, more) = album_tracks(client, &album, limit).await?;
                        let matching: Vec<_> = mapped
                            .into_iter()
                            .filter(|track| {
                                track
                                    .artists
                                    .iter()
                                    .any(|artist| crate::metadata::normalize_name(artist) == *wanted)
                            })
                            .collect();
                        Ok::<_, Error>((matching, more))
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
            (artist.name, tracks, limited)
        }
    };
    limited |= truncate_tracks(&mut tracks, limit);
    Ok(Resolved {
        title,
        kind: link.kind,
        tracks,
        limited,
    })
}

async fn album_tracks(
    client: &spotify_anon::AsyncSpotify,
    album: &spotify_anon::Album,
    limit: Option<usize>,
) -> Result<(Vec<crate::Item>, bool), Error> {
    let mut ids: Vec<_> = album
        .disc
        .iter()
        .flat_map(|disc| &disc.track)
        .filter_map(|track| track.id())
        .map(|id| pad_id(&id))
        .collect();
    let limited = limit.is_some_and(|cap| ids.len() > cap);
    if let Some(cap) = limit {
        ids.truncate(cap);
    }
    let tracks = client
        .tracks(ids)
        .await?
        .iter()
        .map(mapping::track)
        .collect::<Result<_, _>>()?;
    Ok((tracks, limited))
}
