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
