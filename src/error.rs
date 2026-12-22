#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not resolve music: {0}")]
    Resolve(String),
    #[error("metadata search is unavailable for {0:?}")]
    UnsupportedProvider(crate::Provider),
    #[error("search timeout must be greater than zero")]
    InvalidTimeout,
    #[error("provider exceeded the search time budget")]
    SearchTimeout,
    #[error(
        "query must contain 1-500 characters, limit must be 1-50, and country must be two ASCII letters"
    )]
    InvalidSearch,
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("provider returned an error or an unexpected response schema")]
    InvalidResponse,
    #[error("Spotify anonymous client does not support album search")]
    UnsupportedSearch,
    #[error("Spotify request failed: {0}")]
    Spotify(#[from] spotify_anon::Error),
}
