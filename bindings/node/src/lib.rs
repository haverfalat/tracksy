mod downloads;
mod pipeline;
mod resolve;

use napi_derive::napi;
use serde_json::Value;
use tracksy::config::{ClientConfig, SearchOptions};

#[napi(js_name = "Tracksy")]
pub struct Tracksy {
    client: tracksy::Tracksy,
}

#[napi]
impl Tracksy {
    #[napi(constructor)]
    pub fn new(config: Option<Value>) -> napi::Result<Self> {
        let config: ClientConfig =
            serde_json::from_value(config.unwrap_or_else(|| serde_json::json!({})))
                .map_err(|error| napi::Error::new(napi::Status::InvalidArg, error.to_string()))?;
        let client = tracksy::Tracksy::from_config(config).map_err(binding_error)?;
        Ok(Self { client })
    }

    #[napi]
    pub fn config(&self) -> napi::Result<Value> {
        serde_json::to_value(self.client.info()).map_err(binding_error)
    }

    #[napi]
    pub fn metadata_providers(&self) -> napi::Result<Value> {
        serde_json::to_value(tracksy::METADATA_PROVIDERS).map_err(binding_error)
    }

    #[napi]
    pub async fn search(&self, query: String, options: Option<Value>) -> napi::Result<Value> {
        let options: SearchOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(|error| napi::Error::new(napi::Status::InvalidArg, error.to_string()))?;
        let search = options.apply(self.client.config());
        let result = self
            .client
            .search(
                &query,
                search.kind,
                search.limit,
                &search.country,
                &search.providers,
            )
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }
}

fn binding_error(error: impl std::fmt::Display) -> napi::Error {
    napi::Error::from_reason(error.to_string())
}
