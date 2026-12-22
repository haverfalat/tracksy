use super::{Link, Resolved, ResourceKind, deezer, soundcloud, spotify};
use crate::{Error, Item, SourcePlatform, Tracksy, deduplicate};
use futures::{StreamExt, stream};

/// Merge the discographies an artist has on Deezer, Spotify, and SoundCloud.
/// Each provider is matched by exact artist name, and overlapping recordings merge
/// their sources so a release missing from one catalog can still be downloaded.
pub(super) async fn resolve(
    tracksy: &Tracksy,
    name: &str,
    limit: Option<usize>,
    providers: &[SourcePlatform],
) -> Result<Resolved, Error> {
    let want_deezer = providers.contains(&SourcePlatform::Deezer);
    let want_spotify = providers.contains(&SourcePlatform::Spotify);
    let want_soundcloud = providers.contains(&SourcePlatform::Soundcloud);
    let (deezer, spotify, soundcloud) = tokio::join!(
        async {
            if want_deezer {
                deezer_artist(tracksy, name, limit).await
            } else {
                Ok(None)
            }
        },
        async {
            if want_spotify {
                spotify_artist(tracksy, name, limit).await
            } else {
                Ok(None)
            }
        },
        async {
            if want_soundcloud {
                soundcloud_artist(tracksy, name, limit).await
            } else {
                Ok(None)
            }
        },
    );
    let mut title = None;
    let mut tracks = Vec::new();
    let mut errors = Vec::new();
    for outcome in [deezer, spotify, soundcloud] {
        match outcome {
            Ok(Some((artist, found))) => {
                if title.is_none() {
                    title = Some(artist);
                }
                tracks.extend(found);
            }
            Ok(None) => {}
            Err(error) => errors.push(error),
        }
    }
    let Some(title) = title else {
        return Err(errors.into_iter().next().unwrap_or_else(|| {
            Error::Resolve(
                "no exact artist match found; use an artist link to select a specific artist"
                    .into(),
            )
        }));
    };
    let mut tracks = deduplicate(tracks);
    let limited = limit.is_some_and(|limit| tracks.len() > limit);
    if let Some(limit) = limit {
        tracks.truncate(limit);
    }
    Ok(Resolved {
        title,
        kind: ResourceKind::Artist,
        tracks,
        limited,
    })
}

async fn deezer_artist(
    tracksy: &Tracksy,
    name: &str,
    limit: Option<usize>,
) -> Result<Option<(String, Vec<Item>)>, Error> {
    let Some(artist) = crate::metadata::deezer::find_artist(&tracksy.http, name).await? else {
        return Ok(None);
    };
    let link = Link {
        platform: SourcePlatform::Deezer,
        kind: ResourceKind::Artist,
        id: artist.id.clone(),
        url: format!("https://www.deezer.com/artist/{}", artist.id),
    };
    let resolved = deezer::resolve(&tracksy.http, &link, limit).await?;
    Ok(Some((artist.name, resolved.tracks)))
}

async fn spotify_artist(
    tracksy: &Tracksy,
    name: &str,
    limit: Option<usize>,
) -> Result<Option<(String, Vec<Item>)>, Error> {
    let Some((id, artist)) = tracksy.spotify.find_artist(name).await? else {
        return Ok(None);
    };
    let link = Link {
        platform: SourcePlatform::Spotify,
        kind: ResourceKind::Artist,
        id: id.clone(),
        url: format!("https://open.spotify.com/artist/{id}"),
    };
    let resolved = spotify::resolve(tracksy.spotify.client(), &link, limit).await?;
    Ok(Some((artist, resolved.tracks)))
}

async fn soundcloud_artist(
    tracksy: &Tracksy,
    name: &str,
    limit: Option<usize>,
) -> Result<Option<(String, Vec<Item>)>, Error> {
    let wanted = crate::metadata::normalize_name(name);
    let cap = limit.unwrap_or(200);
    let (user, searched) = tokio::join!(
        tracksy.soundcloud.find_user(&tracksy.http, name),
        tracksy.soundcloud.search_tracks(&tracksy.http, name, cap),
    );
    let user = user?;
    let searched = searched?;
    let mut tracks = Vec::new();
    if let Some(user) = &user {
        let (uploaded, playlists, albums) = tokio::join!(
            tracksy
                .soundcloud
                .user_tracks(&tracksy.http, user.id, limit),
            tracksy
                .soundcloud
                .user_collections(&tracksy.http, user.id, false, limit),
            tracksy
                .soundcloud
                .user_collections(&tracksy.http, user.id, true, limit),
        );
        tracks.extend(uploaded?);
        let collections: Vec<_> = playlists?.into_iter().chain(albums?).collect();
        let expanded: Vec<_> = stream::iter(collections.into_iter().enumerate().map(
            |(index, collection)| async move {
                let result =
                    soundcloud::from_data(&tracksy.http, &tracksy.soundcloud, &collection, limit)
                        .await;
                (index, result)
            },
        ))
        .buffer_unordered(4)
        .collect()
        .await;
        let mut expanded = expanded;
        expanded.sort_by_key(|(index, _)| *index);
        for (_, result) in expanded {
            tracks.extend(result?.tracks);
        }
    }
    // Uploads from alternate accounts still credit the artist; include those too.
    for track in searched {
        if track
            .artists
            .iter()
            .any(|artist| crate::metadata::normalize_name(artist) == wanted)
        {
            tracks.push(track);
        }
    }
    if user.is_none() && tracks.is_empty() {
        return Ok(None);
    }
    let title = user
        .map(|user| user.username)
        .unwrap_or_else(|| name.to_owned());
    Ok(Some((title, tracks)))
}
