#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("invalid download options: {0}")]
    InvalidOptions(String),
    #[error("no registered downloader supports the requested source, format, and quality")]
    NoCompatibleSource,
    #[error("downloader ID is already registered: {0}")]
    DuplicateProvider(String),
    #[error("download provider registry lock failed")]
    RegistryLock,
    #[error("download exceeded its time budget")]
    Timeout,
    #[error("downloader process failed: {0}")]
    Process(String),
    #[error(
        "downloader did not produce exactly one nonempty audio file in the requested container"
    )]
    NoOutput,
    #[error("filesystem or executable error: {0}")]
    Io(#[from] std::io::Error),
}
