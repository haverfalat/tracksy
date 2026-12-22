mod betterlyrics;
mod binilyrics;
mod lrc_red;
mod lrclib;
mod megalobiz;
mod unison;

use super::{Lyrics, LyricsProvider, LyricsQuery};
use futures::stream::{FuturesUnordered, StreamExt};
use std::time::Duration;

const PROVIDER_TIMEOUT: Duration = Duration::from_secs(4);

pub(super) async fn fetch(
    http: &reqwest::Client,
    query: &LyricsQuery,
    providers: &[LyricsProvider],
) -> Option<Lyrics> {
    if providers.is_empty() {
        return None;
    }
    let mut pending = FuturesUnordered::new();
    for (index, &provider) in providers.iter().enumerate() {
        pending.push(async move {
            let result = tokio::time::timeout(PROVIDER_TIMEOUT, fetch_one(http, query, provider))
                .await
                .ok()
                .flatten();
            (index, result)
        });
    }

    let mut settled = vec![false; providers.len()];
    let mut hits: Vec<Option<Lyrics>> = vec![None; providers.len()];

    while let Some((index, result)) = pending.next().await {
        settled[index] = true;
        hits[index] = result;
        for i in 0..providers.len() {
            if !settled[i] {
                break;
            }
            if hits[i].is_some() {
                return hits[i].take();
            }
        }
    }
    None
}

async fn fetch_one(
    http: &reqwest::Client,
    query: &LyricsQuery,
    provider: LyricsProvider,
) -> Option<Lyrics> {
    match provider {
        LyricsProvider::BetterLyrics => betterlyrics::fetch(http, query).await,
        LyricsProvider::LrcRed => lrc_red::fetch(http, query).await,
        LyricsProvider::Lrclib => lrclib::fetch(http, query).await,
        LyricsProvider::BiniLyrics => binilyrics::fetch(http, query).await,
        LyricsProvider::Unison => unison::fetch(http, query).await,
        LyricsProvider::Megalobiz => megalobiz::fetch(http, query).await,
    }
}

pub(super) fn duration_matches(expected_secs: Option<u64>, actual_secs: f64) -> bool {
    match expected_secs {
        Some(expected) if expected > 0 && actual_secs > 0.0 => {
            (actual_secs - expected as f64).abs() <= 5.0
        }
        _ => true,
    }
}
