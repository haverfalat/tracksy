use super::ui::{self, Ui};
use indicatif::{HumanBytes, ProgressBar};
use std::collections::HashMap;
use std::path::Path;
use tokio::sync::mpsc::UnboundedReceiver;
use tracksy::downloaders::DownloadProgress;
use tracksy::pipeline::CollectionProgress;

pub async fn render(ui: Ui, root: std::path::PathBuf, mut events: UnboundedReceiver<CollectionProgress>) {
    let mut bars: HashMap<usize, ProgressBar> = HashMap::new();
    let mut overall: Option<ProgressBar> = None;
    let (mut saved_count, mut exists_count, mut failed_count) = (0usize, 0usize, 0usize);
    let abs_root = std::fs::canonicalize(&root).unwrap_or(root);

    while let Some(event) = events.recv().await {
        match event {
            CollectionProgress::TrackStarted {
                index,
                total,
                title,
            } => {
                if total > 1 && overall.is_none() {
                    let bar = ui.bars.add(ProgressBar::new(total as u64));
                    bar.set_style(ui::overall());
                    bar.set_message(counts(saved_count, exists_count, failed_count));
                    overall = Some(bar);
                }
                let bar = ui.phase("preparing");
                bar.set_prefix(truncate(&ui::clean(&title), 24));
                bars.insert(index, bar);
            }
            CollectionProgress::Download { index, event, .. } => {
                if let Some(bar) = bars.get(&index) {
                    download(bar, event);
                }
            }
            CollectionProgress::TrackFinished {
                title,
                saved,
                error,
                index,
                ..
            } => {
                if let Some(bar) = bars.remove(&index) {
                    bar.finish_and_clear();
                }
                if !saved.is_empty() {
                    saved_count += 1;
                    for path in saved {
                        let label = display_path(&path, &abs_root, ui.verbose);
                        ui.saved(label);
                    }
                }
                if let Some(error) = error {
                    if ui::is_already_exists(&error) {
                        exists_count += 1;
                        if ui.verbose {
                            ui.exists(format!("{title} - {error}"));
                        } else {
                            ui.exists(&title);
                        }
                    } else {
                        failed_count += 1;
                        ui.error(&format!("{title} - {error}"));
                    }
                }
                if let Some(bar) = &overall {
                    bar.inc(1);
                    bar.set_message(counts(saved_count, exists_count, failed_count));
                }
            }
        }
    }
    for (_, bar) in bars {
        bar.finish_and_clear();
    }
    if let Some(bar) = overall {
        bar.finish_and_clear();
    }
}

fn counts(saved: usize, exists: usize, failed: usize) -> String {
    let mut parts = vec![format!("{saved} saved")];
    if exists > 0 {
        parts.push(format!("{exists} exists"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    parts.join(" · ")
}

fn truncate(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        value.to_owned()
    } else {
        let mut s: String = value.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

fn display_path(path: &Path, root: &Path, verbose: bool) -> String {
    if verbose {
        return path.display().to_string();
    }
    path.strip_prefix(root)
        .map(|rel| rel.display().to_string())
        .unwrap_or_else(|_| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string())
        })
}

fn download(bar: &ProgressBar, event: DownloadProgress) {
    match event {
        DownloadProgress::Attempt { source, .. } => {
            bar.reset();
            bar.set_style(ui::spinner());
            bar.set_message(format!("{:?}", source.provider).to_lowercase());
        }
        DownloadProgress::Transfer {
            downloaded,
            total,
            speed,
        } => {
            if let Some(total) = total.filter(|total| *total > 0) {
                bar.set_style(ui::transfer());
                bar.set_length(total);
            }
            bar.set_position(downloaded);
            let speed = speed
                .filter(|speed| speed.is_finite() && *speed >= 0.0)
                .map(|speed| format!("{}/s", HumanBytes(speed as u64)))
                .unwrap_or_default();
            bar.set_message(speed);
        }
        DownloadProgress::Message { message } => {
            if message.contains("[ExtractAudio]")
                || message.contains("[Metadata]")
                || message.contains("[EmbedThumbnail]")
            {
                bar.set_style(ui::spinner());
                bar.set_message("processing");
            }
        }
    }
}
