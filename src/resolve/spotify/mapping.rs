use crate::{Error, Item, Kind, Source, SourcePlatform};

pub(super) fn track(track: &spotify_anon::Track) -> Result<Item, Error> {
    let id = track.id().ok_or(Error::InvalidResponse)?;
    Ok(Item {
        release_date: track.album.as_ref().and_then(|album| {
            let date = &album.date;
            (date.year > 0).then(|| {
                if date.month > 0 && date.day > 0 {
                    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
                } else {
                    date.year.to_string()
                }
            })
        }),
        kind: Kind::Track,
        title: track.name.clone(),
        artists: track.artists(),
        album: track.album_name(),
        duration_ms: Some(u64::from(track.duration_ms)),
        isrc: track.isrc(),
        artwork_url: track.cover_url("LARGE"),
        sources: vec![source(id)],
    })
}

fn source(id: String) -> Source {
    let id = format!("{id:0>22}");
    Source {
        provider: SourcePlatform::Spotify,
        url: format!("https://open.spotify.com/track/{id}"),
        id,
    }
}
