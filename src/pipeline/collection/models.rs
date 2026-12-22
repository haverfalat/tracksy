use crate::{Item, SourcePlatform};
use crate::downloaders::{DownloadOptions, DownloadOutcome, DownloadProgress};
use crate::lyrics::LyricsConfig;
use crate::pipeline::naming::Naming;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CollectionProgress {
    TrackStarted {
        index: usize,
        total: usize,
        title: String,
    },
    Download {
        index: usize,
        total: usize,
        event: DownloadProgress,
    },
    TrackFinished {
        index: usize,
        total: usize,
        title: String,
        saved: Vec<PathBuf>,
        error: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct CollectionOptions {
    pub naming: Naming,
    pub jobs: usize,
    pub enrich: bool,
    pub country: String,
    #[serde(default)]
    pub providers: Option<Vec<SourcePlatform>>,
    pub download: DownloadOptions,
    #[serde(default)]
    pub lyrics: LyricsConfig,
    #[serde(skip)]
    pub progress: Option<UnboundedSender<CollectionProgress>>,
}

fn default_jobs() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get().clamp(1, 8))
        .unwrap_or(4)
}

impl Default for CollectionOptions {
    fn default() -> Self {
        Self {
            naming: Naming::default(),
            jobs: default_jobs(),
            enrich: true,
            country: "US".into(),
            providers: None,
            download: DownloadOptions::default(),
            lyrics: LyricsConfig::default(),
            progress: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CollectionJob {
    pub track: Item,
    pub outcome: Option<DownloadOutcome>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CollectionSummary {
    pub completed: usize,
    pub failed: usize,
    pub results: Vec<CollectionJob>,
}
