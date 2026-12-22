mod artist;
mod deezer;
mod enrichment;
mod links;
mod soundcloud;
mod spotify;
mod youtube;

use crate::{Error, Item, Kind, Source, SourcePlatform, Tracksy, deduplicate};
pub use links::{Link, ResourceKind};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Resolved {
    pub title: String,
    pub kind: ResourceKind,
    pub tracks: Vec<Item>,
    pub limited: bool,
}

impl Tracksy {
    /// Resolve an artist by name across Deezer, Spotify, and SoundCloud and merge the
    /// recordings they expose. Missing releases on one catalog are filled in from others.
    pub async fn resolve_artist(
        &self,
        name: &str,
        max_tracks: Option<usize>,
    ) -> Result<Resolved, Error> {
        self.resolve_artist_with_providers(
            name,
            max_tracks,
            &[
                SourcePlatform::Deezer,
                SourcePlatform::Spotify,
                SourcePlatform::Soundcloud,
            ],
        )
        .await
    }

    /// Resolve an artist by name using only the specified catalog providers.
    pub async fn resolve_artist_with_providers(
        &self,
        name: &str,
        max_tracks: Option<usize>,
        providers: &[SourcePlatform],
    ) -> Result<Resolved, Error> {
        if max_tracks == Some(0) {
            return Err(Error::Resolve("max_tracks must be positive".into()));
        }
        if name.trim().is_empty() {
            return Err(Error::Resolve("artist name must not be empty".into()));
        }
        if providers.is_empty() {
            return Err(Error::Resolve(
                "at least one metadata provider is required".into(),
            ));
        }
        artist::resolve(self, name.trim(), max_tracks, providers).await
    }

    pub async fn resolve_link(
        &self,
        input: &str,
        max_tracks: Option<usize>,
    ) -> Result<Resolved, Error> {
        if max_tracks == Some(0) {
            return Err(Error::Resolve("max_tracks must be positive".into()));
        }
        let mut input = input.to_owned();
        if let Ok(url) = reqwest::Url::parse(&input)
            && [
                "spotify.link",
                "deezer.page.link",
                "dzr.page.link",
                "on.soundcloud.com",
            ]
            .contains(&url.host_str().unwrap_or_default())
        {
            input = self
                .http
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .url()
                .to_string();
        }
        let link = Link::parse(&input)?;
        let mut resolved = match link.platform {
            SourcePlatform::Spotify => {
                spotify::resolve(self.spotify.client(), &link, max_tracks).await?
            }
            SourcePlatform::Deezer => deezer::resolve(&self.http, &link, max_tracks).await?,
            SourcePlatform::Soundcloud => {
                soundcloud::resolve(&self.http, &self.soundcloud, &link, max_tracks).await?
            }
            SourcePlatform::YoutubeMusic => youtube::resolve(&self.http, &link, max_tracks).await?,
            _ => Resolved {
                title: link.id.clone(),
                kind: ResourceKind::Track,
                limited: false,
                tracks: vec![Item {
                    release_date: None,
                    kind: Kind::Track,
                    title: link.id.clone(),
                    artists: Vec::new(),
                    album: None,
                    duration_ms: None,
                    isrc: None,
                    artwork_url: None,
                    sources: vec![Source {
                        provider: link.platform,
                        id: link.id,
                        url: link.url,
                    }],
                }],
            },
        };
        resolved.tracks = deduplicate(resolved.tracks);
        Ok(resolved)
    }
}
