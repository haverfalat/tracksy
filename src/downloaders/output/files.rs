use super::super::{AudioFormat, DownloadError, DownloadedFile};
use std::path::Path;

pub(super) async fn completed(
    root: &Path,
    format: AudioFormat,
) -> Result<Vec<DownloadedFile>, DownloadError> {
    let mut directories = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = directories.pop() {
        let mut entries = tokio::fs::read_dir(directory).await?;
        while let Some(entry) = entries.next_entry().await? {
            let kind = entry.file_type().await?;
            if kind.is_symlink() {
                return Err(DownloadError::InvalidOptions(
                    "download output contains a symbolic link".into(),
                ));
            }
            if kind.is_dir() {
                directories.push(entry.path());
                continue;
            }
            let path = entry.path();
            let extension = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if !["mp3", "flac", "m4a", "opus", "wav", "aac", "ogg", "alac"]
                .contains(&extension.as_str())
            {
                continue;
            }
            let bytes = entry.metadata().await?.len();
            if bytes > 0 {
                let expected = match format {
                    AudioFormat::Original => extension.as_str(),
                    AudioFormat::Vorbis => "ogg",
                    AudioFormat::Alac => "m4a",
                    other => other.argument(),
                };
                if extension != expected {
                    return Err(DownloadError::NoOutput);
                }
                files.push(DownloadedFile {
                    path: path
                        .strip_prefix(root)
                        .map_err(|_| DownloadError::NoOutput)?
                        .to_owned(),
                    extension,
                    bytes,
                });
            }
        }
    }
    if files.len() != 1 {
        return Err(DownloadError::NoOutput);
    }
    Ok(files)
}
