mod mapping;
use super::{Link, Resolved, ResourceKind};
use crate::Error;
use futures::{StreamExt, stream};

/// Albums fetched concurrently for an artist. Batching keeps `--max-tracks` cheap.
const ALBUM_BATCH: usize = 8;

pub(super) async fn resolve(
    client: &spotify_anon::AsyncSpotify,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let (title, mut tracks) = match link.kind {
        ResourceKind::Track => {
            let track = client.track(&link.id).await?;
            (track.name.clone(), vec![mapping::track(&track)?])
        }
        ResourceKind::Album => {
            let album = client.album(&link.id).await?;
            (
                album.name.clone(),
                album_tracks(client, &album, limit).await?,
            )
        }
        ResourceKind::Artist => {
            let artist = client.artist(&link.id).await?;
            let mut ids = Vec::new();
            for group in artist
                .album_group
                .iter()
                .chain(&artist.single_group)
                .chain(&artist.compilation_group)
                .chain(&artist.appears_on_group)
            {
                for reference in &group.album {
                    let id = spotify_anon::model::gid_to_id(&reference.gid)
                        .map(|id| format!("{id:0>22}"))
                        .ok_or(Error::InvalidResponse)?;
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            let name = artist.name.clone();
            let mut tracks = Vec::new();
            let mut start = 0;
            while start < ids.len() {
                let end = (start + ALBUM_BATCH).min(ids.len());
                let name = &name;
                let fetched: Vec<_> = stream::iter((start..end).map(|index| {
                    let id = &ids[index];
                    async move {
                        let result = async {
                            let album = client.album(id).await?;
                            let mapped = album_tracks(client, &album, limit).await?;
                            Ok::<_, Error>(
                                mapped
                                    .into_iter()
                                    .filter(|track| {
                                        track
                                            .artists
                                            .iter()
                                            .any(|artist| artist.eq_ignore_ascii_case(name))
                                    })
                                    .collect::<Vec<_>>(),
                            )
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
            (artist.name, tracks)
        }
    };
    let limited = limit.is_some_and(|limit| tracks.len() >= limit);
    if let Some(limit) = limit {
        tracks.truncate(limit);
    }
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
) -> Result<Vec<crate::Item>, Error> {
    let ids: Vec<_> = album
        .disc
        .iter()
        .flat_map(|disc| &disc.track)
        .filter_map(|track| track.id())
        .map(|id| format!("{id:0>22}"))
        .take(limit.unwrap_or(usize::MAX))
        .collect();
    client
        .tracks(ids)
        .await?
        .iter()
        .map(mapping::track)
        .collect()
}
