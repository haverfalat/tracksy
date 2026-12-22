use crate::Source;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DownloadProgress {
    Attempt {
        downloader: String,
        source: Source,
    },
    Transfer {
        downloaded: u64,
        total: Option<u64>,
        speed: Option<f64>,
    },
    Message {
        message: String,
    },
}
