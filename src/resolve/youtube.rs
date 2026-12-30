use super::{Link, Resolved, ResourceKind};
use crate::{Error, Item, Kind, Source, SourcePlatform};

const COUNTRY: &str = "US";

pub(super) async fn resolve(
    http: &reqwest::Client,
    link: &Link,
    max_tracks: Option<usize>,
) -> Result<Resolved, Error> {
    match link.kind {
        ResourceKind::Track => resolve_track(http, link).await,
        _ => resolve_playlist(http, link, max_tracks).await,
    }
}

async fn resolve_track(http: &reqwest::Client, link: &Link) -> Result<Resolved, Error> {
    let watch = format!("https://www.youtube.com/watch?v={}", link.id);
    let (title, artist, artwork) = crate::metadata::youtube::oembed(http, &watch)
        .await
        .unwrap_or((link.id.clone(), None, None));
    Ok(Resolved {
        title: title.clone(),
        kind: ResourceKind::Track,
        limited: false,
        tracks: vec![Item {
            release_date: None,
            kind: Kind::Track,
            title,
            artists: artist.into_iter().collect(),
            album: None,
            duration_ms: None,
            isrc: None,
            artwork_url: artwork,
            sources: vec![Source {
                provider: SourcePlatform::YoutubeMusic,
                id: link.id.clone(),
                url: format!("https://music.youtube.com/watch?v={}", link.id),
            }],
        }],
    })
}

async fn resolve_playlist(
    http: &reqwest::Client,
    link: &Link,
    max_tracks: Option<usize>,
) -> Result<Resolved, Error> {
    let artist = link.kind == ResourceKind::Artist;
    let id = if link.id.starts_with('@') {
        let html = http
            .get(format!("https://www.youtube.com/{}", link.id))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        html.split_once(r#""externalId":""#)
            .and_then(|(_, s)| s.split('"').next())
            .filter(|id| id.starts_with("UC"))
            .ok_or_else(|| Error::Resolve("YouTube handle has no public channel".into()))?
            .to_owned()
    } else {
        link.id.clone()
    };
    let (title, mut tracks, limited) =
        crate::metadata::youtube::playlist(http, &id, max_tracks, COUNTRY, artist).await?;
    if tracks.is_empty() {
        return Err(Error::Resolve(
            "YouTube Music collection has no public songs".into(),
        ));
    }
    let album_title = tracks
        .first()
        .filter(|_| link.kind == ResourceKind::Album)
        .and_then(|track| track.album.clone());
    let title = match title.or(album_title) {
        Some(name) => name,
        None => {
            let url = format!("https://www.youtube.com/playlist?list={id}");
            crate::metadata::youtube::oembed(http, &url)
                .await
                .map(|(title, _, _)| title)
                .unwrap_or_else(|_| link.id.clone())
        }
    };
    if link.kind == ResourceKind::Album && title != link.id {
        for track in &mut tracks {
            track.album = Some(title.clone());
        }
    }
    Ok(Resolved {
        title,
        kind: link.kind,
        tracks,
        limited,
    })
}
