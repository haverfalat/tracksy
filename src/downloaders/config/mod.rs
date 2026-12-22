mod lucida;
mod yt_dlp;

use crate::SourcePlatform;
pub use lucida::LucidaConfig;
use serde::Deserialize;
pub use yt_dlp::YtDlpConfig;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "engine", rename_all = "snake_case", deny_unknown_fields)]
pub enum DownloaderConfig {
    Lucida {
        id: String,
        sources: Option<Vec<SourcePlatform>>,
        #[serde(default)]
        options: LucidaConfig,
    },
    YtDlp {
        id: String,
        sources: Option<Vec<SourcePlatform>>,
        #[serde(default)]
        options: YtDlpConfig,
    },
}
