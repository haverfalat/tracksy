use crate::downloaders::DownloadProgress;
use tokio::sync::mpsc::UnboundedSender;

pub(super) fn handle(
    line: &str,
    progress: Option<&UnboundedSender<DownloadProgress>>,
    details: &mut String,
) {
    if let Some(json) = line.strip_prefix("tracksy-progress:")
        && let Ok(value) = serde_json::from_str::<serde_json::Value>(json)
    {
        if let Some(sender) = progress {
            let _ = sender.send(DownloadProgress::Transfer {
                downloaded: value["downloaded_bytes"].as_u64().unwrap_or(0),
                total: value["total_bytes"]
                    .as_u64()
                    .or_else(|| value["total_bytes_estimate"].as_u64()),
                speed: value["speed"].as_f64(),
            });
        }
        return;
    }
    details.push_str(line);
    details.push('\n');
    if details.len() > 8192 {
        let start = details
            .char_indices()
            .find(|(i, _)| *i >= details.len() - 8192)
            .map(|(i, _)| i)
            .unwrap_or(0);
        details.drain(..start);
    }
    if let Some(sender) = progress {
        let _ = sender.send(DownloadProgress::Message {
            message: line.to_owned(),
        });
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/download_progress.rs"]
mod tests;
