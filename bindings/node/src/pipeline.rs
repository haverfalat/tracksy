use crate::{Tracksy, binding_error};
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi::tokio;
use napi_derive::napi;
use serde_json::Value;
use tokio::task::JoinHandle;
use tracksy::Item;
use tracksy::config::{CollectionOverrides, ResolveOptions, RunOptions};
use tracksy::pipeline::{CollectionProgress, QueryMode};

fn progress_task(
    progress: Option<ThreadsafeFunction<Value>>,
    mut receiver: tokio::sync::mpsc::UnboundedReceiver<CollectionProgress>,
) -> Option<JoinHandle<()>> {
    let progress = progress?;
    Some(tokio::spawn(async move {
        while let Some(event) = receiver.recv().await {
            if let Ok(value) = serde_json::to_value(&event) {
                let _ = progress.call(Ok(value), ThreadsafeFunctionCallMode::NonBlocking);
            }
        }
    }))
}

#[napi]
impl Tracksy {
    #[napi]
    pub async fn resolve(&self, input: String, options: Option<Value>) -> napi::Result<Value> {
        let options: ResolveOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let request = options.apply(&input, self.client.config());
        let result = self
            .client
            .resolve_query(&request)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn resolve_artist(
        &self,
        artist: String,
        options: Option<Value>,
    ) -> napi::Result<Value> {
        let options: ResolveOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let mut request = options.apply(&artist, self.client.config());
        request.mode = QueryMode::Artist;
        let result = self
            .client
            .resolve_query(&request)
            .await
            .map_err(binding_error)?;
        serde_json::to_value(result).map_err(binding_error)
    }

    #[napi]
    pub async fn download_collection(
        &self,
        tracks: Value,
        collection: bool,
        options: Option<Value>,
        progress: Option<ThreadsafeFunction<Value>>,
    ) -> napi::Result<Value> {
        let tracks: Vec<Item> = serde_json::from_value(tracks).map_err(binding_error)?;
        let overrides: CollectionOverrides =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let mut options = overrides.apply(self.client.config());
        let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
        options.progress = Some(sender);
        let task = progress_task(progress, receiver);
        let summary = self
            .client
            .download_collection(tracks, collection, &options)
            .await;
        drop(options);
        if let Some(task) = task {
            let _ = task.await;
        }
        serde_json::to_value(summary).map_err(binding_error)
    }

    #[napi]
    pub async fn run(
        &self,
        input: String,
        options: Option<Value>,
        progress: Option<ThreadsafeFunction<Value>>,
    ) -> napi::Result<Value> {
        let options: RunOptions =
            serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
                .map_err(binding_error)?;
        let mut request = options.apply(&input, self.client.config());
        let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
        request.options.progress = Some(sender);
        let task = progress_task(progress, receiver);
        let result = self.client.run(&request).await;
        drop(request);
        if let Some(task) = task {
            let _ = task.await;
        }
        serde_json::to_value(result.map_err(binding_error)?).map_err(binding_error)
    }
}
