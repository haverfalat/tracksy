use super::args::{Color, DisplayArgs};
use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};
use std::time::Duration;

#[derive(Clone)]
pub struct Ui {
    pub bars: MultiProgress,
    pub hidden: bool,
    pub verbose: bool,
}

impl Ui {
    pub fn new(args: &DisplayArgs) -> Self {
        let color = match args.color {
            Color::Always => Some(true),
            Color::Never => Some(false),
            Color::Auto => None,
        };
        if let Some(color) = color {
            console::set_colors_enabled(color);
            console::set_colors_enabled_stderr(color);
        }
        if args.json {
            console::set_colors_enabled(false);
            console::set_colors_enabled_stderr(false);
        }
        let hidden = args.quiet || args.json;
        let bars = MultiProgress::new();
        if hidden || args.no_progress {
            bars.set_draw_target(ProgressDrawTarget::hidden());
        }
        Self {
            bars,
            hidden,
            verbose: args.verbose,
        }
    }

    pub fn phase(&self, label: &str) -> ProgressBar {
        let bar = self.bars.add(ProgressBar::new_spinner());
        bar.set_style(spinner());
        bar.set_message(clean(label));
        bar.enable_steady_tick(Duration::from_millis(100));
        bar
    }

    pub fn say(&self, label: &str, message: impl AsRef<str>) {
        if self.hidden {
            return;
        }
        let tag = console::style(format!("{label:>8}")).for_stderr().bold();
        let tag = match label {
            "SAVED" | "DONE" => tag.green(),
            "FAILED" | "ERROR" | "SUMMARY" => tag.red(),
            "MISSING" | "SKIPPED" | "PARTIAL" | "RETRY" => tag.yellow(),
            "PATH" | "SOURCE" | "OUTPUT" | "DETAIL" => tag.dim(),
            _ => tag.cyan(),
        };
        let line = format!("{tag}  {}", clean(message.as_ref()));
        if self.bars.is_hidden() {
            eprintln!("{line}");
        } else {
            let _ = self.bars.println(line);
        }
    }

    pub fn failure(&self, index: usize, title: &str, error: &str, attempts: &[&str]) {
        let routes = match attempts {
            [] => String::new(),
            [one] => format!("  |  {one}  |  1 attempt"),
            many => format!("  |  {}  |  {} attempts", many.join(" -> "), many.len()),
        };
        self.say("FAILED", format!("{index:02}  {title}{routes}"));
        if self.verbose {
            for line in error.lines().filter(|s| !s.trim().is_empty()) {
                self.say("DETAIL", line);
            }
        } else {
            self.say("ERROR", reason(error));
        }
    }
}

fn reason(error: &str) -> String {
    let log = console::strip_ansi_codes(error);
    let lines = log.lines().map(str::trim).filter(|line| !line.is_empty());
    let cause = lines
        .clone()
        .rev()
        .find_map(|line| {
            line.split_once("ERROR:")
                .map(|(_, reason)| reason.trim())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| lines.last())
        .unwrap_or("No error details available");
    clean(cause)
}

pub fn clean(value: &str) -> String {
    console::strip_ansi_codes(value)
        .chars()
        .filter(|c| !c.is_control())
        .collect()
}

pub fn is_already_exists(error: &str) -> bool {
    error.contains("destination already exists")
}

pub fn provider(source: tracksy::SourcePlatform) -> &'static str {
    use tracksy::SourcePlatform::*;
    match source {
        YoutubeMusic => "YouTube Music",
        Soundcloud => "SoundCloud",
        Itunes => "iTunes",
        Spotify => "Spotify",
        Musicbrainz => "MusicBrainz",
        Deezer => "Deezer",
        AmazonMusic => "Amazon Music",
        Qobuz => "Qobuz",
        Tidal => "Tidal",
        Yandex => "Yandex",
        Grilledcheese => "Grilledcheese",
    }
}

fn spinner() -> ProgressStyle {
    ProgressStyle::with_template("  {spinner:.cyan}  {msg}")
        .expect("valid spinner template")
        .tick_strings(&["-", "\\", "|", "/"])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_shows_cause_after_long_setup_log() {
        let log = format!(
            "{}\nERROR: [youtube] unavailable\nmore details",
            "setup".repeat(90)
        );
        assert_eq!(reason(&log), "[youtube] unavailable");
        assert_eq!(reason("first\nlast"), "last");
        assert_eq!(reason(""), "No error details available");
    }
}
