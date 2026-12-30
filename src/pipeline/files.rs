use super::OutputPlan;
use super::naming::{self, Fields};
use crate::lyrics::Lyrics;
use crate::{Item, Tracksy};
use std::path::{Path, PathBuf};

fn lyrics_sidecar(lyrics: &Lyrics) -> (&'static str, &str) {
    match &lyrics.lrc {
        Some(lrc) => ("lrc", lrc.as_str()),
        None => ("txt", lyrics.plain.as_str()),
    }
}

impl OutputPlan<'_> {
    pub fn destination(
        &self,
        track: &Item,
        root: &Path,
        extension: &str,
    ) -> Result<PathBuf, String> {
        let artist = if track.artists.is_empty() {
            "Unknown artist".to_owned()
        } else {
            track.artists.join(", ")
        };
        let album_artist = track.artists.first().map_or("Unknown artist", String::as_str);
        let album = track.album.as_deref();
        let year = track.release_date.as_deref().and_then(|date| date.get(..4));
        let fields = Fields {
            collection: &self.folder,
            artist: &artist,
            album_artist,
            album,
            title: &track.title,
            track: self.number,
            year,
            ext: extension,
        };
        Ok(root.join(naming::render(self.template, &fields)?))
    }

    pub async fn save_lyrics(
        &self,
        track: &Item,
        lyrics: &Lyrics,
        root: &Path,
    ) -> Result<PathBuf, String> {
        let (ext, body) = lyrics_sidecar(lyrics);
        let destination = self.destination(track, root, ext)?;
        if let Some(directory) = destination.parent() {
            tokio::fs::create_dir_all(directory)
                .await
                .map_err(|e| e.to_string())?;
        }
        tokio::fs::write(&destination, body)
            .await
            .map_err(|e| e.to_string())?;
        tokio::fs::canonicalize(&destination)
            .await
            .map_err(|error| error.to_string())
    }
}

pub async fn publish(
    client: &Tracksy,
    track: &Item,
    path: &Path,
    root: &Path,
    plan: &OutputPlan<'_>,
    lyrics: Option<&Lyrics>,
    embed_lyrics: bool,
    save_lrc: bool,
) -> Result<PathBuf, String> {
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("audio");
    let destination = plan.destination(track, root, extension)?;
    if let Some(directory) = destination.parent() {
        tokio::fs::create_dir_all(directory)
            .await
            .map_err(|e| e.to_string())?;
    }
    if tokio::fs::try_exists(&destination).await.unwrap_or(false) {
        return Err(format!(
            "destination already exists: {}",
            destination.display()
        ));
    }
    let embedded = embed_lyrics
        .then_some(lyrics)
        .flatten()
        .filter(|l| !l.instrumental)
        .map(|l| l.lrc.as_deref().unwrap_or(&l.plain));
    super::tags::write(client, track, path, plan.tag_number, embedded).await?;
    tokio::fs::hard_link(path, &destination)
        .await
        .map_err(|error| format!("cannot publish {}: {error}", destination.display()))?;
    let published = tokio::fs::canonicalize(&destination)
        .await
        .map_err(|error| error.to_string())?;
    if save_lrc && let Some(lyrics) = lyrics.filter(|l| !l.instrumental) {
        let (ext, body) = lyrics_sidecar(lyrics);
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
    OutputPlan::legacy(track, template, grouped, number)
        .save_lyrics(track, lyrics, root)
        .await
}

#[cfg(test)]
#[path = "../../tests/unit/pipeline/lyrics.rs"]
mod tests;
