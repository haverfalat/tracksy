mod transfer;

use crate::{Tracksy, binding_error};
use napi_derive::napi;
use serde_json::Value;
use tracksy::downloaders::{DownloadOptions, DownloaderConfig};

#[napi]
impl Tracksy {
    #[napi]
    pub fn register_downloader(&self, config: Value) -> napi::Result<()> {
        let config: DownloaderConfig = serde_json::from_value(config).map_err(binding_error)?;
        self.client
            .register_downloader(config)
            .map_err(binding_error)
    }

    #[napi]
    pub fn downloaders(&self) -> napi::Result<Value> {
        serde_json::to_value(self.client.downloaders().map_err(binding_error)?)
            .map_err(binding_error)
    }

    #[napi]
    pub fn download_candidates(&self, track: Value, options: Option<Value>) -> napi::Result<Value> {
        let track = serde_json::from_value(track).map_err(binding_error)?;
        let options: DownloadOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        serde_json::to_value(
            self.client
                .download_candidates(&track, &options)
                .map_err(binding_error)?,
        )
        .map_err(binding_error)
    }
}
