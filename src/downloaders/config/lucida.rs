use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LucidaConfig {
    pub executable: PathBuf,
    pub country: String,
    pub metadata: bool,
    pub private: bool,
    pub cover: bool,
    pub track_workers: u16,
}

impl Default for LucidaConfig {
    fn default() -> Self {
        Self {
            executable: "lucida".into(),
            country: "auto".into(),
            metadata: true,
            private: true,
            cover: true,
            track_workers: 1,
        }
    }
}
