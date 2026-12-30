mod job;
mod models;
mod prepare;
mod progress;
mod publish;

use crate::{Item, Tracksy};
use futures::{StreamExt, stream};
pub use models::{CollectionJob, CollectionOptions, CollectionProgress, CollectionSummary};

pub async fn download_collection(
    client: &Tracksy,
    tracks: Vec<Item>,
    collection: bool,
    options: &CollectionOptions,
) -> CollectionSummary {
    let plans = options.naming.for_tracks(&tracks, collection);
    download_planned(client, tracks, plans, options).await
}

pub(super) async fn download_planned(
    client: &Tracksy,
    tracks: Vec<Item>,
    plans: Vec<super::OutputPlan<'_>>,
    options: &CollectionOptions,
) -> CollectionSummary {
    let total = tracks.len();
    debug_assert_eq!(plans.len(), total);
    let jobs: Vec<_> = tracks
        .into_iter()
        .zip(plans)
        .enumerate()
        .map(|(index, (track, plan))| async move {
            let job = job::run(client, track, index + 1, total, &plan, options).await;
            (index, job)
        })
        .collect();
    let mut results: Vec<_> = stream::iter(jobs)
        .buffer_unordered(options.jobs.clamp(1, 16))
        .collect()
        .await;
    results.sort_by_key(|(index, _)| *index);
    let results: Vec<_> = results.into_iter().map(|(_, result)| result).collect();
    let completed = results
        .iter()
        .filter(|job| {
            job.outcome
                .as_ref()
                .is_some_and(|outcome| outcome.download.is_some())
        })
        .count();
    CollectionSummary {
        completed,
        failed: total - completed,
        results,
    }
}
