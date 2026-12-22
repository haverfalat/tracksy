use super::selection;
use crate::{
    Error, Kind, METADATA_PROVIDERS, SourcePlatform, Tracksy,
    resolve::{Resolved, ResourceKind},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryMode {
    #[default]
    Track,
    Album,
    Ep,
    Artist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ResolveRequest {
    pub input: String,
    pub mode: QueryMode,
    pub artist: Option<String>,
    pub pick: u32,
    pub max_tracks: Option<usize>,
    pub country: String,
    pub providers: Vec<SourcePlatform>,
    pub search_limit: u8,
}

impl Default for ResolveRequest {
    fn default() -> Self {
        Self {
            input: String::new(),
            mode: QueryMode::Track,
            artist: None,
            pick: 1,
            max_tracks: None,
            country: "US".into(),
            providers: METADATA_PROVIDERS.to_vec(),
            search_limit: 10,
        }
    }
}

pub async fn resolve_query(client: &Tracksy, request: &ResolveRequest) -> Result<Resolved, Error> {
    let input = request.input.trim();
    if input.is_empty() {
        return Err(Error::Resolve("input must not be empty".into()));
    }
    if request.pick == 0 {
        return Err(Error::Resolve("pick must be positive".into()));
    }
    if request.max_tracks == Some(0) {
        return Err(Error::Resolve("max_tracks must be positive".into()));
    }
    if input.starts_with("https://")
        || input.starts_with("http://")
        || input.starts_with("spotify:")
    {
        return client.resolve_link(input, request.max_tracks).await;
    }
    let query = match &request.artist {
        Some(artist) if !artist.trim().is_empty() => format!("{} {input}", artist.trim()),
        _ => input.to_owned(),
    };
    if request.mode == QueryMode::Artist {
        return client
            .resolve_artist_with_providers(&query, request.max_tracks, &request.providers)
            .await;
    }
    let kind = if request.mode == QueryMode::Track {
        Kind::Track
    } else {
        Kind::Album
    };
    let result = client
        .search(
            &query,
            kind,
            request.search_limit,
            &request.country,
            &request.providers,
        )
        .await?;
    let mut ranked = selection::ranked(&query, result.items);
    if ranked.len() < request.pick as usize {
        let failures: Vec<_> = result
            .failures
            .iter()
            .map(|failure| format!("{:?}: {}", failure.provider, failure.message))
            .collect();
        let suffix = if failures.is_empty() {
            String::new()
        } else {
            format!(" {}", failures.join("; "))
        };
        return Err(Error::Resolve(format!(
            "no matching recording found for {query:?}.{suffix}"
        )));
    }
    let item = ranked.remove(request.pick as usize - 1);
    if kind == Kind::Track {
        return Ok(Resolved {
            title: item.title.clone(),
            kind: ResourceKind::Track,
            tracks: vec![item],
            limited: false,
        });
    }
    let source = item
        .sources
        .iter()
        .find(|source| {
            matches!(
                source.provider,
                SourcePlatform::Deezer | SourcePlatform::Spotify
            )
        })
        .ok_or_else(|| {
            Error::Resolve(
                "the selected album has no supported collection resolver; use a Spotify or Deezer album link"
                    .into(),
            )
        })?;
    client.resolve_link(&source.url, request.max_tracks).await
}
