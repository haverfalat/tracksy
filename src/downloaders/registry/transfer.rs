use super::{Registered, Registry, planning::check_track};
use crate::downloaders::{
    AudioQuality, DownloadError, DownloadFailure, DownloadOptions, DownloadOutcome,
    DownloadProgress, StreamOutcome, output,
};
use crate::{Item, Source};
use futures::{StreamExt, stream};
use std::time::Duration;
use tokio::time::{Instant, timeout_at};

// Retry a failed media transfer once after the other candidates. Never retry
// account restrictions, catalog errors, local conversion or filesystem failures.
fn retry_transfer(error: &DownloadError) -> bool {
    let DownloadError::Process(message) = error else {
        return false;
    };
    let Some(line) = message.lines().rev().find(|line| line.contains("ERROR:")) else {
        return false;
    };
    let line = line.to_ascii_lowercase();
    let transient = [
        "http error 403:",
        "http error 429:",
        "http error 500:",
        "http error 502:",
        "http error 503:",
        "http error 504:",
        "timed out",
        "connection reset",
        "broken pipe",
        "unexpected eof",
        "did not get any data blocks",
        "giving up after",
    ]
    .iter()
    .any(|pattern| line.contains(pattern));
    let is_transfer = line.contains("unable to download video data:")
        || line.contains("fragment")
        || line.contains("did not get any data blocks");
    transient && is_transfer
}

impl Registry {
    pub async fn download(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        check_track(item)?;
        self.download_sources(&item.sources, options).await
    }

    pub async fn download_source(
        &self,
        source: &Source,
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        self.download_sources(std::slice::from_ref(source), options)
            .await
    }

    pub async fn stream(
        &self,
        item: &Item,
        options: &DownloadOptions,
    ) -> Result<StreamOutcome, DownloadError> {
        check_track(item)?;
        self.stream_sources(&item.sources, options).await
    }

    pub async fn stream_source(
        &self,
        source: &Source,
        options: &DownloadOptions,
    ) -> Result<StreamOutcome, DownloadError> {
        self.stream_sources(std::slice::from_ref(source), options)
            .await
    }

    async fn stream_sources(
        &self,
        sources: &[Source],
        options: &DownloadOptions,
    ) -> Result<StreamOutcome, DownloadError> {
        let plan = self.plan(sources, options)?;
        if plan.is_empty() {
            return Err(DownloadError::NoCompatibleSource);
        }
        let deadline = output::deadline(options);
        let mut failures = Vec::new();
        let mut remaining = plan.into_iter();
        while let Some((provider, source)) = remaining.next() {
            let now = Instant::now();
            let budget = deadline.saturating_duration_since(now);
            if budget.is_zero() {
                if failures.is_empty() {
                    return Err(DownloadError::Timeout);
                }
                break;
            }
            let attempt_deadline = if options.fallback && remaining.len() > 0 {
                now + budget / (remaining.len() as u32 + 1)
            } else {
                deadline
            };
            match timeout_at(attempt_deadline, provider.stream(&source, options)).await {
                Ok(Ok(Some(stream))) => {
                    return Ok(StreamOutcome {
                        stream: Some(stream),
                        failures,
                    });
                }
                Ok(Ok(None)) => {
                    failures.push(DownloadFailure {
                        downloader: provider.info().id,
                        source,
                        message: "adapter does not support direct stream URLs".into(),
                    });
                }
                Ok(Err(error)) => {
                    failures.push(DownloadFailure {
                        downloader: provider.info().id,
                        source,
                        message: error.to_string(),
                    });
                }
                Err(_) => {
                    failures.push(DownloadFailure {
                        downloader: provider.info().id,
                        source,
                        message: DownloadError::Timeout.to_string(),
                    });
                }
            }
            if !options.fallback {
                break;
            }
        }
        Ok(StreamOutcome {
            stream: None,
            failures,
        })
    }

    async fn rank(
        &self,
        plan: Vec<(Registered, Source)>,
        options: &DownloadOptions,
        deadline: Instant,
    ) -> Vec<(Registered, Source)> {
        // Never let metadata probes exhaust the transfer budget.
        let now = Instant::now();
        let until = now + (deadline.saturating_duration_since(now) / 5).min(Duration::from_secs(8));
        if let Some(progress) = &options.progress {
            let _ = progress.send(DownloadProgress::Message {
                message: format!("Comparing {} sources", plan.len()),
            });
        }
        let probes: Vec<_> = plan
            .into_iter()
            .map(|(provider, source)| async move {
                let priority = self.priority_rank(source.provider);
                let quality = if Instant::now() < until {
                    timeout_at(until, provider.source_quality(&source, options))
                        .await
                        .ok()
                        .flatten()
                } else {
                    None
                };
                (priority, quality, provider, source)
            })
            .collect();
        let mut ranked: Vec<_> = stream::iter(probes).buffered(3).collect().await;
        // Buffered probes and stable sorting preserve configured order for ties.
        ranked.sort_by_key(|(priority, quality, _, _)| (*priority, std::cmp::Reverse(*quality)));
        ranked
            .into_iter()
            .map(|(_, _, provider, source)| (provider, source))
            .collect()
    }

    async fn download_sources(
        &self,
        sources: &[Source],
        options: &DownloadOptions,
    ) -> Result<DownloadOutcome, DownloadError> {
        let mut plan = self.plan(sources, options)?;
        if plan.is_empty() {
            return Err(DownloadError::NoCompatibleSource);
        }
        let deadline = output::deadline(options);
        if options.quality == AudioQuality::Best
            && plan.iter().any(|(_, source)| source != &plan[0].1)
        {
            plan = self.rank(plan, options, deadline).await;
        }
        let mut failures = Vec::new();
        let mut remaining = plan.into_iter();
        let mut retry = None;
        loop {
            let (provider, source, second_pass) = if let Some((provider, source)) = remaining.next()
            {
                (provider, source, false)
            } else if let Some((provider, source)) = retry.take() {
                let delay = Duration::from_secs(2);
                if deadline.saturating_duration_since(Instant::now()) <= delay {
                    break;
                }
                if let Some(progress) = &options.progress {
                    let _ = progress.send(DownloadProgress::Message {
                        message: "Waiting to retry transfer".into(),
                    });
                }
                tokio::time::sleep(delay).await;
                (provider, source, true)
            } else {
                break;
            };
            let now = Instant::now();
            let budget = deadline.saturating_duration_since(now);
            if budget.is_zero() {
                if failures.is_empty() {
                    return Err(DownloadError::Timeout);
                }
                break;
            }
            // Give each remaining route a share. Fast failures leave more time for the rest.
            let attempt_deadline = if options.fallback && remaining.len() > 0 {
                now + budget / (remaining.len() as u32 + 1)
            } else {
                deadline
            };
            match output::download(provider.as_ref(), &source, options, attempt_deadline).await {
                Ok(download) => {
                    return Ok(DownloadOutcome {
                        download: Some(download),
                        failures,
                    });
                }
                Err(error) => {
                    if options.fallback && !second_pass && retry.is_none() && retry_transfer(&error)
                    {
                        retry = Some((provider.clone(), source.clone()));
                    }
                    failures.push(DownloadFailure {
                        downloader: provider.info().id,
                        source,
                        message: error.to_string(),
                    });
                    if !options.fallback {
                        break;
                    }
                }
            }
        }
        Ok(DownloadOutcome {
            download: None,
            failures,
        })
    }
}
