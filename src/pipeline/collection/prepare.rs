use crate::downloaders::{DownloadOptions, DownloadOutcome};
use crate::{Item, SourcePlatform, Tracksy};

pub(super) async fn perform(
    client: &Tracksy,
    track: &mut Item,
    options: &DownloadOptions,
    country: &str,
    enrich: bool,
    providers: Option<&[SourcePlatform]>,
) -> Result<DownloadOutcome, String> {
    let routes = client
        .download_candidates(track, options)
        .map_err(|e| e.to_string())?;
    let has_route = !routes.is_empty();
    let seek_alternatives = options.fallback
        && routes.len() == 1
        && (track.duration_ms.is_some() || track.isrc.is_some());
    let needs_metadata = track.album.is_none() || track.artwork_url.is_none();
    if enrich
        && (!has_route || seek_alternatives || (needs_metadata && track.duration_ms.is_some()))
    {
        let search_providers = providers.unwrap_or(crate::METADATA_PROVIDERS);
        match client
            .enrich_for_download(track.clone(), country, options, search_providers)
            .await
        {
            Ok(enriched) => *track = enriched,
            Err(error) if !has_route => return Err(error.to_string()),
            Err(_) => {}
        }
    }
    if enrich
        && track.release_date.is_none()
        && let Some(source) = track
            .sources
            .iter()
            .find(|source| source.provider == SourcePlatform::Deezer)
        && let Ok(resolved) = client.resolve_link(&source.url, Some(1)).await
        && let Some(details) = resolved.tracks.first()
    {
        track.release_date.clone_from(&details.release_date);
        if track.album.is_none() {
            track.album.clone_from(&details.album);
        }
        if track.isrc.is_none() {
            track.isrc.clone_from(&details.isrc);
        }
    }
    client
        .download(track, options)
        .await
        .map_err(|error| error.to_string())
}
