mod client;
pub mod config;
mod dedup;
pub mod downloaders;
mod error;
pub mod lyrics;
mod metadata;
mod models;
pub mod pipeline;
pub mod resolve;
mod search;

pub use client::Tracksy;
pub use config::ClientConfig;
pub use dedup::deduplicate;
pub use error::Error;
pub use models::{Item, Kind, Provider, ProviderFailure, SearchResult, Source, SourcePlatform};

pub use metadata::SUPPORTED as METADATA_PROVIDERS;
