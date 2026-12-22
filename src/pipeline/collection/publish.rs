use super::CollectionOptions;
use crate::downloaders::DownloadOutcome;
use crate::pipeline::{file_metadata, files};
use crate::{Item, Tracksy};
use std::path::PathBuf;

pub(super) async fn finish(
    client: &Tracksy,
    track: &mut Item,
    outcome: &mut DownloadOutcome,
    options: &CollectionOptions,
    grouped: bool,
    number: usize,
    prefetched_lyrics: Option<crate::lyrics::Lyrics>,
) -> Result<Vec<PathBuf>, String> {
    let mut saved = Vec::new();
    let Some(download) = &mut outcome.download else {
        return Ok(saved);
    };
    let fetched_lyrics = if prefetched_lyrics.is_some() {
        prefetched_lyrics
    } else if options.lyrics.embed || options.lyrics.save_lrc {
        client
            .lyrics_for_track(track, options.lyrics.providers.as_deref())
            .await
    } else {
        None
    };
    for file in &mut download.files {
        let staged = file.path.clone();
        let result = async {
            file_metadata::fill(track, &staged).await?;
            let template = if grouped {
                &options.naming.collection
            } else {
                &options.naming.single
            };
            files::publish(
                &client.http,
                track,
                &staged,
                &options.download.directory,
                template,
                grouped,
                number,
                fetched_lyrics.as_ref(),
                options.lyrics.embed,
                options.lyrics.save_lrc,
            )
            .await
        }
        .await;
        if let Some(directory) = staged.parent() {
            let _ = tokio::fs::remove_dir_all(directory).await;
        }
        let path = result?;
        file.bytes = tokio::fs::metadata(&path)
            .await
            .map_err(|error| error.to_string())?
            .len();
        file.path = path.clone();
        saved.push(path);
    }
    Ok(saved)
}
