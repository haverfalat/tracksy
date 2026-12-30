use super::ui::{self, Ui};
use console::{measure_text_width, style, truncate_str};
use indicatif::{HumanBytes, ProgressBar, ProgressStyle};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::UnboundedReceiver;
use tracksy::downloaders::DownloadProgress;
use tracksy::pipeline::CollectionProgress;

#[derive(Default)]
struct Queue {
    active: BTreeMap<usize, Row>,
    total: usize,
    saved: usize,
    skipped: usize,
    failed: usize,
}

struct Row {
    title: String,
    source: &'static str,
    status: String,
    speed: String,
    percent: Option<u8>,
}

impl Row {
    fn new(title: &str) -> Self {
        Self {
            title: ui::clean(title),
            source: "",
            status: "Preparing".into(),
            speed: String::new(),
            percent: None,
        }
    }

    fn update(&mut self, event: DownloadProgress) {
        match event {
            DownloadProgress::Attempt { source, .. } => {
                self.source = ui::provider(source.provider);
                self.status = "Connecting".into();
                self.speed.clear();
                self.percent = None;
            }
            DownloadProgress::Transfer {
                downloaded,
                total,
                speed,
            } => {
                self.percent = total
                    .filter(|&n| n > 0)
                    .map(|n| (downloaded as u128 * 100 / n as u128).min(100) as u8);
                self.status = match self.percent {
                    Some(n) => format!("{n}%"),
                    None => HumanBytes(downloaded).to_string(),
                };
                self.speed = speed
                    .filter(|s| s.is_finite() && *s > 0.0)
                    .map(|s| format!("{}/s", HumanBytes(s as u64)))
                    .unwrap_or_default();
            }
            DownloadProgress::Message { message } => {
                if message.starts_with("Comparing ") {
                    self.status = "Comparing".into();
                } else if message == "Waiting to retry transfer" {
                    self.status = "Retry soon".into();
                    self.speed.clear();
                    self.percent = None;
                } else if [
                    "[ExtractAudio]",
                    "[Metadata]",
                    "[EmbedThumbnail]",
                    "[Merger]",
                ]
                .iter()
                .any(|tag| message.contains(tag))
                {
                    self.status = "Processing".into();
                    self.speed.clear();
                    self.percent = None;
                }
            }
        }
    }

    fn line(&self, index: usize, width: usize) -> String {
        let prefix = format!("  {index:02}  ");
        let mut tail = format!("{:>11}", self.status);
        if width >= 96 {
            let bar = match self.percent {
                Some(percent) => {
                    let n = usize::from(percent) * 12 / 100;
                    format!("[{}{}]", "=".repeat(n), "-".repeat(12 - n))
                }
                None => String::new(),
            };
            tail = format!("{bar:14}{tail}");
        }
        if width >= 52 {
            tail = format!("{:<13} {tail}", self.source);
        }
        if width >= 72 {
            tail.push_str(&format!("  {:>14}", self.speed));
        }
        let room = width.saturating_sub(prefix.len() + tail.len() + 2);
        let title = clip(&self.title, room);
        let padding = room.saturating_sub(measure_text_width(&title));
        clip(
            &format!(
                "{}{}{:padding$}  {}",
                style(prefix).for_stderr().dim(),
                title,
                "",
                style(tail).for_stderr().cyan()
            ),
            width,
        )
    }
}

fn clip(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    truncate_str(text, width, "\u{2026}").into_owned()
}

pub fn counts(saved: usize, skipped: usize, failed: usize) -> String {
    let mut parts = vec![format!("{saved} saved")];
    if skipped > 0 {
        parts.push(format!("{skipped} skipped"));
    }
    if failed > 0 {
        parts.push(format!("{failed} failed"));
    }
    parts.join("  |  ")
}

impl Queue {
    fn frame(&self, width: usize, height: usize, elapsed: Duration) -> String {
        let done = self.saved + self.failed + self.skipped;
        let progress = format!("{done}/{}", self.total);
        let time = format!(
            "{:02}:{:02}",
            elapsed.as_secs() / 60,
            elapsed.as_secs() % 60
        );
        let stats = counts(self.saved, self.skipped, self.failed);
        let room =
            width.saturating_sub(measure_text_width(&stats) + progress.len() + time.len() + 10);
        let meter = if room >= 8 {
            let size = room.min(26);
            let filled = size * done / self.total.max(1);
            format!(
                "  [{}{}]",
                style("=".repeat(filled)).for_stderr().green(),
                style("-".repeat(size - filled)).for_stderr().dim()
            )
        } else {
            String::new()
        };
        let mut lines = vec![clip(
            &format!(
                "  {}{meter}  {stats}  {time}",
                style(progress).for_stderr().bold()
            ),
            width,
        )];
        let limit = height.saturating_sub(4).clamp(1, 8);
        for (&index, row) in self.active.iter().take(limit) {
            lines.push(row.line(index, width));
        }
        if self.active.len() > limit {
            lines.push(clip(
                &format!("      + {} more active", self.active.len() - limit),
                width,
            ));
        }
        lines.join("\n")
    }
}

pub async fn render(
    ui: Ui,
    root: std::path::PathBuf,
    mut events: UnboundedReceiver<CollectionProgress>,
) {
    let mut queue = Queue::default();
    let live = !ui.bars.is_hidden();
    let mut attempts = BTreeMap::<usize, Vec<&str>>::new();
    let panel = ui.bars.add(ProgressBar::new_spinner());
    panel.set_style(ProgressStyle::with_template("{msg}").expect("valid panel template"));
    let start = Instant::now();
    let mut refresh = tokio::time::interval(Duration::from_millis(125));
    refresh.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let term = console::Term::stderr();
    let mut abs_root = std::fs::canonicalize(&root).ok();
    loop {
        let event = tokio::select! {
            event = events.recv() => match event {
                Some(event) => event,
                None => break,
            },
            _ = refresh.tick(), if live && queue.total > 0 => {
                let (height, width) = term.size();
                panel.set_message(queue.frame(
                    usize::from(width).saturating_sub(1),
                    height.into(),
                    start.elapsed(),
                ));
                continue;
            }
        };
        match event {
            CollectionProgress::TrackStarted {
                index,
                total,
                title,
            } => {
                queue.total = total;
                if live {
                    queue.active.insert(index, Row::new(&title));
                }
            }
            CollectionProgress::Download { index, event, .. } => {
                if let DownloadProgress::Attempt { source, downloader } = &event {
                    let history = attempts.entry(index).or_default();
                    history.push(ui::provider(source.provider));
                    let attempt = history.len();
                    if attempt > 1 || ui.verbose {
                        let label = if attempt > 1 { "RETRY" } else { "TRY" };
                        ui.say(
                            label,
                            format!(
                                "{index:02}  {} via {downloader}  (attempt {attempt})",
                                ui::provider(source.provider)
                            ),
                        );
                    }
                }
                if let Some(row) = queue.active.get_mut(&index) {
                    row.update(event);
                }
            }
            CollectionProgress::TrackFinished {
                index,
                title,
                saved,
                error,
                ..
            } => {
                queue.active.remove(&index);
                let history = attempts.remove(&index).unwrap_or_default();
                if let Some(error) = error {
                    if ui::is_already_exists(&error) {
                        queue.skipped += 1;
                        let detail = if ui.verbose { error } else { title };
                        ui.say("SKIPPED", format!("{index:02}  {detail}"));
                    } else {
                        queue.failed += 1;
                        ui.failure(index, &title, &error, &history);
                    }
                } else if !saved.is_empty() {
                    queue.saved += 1;
                    let root = abs_root.get_or_insert_with(|| {
                        std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone())
                    });
                    for path in saved {
                        let label = display_path(&path, root, ui.verbose);
                        ui.say("SAVED", format!("{index:02}  {label}"));
                    }
                }
            }
        }
    }
    panel.finish_and_clear();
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_fits_narrow_and_wide_terminals() {
        let mut queue = Queue {
            total: 27,
            saved: 6,
            failed: 1,
            ..Default::default()
        };
        for index in 8..18 {
            let mut row = Row::new(&"\u{79d8} 33 long title ".repeat(10));
            row.source = "YouTube Music";
            row.update(DownloadProgress::Transfer {
                downloaded: 50,
                total: Some(100),
                speed: Some(8192.0),
            });
            queue.active.insert(index, row);
        }
        for width in [12, 32, 51, 60, 79, 120] {
            let frame = queue.frame(width, 10, Duration::from_secs(65));
            assert!(
                frame.lines().all(|line| measure_text_width(line) <= width),
                "{frame}"
            );
            assert!(frame.contains("7/27"));
            if width >= 60 {
                assert!(frame.contains("YouTube Music") && frame.contains("50%"));
            }
            if width >= 32 {
                assert!(frame.contains("4 more active"));
            }
        }
    }
}
