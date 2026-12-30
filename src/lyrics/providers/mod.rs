mod betterlyrics;
mod binilyrics;
mod lrc_red;
mod lrclib;
mod megalobiz;
mod spicy;
mod unison;

use super::{Lyrics, LyricsProvider, LyricsQuery};
use futures::stream::{FuturesUnordered, StreamExt};
use serde::de::DeserializeOwned;
use std::time::Duration;

const PROVIDER_TIMEOUT: Duration = Duration::from_secs(4);

enum Slot {
    Pending,
    Settled(Option<Lyrics>),
}

pub(super) async fn fetch(
    http: &reqwest::Client,
    query: &LyricsQuery,
    providers: &[LyricsProvider],
    config: &super::LyricsConfig,
) -> Result<Option<Lyrics>, crate::Error> {
    if providers.is_empty() {
        return Ok(None);
    }
    let mut failure = None;
    let mut pending = FuturesUnordered::new();
    for (index, &provider) in providers.iter().enumerate() {
        pending.push(async move {
            let result =
                tokio::time::timeout(PROVIDER_TIMEOUT, fetch_one(http, query, provider, config))
                    .await
                    .unwrap_or_else(|_| {
                        if provider == LyricsProvider::SpicyLyrics {
                            Err(crate::Error::Resolve("Spicy Lyrics timed out".into()))
                        } else {
                            Ok(None)
                        }
                    });
            (index, result)
        });
    }

    let mut slots: Vec<Slot> = (0..providers.len()).map(|_| Slot::Pending).collect();

    while let Some((index, result)) = pending.next().await {
        slots[index] = match result {
            Ok(hit) => Slot::Settled(hit),
            Err(error) => {
                failure = Some(error);
                Slot::Settled(None)
            }
        };
        for slot in &mut slots {
            match slot {
                Slot::Pending => break,
                Slot::Settled(hit) if hit.is_some() => return Ok(hit.take()),
                Slot::Settled(_) => {}
            }
        }
    }
    match failure {
        Some(err) => Err(err),
        None => Ok(None),
    }
}

async fn fetch_one(
    http: &reqwest::Client,
    query: &LyricsQuery,
    provider: LyricsProvider,
    config: &super::LyricsConfig,
) -> Result<Option<Lyrics>, crate::Error> {
    Ok(match provider {
        LyricsProvider::SpicyLyrics => return spicy::fetch(http, query, config).await,
        _ if query.title.trim().is_empty() => None,
        LyricsProvider::BetterLyrics => betterlyrics::fetch(http, query).await,
        LyricsProvider::LrcRed => lrc_red::fetch(http, query).await,
        LyricsProvider::Lrclib => lrclib::fetch(http, query).await,
        LyricsProvider::BiniLyrics => binilyrics::fetch(http, query).await,
        LyricsProvider::Unison => unison::fetch(http, query).await,
        LyricsProvider::Megalobiz => megalobiz::fetch(http, query).await,
    })
}

pub(super) async fn get_json<T: DeserializeOwned>(req: reqwest::RequestBuilder) -> Option<T> {
    req.send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()
}

pub(super) async fn get_text(req: reqwest::RequestBuilder) -> Option<String> {
    req.send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()
}

pub(super) fn duration_matches(expected_secs: Option<u64>, actual_secs: f64) -> bool {
    match expected_secs {
        Some(expected) if expected > 0 && actual_secs > 0.0 => {
            (actual_secs - expected as f64).abs() <= 5.0
        }
        _ => true,
    }
}

pub(super) fn duration_opt_matches(expected_secs: Option<u64>, actual_secs: Option<f64>) -> bool {
    actual_secs.is_none_or(|d| duration_matches(expected_secs, d))
}

pub(super) struct QueryMatcher {
    title: String,
    artist: String,
    duration_secs: Option<u64>,
}

impl QueryMatcher {
    pub(super) fn new(query: &LyricsQuery) -> Self {
        Self {
            title: crate::metadata::normalize_name(&query.title),
            artist: crate::metadata::normalize_name(&query.artist),
            duration_secs: query.duration_secs(),
        }
    }

    pub(super) fn matches(
        &self,
        title: Option<&str>,
        artist: Option<&str>,
        duration: Option<f64>,
    ) -> bool {
        let title_ok = title.is_some_and(|t| crate::metadata::normalize_name(t) == self.title);
        let artist_ok = self.artist.is_empty()
            || artist.is_some_and(|a| crate::metadata::normalize_name(a).contains(&self.artist));
        title_ok && artist_ok && duration_opt_matches(self.duration_secs, duration)
    }
}
