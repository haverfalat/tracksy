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
    plan: &crate::pipeline::OutputPlan<'_>,
    initial_lyrics_query: Option<&crate::lyrics::LyricsQuery>,
    mut fetched_lyrics: Option<crate::lyrics::Lyrics>,
) -> Result<Vec<PathBuf>, String> {
    let mut saved = Vec::new();
    let Some(download) = &mut outcome.download else {
        return Ok(saved);
    };
    let want_lyrics = options.lyrics.embed || options.lyrics.save_lrc;
    let mut retried_lyrics = false;
    for file in &mut download.files {
        let staged = file.path.clone();
        let result = async {
            file_metadata::fill(track, &staged).await?;
            if want_lyrics && fetched_lyrics.is_none() && !retried_lyrics {
                let updated = crate::lyrics::LyricsQuery::from_track(track);
                if initial_lyrics_query != Some(&updated) {
                    retried_lyrics = true;
                    fetched_lyrics = client
                        .lyrics(&updated, options.lyrics.providers.as_deref())
                        .await;
                }
            }
            files::publish(
                client,
                track,
                &staged,
                &options.download.directory,
                plan,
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
