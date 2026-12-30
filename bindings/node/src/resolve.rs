use crate::{Tracksy, binding_error};
use napi_derive::napi;
use serde::Deserialize;
use serde_json::Value;
use tracksy::Item;
use tracksy::config::{EnrichOptions, LyricsInput, LyricsOptions};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct Options {
    max_tracks: Option<usize>,
}

#[napi]
impl Tracksy {
    #[napi]
    pub async fn resolve_link(&self, input: String, options: Option<Value>) -> napi::Result<Value> {
        let options: Options =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let result = self
            .client
            .resolve_link(&input, options.max_tracks)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn enrich_track(&self, track: Value, options: Option<Value>) -> napi::Result<Value> {
        let track: Item = serde_json::from_value(track).map_err(binding_error)?;
        let options: EnrichOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let base = self.client.config();
        let country = options.country.unwrap_or_else(|| base.country.clone());
        let providers = options
            .providers
            .unwrap_or_else(|| base.effective_providers());
        let enriched = self
            .client
            .enrich_track_with_providers(track, &country, &providers)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(enriched).map_err(binding_error)
    }

    #[napi]
    pub fn deduplicate(&self, items: Value) -> napi::Result<Value> {
        let items: Vec<Item> = serde_json::from_value(items).map_err(binding_error)?;
        serde_json::to_value(tracksy::deduplicate(items)).map_err(binding_error)
    }

    #[napi]
    pub fn lyrics_providers(&self) -> napi::Result<Value> {
        serde_json::to_value(tracksy::lyrics::ALL_PROVIDERS).map_err(binding_error)
    }

    #[napi]
    pub async fn lyrics(&self, input: Value, options: Option<Value>) -> napi::Result<Value> {
        let input: LyricsInput = serde_json::from_value(input).map_err(binding_error)?;
        let options: LyricsOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let query = input.into_query();
        let lyrics = self
            .client
            .try_lyrics(&query, options.providers.as_deref())
            .await
            .map_err(binding_error)?;
        serde_json::to_value(lyrics).map_err(binding_error)
    }
}
