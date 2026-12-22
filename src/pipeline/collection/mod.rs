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
    let total = tracks.len();
    let mut albums = std::collections::HashMap::new();
    let numbered = tracks
        .into_iter()
        .enumerate()
        .map(|(index, track)| {
            let key = (track.artists.first().cloned(), track.album.clone());
            let number = albums.entry(key).or_insert(0usize);
            *number += 1;
            (index + 1, *number, track)
        })
        .collect::<Vec<_>>();
    let mut results: Vec<_> = stream::iter(numbered.into_iter().map(
        |(index, number, track)| async move {
            let job = job::run(client, track, index, total, number, collection, options).await;
            (index, job)
        },
    ))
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
