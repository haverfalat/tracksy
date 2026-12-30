mod collection;
mod file_metadata;
mod files;
mod layout;
mod naming;
pub use layout::OutputPlan;
mod query;
mod selection;
mod tags;

pub use collection::{
    CollectionJob, CollectionOptions, CollectionProgress, CollectionSummary, download_collection,
};
pub use files::save_lyrics_only;
pub use naming::{DEFAULT_COLLECTION, DEFAULT_SINGLE, Naming, validate};
pub use query::{QueryMode, ResolveRequest, resolve_query};

use crate::resolve::Resolved;
use crate::{Error, Item, Tracksy};

#[derive(Debug, Clone, Default)]
pub struct RunRequest {
    pub resolve: ResolveRequest,
    pub options: CollectionOptions,
}

#[derive(Debug, serde::Serialize)]
pub struct RunResult {
    pub resolved: Resolved,
    pub summary: CollectionSummary,
}

impl Tracksy {
    pub async fn resolve_query(&self, request: &ResolveRequest) -> Result<Resolved, Error> {
        resolve_query(self, request).await
    }

    pub async fn download_collection(
        &self,
        tracks: Vec<Item>,
        collection: bool,
        options: &CollectionOptions,
    ) -> CollectionSummary {
        download_collection(self, tracks, collection, options).await
    }

    pub async fn download_resolved(
        &self,
        resolved: &Resolved,
        options: &CollectionOptions,
    ) -> CollectionSummary {
        let plans = options.naming.plan(resolved);
        collection::download_planned(self, resolved.tracks.clone(), plans, options).await
    }

    pub async fn run(&self, request: &RunRequest) -> Result<RunResult, Error> {
        let resolved = self.resolve_query(&request.resolve).await?;
        if resolved.tracks.is_empty() {
            return Err(Error::Resolve(
                "the provider returned no tracks for this input".into(),
            ));
        }
        let summary = self.download_resolved(&resolved, &request.options).await;
        Ok(RunResult { resolved, summary })
    }
}
