use crate::{Tracksy, binding_error};
use napi_derive::napi;
use serde_json::Value;
use tracksy::downloaders::DownloadOptions;

#[napi]
impl Tracksy {
    #[napi]
    pub async fn download(&self, track: Value, options: Option<Value>) -> napi::Result<Value> {
        let track = serde_json::from_value(track).map_err(binding_error)?;
        let options: DownloadOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let result = self
            .client
            .download(&track, &options)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn download_source(
        &self,
        source: Value,
        options: Option<Value>,
    ) -> napi::Result<Value> {
        let source = serde_json::from_value(source).map_err(binding_error)?;
        let options: DownloadOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let result = self
            .client
            .download_source(&source, &options)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn stream(&self, track: Value, options: Option<Value>) -> napi::Result<Value> {
        let track = serde_json::from_value(track).map_err(binding_error)?;
        let options: DownloadOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let result = self
            .client
            .stream(&track, &options)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn stream_source(
        &self,
        source: Value,
        options: Option<Value>,
    ) -> napi::Result<Value> {
        let source = serde_json::from_value(source).map_err(binding_error)?;
        let options: DownloadOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let result = self
            .client
            .stream_source(&source, &options)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }
}
