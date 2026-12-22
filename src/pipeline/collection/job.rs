use super::{CollectionJob, CollectionOptions, CollectionProgress, prepare, progress};
use crate::{Item, Tracksy};

pub(super) async fn run(
    client: &Tracksy,
    mut track: Item,
    index: usize,
    total: usize,
    number: usize,
    grouped: bool,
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
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let forwarder = progress.as_ref().map(|progress| {
        let progress = progress.clone();
        tokio::spawn(progress::forward(progress, index, total, receiver))
    });
    let mut download = options.download.clone();
    download.progress = Some(sender);
    let mut outcome = prepare::perform(
        client,
        &mut track,
        &download,
        &options.country,
        options.enrich,
        options.providers.as_deref(),
    )
    .await;
    let saved = match &mut outcome {
        Ok(result) => {
            match super::publish::finish(client, &mut track, result, options, grouped, number).await {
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
                        .map(|failure| failure.message.clone())
                        .collect::<Vec<_>>()
                        .join("; "),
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
