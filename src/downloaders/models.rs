use super::{AudioFormat, AudioQuality};
use crate::{Source, SourcePlatform};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
pub struct DownloaderInfo {
    pub id: String,
    pub engine: String,
    pub sources: Vec<SourcePlatform>,
    pub formats: Vec<AudioFormat>,
    pub qualities: Vec<AudioQuality>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadCandidate {
    pub downloader: String,
    pub source: Source,
}

#[derive(Debug, Serialize)]
pub struct DownloadedFile {
    pub path: PathBuf,
    pub extension: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct DownloadResult {
    pub downloader: String,
    pub source: Source,
    pub files: Vec<DownloadedFile>,
}

#[derive(Debug, Serialize)]
pub struct DownloadFailure {
    pub downloader: String,
    pub source: Source,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DownloadOutcome {
    pub download: Option<DownloadResult>,
    pub failures: Vec<DownloadFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamInfo {
    pub downloader: String,
    pub source: Source,
    pub url: String,
    pub mime_type: Option<String>,
    pub extension: Option<String>,
    pub codec: Option<String>,
    pub bitrate_kbps: Option<u32>,
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub headers: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct StreamOutcome {
    pub stream: Option<StreamInfo>,
    pub failures: Vec<DownloadFailure>,
}
