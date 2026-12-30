use super::{CollectionJob, CollectionOptions, CollectionProgress, prepare, progress};
use crate::{Item, Tracksy};

pub(super) async fn run(
    client: &Tracksy,
    mut track: Item,
    index: usize,
    total: usize,
    plan: &crate::pipeline::OutputPlan<'_>,
    options: &CollectionOptions,
) -> CollectionJob {
    let progress = options.progress.clone();
    if let Some(progress) = &progress {
        let _ = progress.send(CollectionProgress::TrackStarted {
            index,
            total,
            title: track.title.clone(),
        });
    }
    if let Some(ext) = options.download.format.expected_extension()
        && let Ok(dest) = plan.destination(&track, &options.download.directory, ext)
        && tokio::fs::try_exists(&dest).await.unwrap_or(false)
    {
        let error = format!("destination already exists: {}", dest.display());
        if let Some(progress) = &progress {
            let _ = progress.send(CollectionProgress::TrackFinished {
                index,
                total,
                title: track.title.clone(),
                saved: Vec::new(),
                error: Some(error.clone()),
            });
        }
        return CollectionJob {
            track,
            outcome: None,
            error: Some(error),
        };
    }
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let forwarder = progress.as_ref().map(|progress| {
        let progress = progress.clone();
        tokio::spawn(progress::forward(progress, index, total, receiver))
    });
    let mut download = options.download.clone();
    download.progress = Some(sender);
    let want_lyrics = options.lyrics.embed || options.lyrics.save_lrc;
    let lyrics_query = want_lyrics.then(|| crate::lyrics::LyricsQuery::from_track(&track));
    let (mut outcome, prefetched_lyrics) = tokio::join!(
        prepare::perform(
            client,
            &mut track,
            &download,
            &options.country,
            options.enrich,
            options.providers.as_deref(),
        ),
        async {
            match &lyrics_query {
                Some(query) => {
                    client
                        .lyrics(query, options.lyrics.providers.as_deref())
                        .await
                }
                None => None,
            }
        }
    );
    let saved = match &mut outcome {
        Ok(result) => {
            match super::publish::finish(
                client,
                &mut track,
                result,
                options,
                plan,
                lyrics_query.as_ref(),
                prefetched_lyrics,
            )
            .await
            {
                Ok(saved) => saved,
                Err(error) => {
                    outcome = Err(error);
                    Vec::new()
                }
            }
        }
        Err(_) => Vec::new(),
    };
    drop(download);
    if let Some(forwarder) = forwarder {
        let _ = forwarder.await;
    }
    let (outcome, error) = match outcome {
        Ok(outcome) => {
            let error = if outcome.download.is_none() {
                Some(
                    outcome
                        .failures
                        .iter()
                        .map(|failure| {
                            format!(
                                "{:?} via {}: {}",
                                failure.source.provider, failure.downloader, failure.message
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            } else {
                None
            };
            (Some(outcome), error)
        }
        Err(error) => (None, Some(error)),
    };
    if let Some(progress) = &progress {
        let _ = progress.send(CollectionProgress::TrackFinished {
            index,
            total,
            title: track.title.clone(),
            saved: saved.clone(),
            error: error.clone(),
        });
    }
    CollectionJob {
        track,
        outcome,
        error,
    }
}
