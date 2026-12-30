use crate::{Error, Item, Kind, Provider, Source};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

pub(crate) fn is_valid_id(id: &str) -> bool {
    id.len() == 22 && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub(crate) fn pad_id(id: &str) -> String {
    format!("{id:0>22}")
}

pub(crate) fn track_source(id: impl Into<String>) -> Source {
    let id = id.into();
    Source {
        provider: Provider::Spotify,
        url: format!("https://open.spotify.com/track/{id}"),
        id,
    }
}

#[derive(Clone, Default)]
pub(crate) struct Spotify {
    client: Arc<OnceLock<spotify_anon::AsyncSpotify>>,
}

impl Spotify {
    pub(crate) fn client(&self) -> &spotify_anon::AsyncSpotify {
        self.client.get_or_init(|| {
            spotify_anon::AsyncSpotify::with_pool(4, || {
                spotify_anon::Spotify::builder()
                    .timeout(Duration::from_secs(8))
                    .build()
            })
        })
    }

    pub(crate) async fn search(
        &self,
        query: &str,
        kind: Kind,
        limit: u8,
    ) -> Result<Vec<Item>, Error> {
        if kind == Kind::Album {
            return Err(Error::UnsupportedSearch);
        }
        let client = self.client();
        Ok(client
            .search_tracks(query, usize::from(limit))
            .await?
            .into_iter()
            .map(from_hit)
            .collect())
    }

    /// Find the artist whose display name exactly matches `name`. Spotify's anonymous
    /// client has no artist search, so the name is matched through track credits.
    pub(crate) async fn find_artist(&self, name: &str) -> Result<Option<(String, String)>, Error> {
        let client = self.client();
        let wanted = super::normalize_name(name);
        for hit in client.search_tracks(name, 20).await? {
            if !hit
                .artists
                .iter()
                .any(|artist| super::normalize_name(artist) == wanted)
            {
                continue;
            }
            let track = client.track(&hit.id).await?;
            if let Some(artist) = track
                .artist
                .iter()
                .find(|artist| super::normalize_name(&artist.name) == wanted)
                && let Some(id) = spotify_anon::model::gid_to_id(&artist.gid)
            {
                return Ok(Some((pad_id(&id), artist.name.clone())));
            }
        }
        Ok(None)
    }
}

fn from_hit(hit: spotify_anon::TrackHit) -> Item {
    Item {
        release_date: None,
        kind: Kind::Track,
        title: hit.name,
        artists: hit.artists,
        album: hit.album,
        duration_ms: hit.duration_ms.map(u64::from),
        isrc: None,
        artwork_url: hit.cover_url,
        sources: vec![track_source(hit.id)],
    }
}

#[cfg(test)]
#[path = "../../tests/unit/providers/spotify.rs"]
mod tests;
