use crate::SourcePlatform;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioFormat {
    Original,
    #[default]
    Mp3,
    Flac,
    M4a,
    Opus,
    Wav,
    Aac,
    Vorbis,
    Alac,
}

impl AudioFormat {
    pub(super) fn argument(self) -> &'static str {
        match self {
            Self::Original => "best",
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
            Self::M4a => "m4a",
            Self::Opus => "opus",
            Self::Wav => "wav",
            Self::Aac => "aac",
            Self::Vorbis => "vorbis",
            Self::Alac => "alac",
        }
    }

    pub(crate) fn expected_extension(self) -> Option<&'static str> {
        match self {
            Self::Original => None,
            Self::Vorbis => Some("ogg"),
            Self::Alac => Some("m4a"),
            other => Some(other.argument()),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioQuality {
    #[default]
    Best,
    Worst,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct DownloadOptions {
    #[serde(skip)]
    pub progress: Option<tokio::sync::mpsc::UnboundedSender<super::DownloadProgress>>,
    pub directory: PathBuf,
    pub downloader: Option<String>,
    pub source: Option<SourcePlatform>,
    pub format: AudioFormat,
    pub quality: AudioQuality,
    pub bitrate_kbps: Option<u32>,
    pub timeout_ms: u32,
    pub fallback: bool,
}

impl Default for DownloadOptions {
    fn default() -> Self {
        Self {
            directory: "downloads".into(),
            progress: None,
            downloader: None,
            source: None,
            format: AudioFormat::Mp3,
            quality: AudioQuality::Best,
            bitrate_kbps: None,
            timeout_ms: 300_000,
            fallback: true,
        }
    }
}
