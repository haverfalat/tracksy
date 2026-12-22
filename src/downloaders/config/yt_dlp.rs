use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct YtDlpConfig {
    pub executable: PathBuf,
    pub ffmpeg_location: Option<PathBuf>,
    pub cookies_file: Option<PathBuf>,
    pub format_selector: Option<String>,
    pub retries: u8,
    pub metadata: bool,
    pub thumbnail: bool,
}

impl Default for YtDlpConfig {
    fn default() -> Self {
        Self {
            executable: "yt-dlp".into(),
            ffmpeg_location: None,
            cookies_file: None,
            format_selector: None,
            retries: 2,
            metadata: true,
            thumbnail: true,
        }
    }
}
