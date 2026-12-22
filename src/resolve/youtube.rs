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
        ResourceKind::Album => resolve_playlist(http, link, max_tracks).await,
        ResourceKind::Artist => Err(Error::Resolve(
            "YouTube artist links are not supported".into(),
        )),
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
    let url = format!("https://www.youtube.com/playlist?list={}", link.id);
    let (title, _, _) = crate::metadata::youtube::oembed(http, &url)
        .await
        .unwrap_or((link.id.clone(), None, None));
    let (mut tracks, limited) =
        crate::metadata::youtube::playlist(http, &link.id, max_tracks, COUNTRY).await?;
    if tracks.is_empty() {
        return Err(Error::Resolve("YouTube playlist has no tracks".into()));
    }
    for track in &mut tracks {
        track.album = Some(title.clone());
    }
    Ok(Resolved {
        title,
        kind: ResourceKind::Album,
        tracks,
        limited,
    })
}
