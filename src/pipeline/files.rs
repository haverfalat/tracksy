use super::naming::{self, Fields};
use crate::lyrics::Lyrics;
use crate::{Item, Tracksy};
use std::path::{Path, PathBuf};

fn destination_path(
    track: &Item,
    root: &Path,
    template: &str,
    grouped: bool,
    number: usize,
    extension: &str,
) -> Result<PathBuf, String> {
    let artist = if track.artists.is_empty() {
        "Unknown artist".to_owned()
    } else {
        track.artists.join(", ")
    };
    let album_artist = track
        .artists
        .first()
        .cloned()
        .unwrap_or_else(|| "Unknown artist".into());
    let album = track.album.as_deref();
    let year = track.release_date.as_deref().and_then(|date| date.get(..4));
    let fields = Fields {
        artist: &artist,
        album_artist: &album_artist,
        album,
        title: &track.title,
        track: grouped.then_some(number),
        year,
        ext: extension,
    };
    Ok(root.join(naming::render(template, &fields)?))
}

pub fn planned_destination(
    track: &Item,
    root: &Path,
    template: &str,
    grouped: bool,
    number: usize,
    extension: &str,
) -> Result<PathBuf, String> {
    destination_path(track, root, template, grouped, number, extension)
}

pub async fn publish(
    client: &Tracksy,
    track: &Item,
    path: &Path,
    root: &Path,
    template: &str,
    grouped: bool,
    number: usize,
    lyrics: Option<&Lyrics>,
    embed_lyrics: bool,
    save_lrc: bool,
) -> Result<PathBuf, String> {
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("audio");
    let destination = destination_path(track, root, template, grouped, number, extension)?;
    if let Some(directory) = destination.parent() {
        tokio::fs::create_dir_all(directory)
            .await
            .map_err(|e| e.to_string())?;
    }
    if destination.exists() {
        return Err(format!(
            "destination already exists: {}",
            destination.display()
        ));
    }
    let embedded = embed_lyrics
        .then_some(lyrics)
        .flatten()
        .filter(|l| !l.instrumental)
        .and_then(|l| l.lrc.as_deref().or(Some(l.plain.as_str())));
    super::tags::write(client, track, path, grouped.then_some(number), embedded).await?;
    tokio::fs::hard_link(path, &destination)
        .await
        .map_err(|error| format!("cannot publish {}: {error}", destination.display()))?;
    let published = destination
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if save_lrc
        && let Some(lyrics) = lyrics.filter(|l| !l.instrumental)
    {
        let (ext, body) = match &lyrics.lrc {
            Some(lrc) => ("lrc", lrc.as_str()),
            None => ("txt", lyrics.plain.as_str()),
        };
        if !body.trim().is_empty() {
            let sidecar = published.with_extension(ext);
            let _ = tokio::fs::write(sidecar, body).await;
        }
    }
    Ok(published)
}

pub async fn save_lyrics_only(
    track: &Item,
    lyrics: &Lyrics,
    root: &Path,
    template: &str,
    grouped: bool,
    number: usize,
) -> Result<PathBuf, String> {
    let (ext, body) = match &lyrics.lrc {
        Some(lrc) => ("lrc", lrc.as_str()),
        None => ("txt", lyrics.plain.as_str()),
    };
    let destination = destination_path(track, root, template, grouped, number, ext)?;
    if let Some(directory) = destination.parent() {
        tokio::fs::create_dir_all(directory)
            .await
            .map_err(|e| e.to_string())?;
    }
    tokio::fs::write(&destination, body)
        .await
        .map_err(|e| e.to_string())?;
    destination
        .canonicalize()
        .map_err(|error| error.to_string())
}
