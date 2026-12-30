mod files;

use super::{DownloadError, DownloadOptions, DownloadProvider, DownloadResult};
use crate::Source;
use std::time::Duration;

pub(super) async fn download(
    provider: &dyn DownloadProvider,
    source: &Source,
    options: &DownloadOptions,
    deadline: tokio::time::Instant,
) -> Result<DownloadResult, DownloadError> {
    let downloader = provider.info().id;
    if let Some(progress) = &options.progress {
        let _ = progress.send(super::DownloadProgress::Attempt {
            downloader: downloader.clone(),
            source: source.clone(),
        });
    }
    let (staging, root, relative_files) = tokio::time::timeout_at(deadline, async {
        tokio::fs::create_dir_all(&options.directory).await?;
        let root = tokio::fs::canonicalize(&options.directory).await?;
        let staging = tempfile::Builder::new()
            .prefix(".tracksy-")
            .tempdir_in(&root)?;
        provider.download(source, options, staging.path()).await?;
        let files = files::completed(staging.path(), options.format).await?;
        Ok::<_, DownloadError>((staging, root, files))
    })
    .await
    .map_err(|_| DownloadError::Timeout)??;
    let name = staging
        .path()
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(DownloadError::NoOutput)?
        .trim_start_matches('.');
    let destination = root.join(name);
    if tokio::fs::try_exists(&destination).await? {
        return Err(DownloadError::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "download directory already exists",
        )));
    }
    // Commit without an await so cancellation cannot interrupt publication.
    std::fs::rename(staging.path(), &destination)?;
    let files = relative_files
        .into_iter()
        .map(|mut file| {
            file.path = destination.join(file.path);
            file
        })
        .collect();
    Ok(DownloadResult {
        downloader,
        source: source.clone(),
        files,
    })
}

pub(super) fn deadline(options: &DownloadOptions) -> tokio::time::Instant {
    tokio::time::Instant::now() + Duration::from_millis(u64::from(options.timeout_ms))
}
