mod betterlyrics;
mod binilyrics;
mod lrc_red;
mod lrclib;
mod megalobiz;
mod unison;

use super::{Lyrics, LyricsProvider, LyricsQuery};
use std::time::Duration;

const PROVIDER_TIMEOUT: Duration = Duration::from_secs(5);

pub(super) async fn fetch(
    http: &reqwest::Client,
    query: &LyricsQuery,
    providers: &[LyricsProvider],
) -> Option<Lyrics> {
    for &provider in providers {
        let attempt = tokio::time::timeout(PROVIDER_TIMEOUT, fetch_one(http, query, provider))
            .await
            .ok()
            .flatten();
        if let Some(lyrics) = attempt {
            return Some(lyrics);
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
