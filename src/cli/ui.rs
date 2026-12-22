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
        if hidden {
            bars.set_draw_target(ProgressDrawTarget::hidden());
        }
        Self {
            bars,
            hidden,
            verbose: args.verbose,
        }
    }

    pub fn phase(&self, label: impl Into<String>) -> ProgressBar {
        let bar = self.bars.add(ProgressBar::new_spinner());
        bar.set_style(spinner());
        bar.set_message(clean(&label.into()));
        bar.enable_steady_tick(Duration::from_millis(100));
        bar
    }

    pub fn say(&self, label: &str, message: impl AsRef<str>) {
        if !self.hidden {
            let _ = self.bars.println(format!(
                "{} {}",
                console::style(label).cyan().bold(),
                clean(message.as_ref())
            ));
        }
    }

    pub fn saved(&self, message: impl AsRef<str>) {
        if !self.hidden {
            let _ = self.bars.println(format!(
                "{} {}",
                console::style("SAVED ").green().bold(),
                clean(message.as_ref())
            ));
        }
    }

    pub fn exists(&self, message: impl AsRef<str>) {
        if !self.hidden {
            let _ = self.bars.println(format!(
                "{} {}",
                console::style("EXISTS").yellow().bold(),
                clean(message.as_ref())
            ));
        }
    }

    pub fn error(&self, message: &str) {
        if !self.hidden {
            let message = if self.verbose {
                clean(message)
            } else {
                clean(message).chars().take(160).collect()
            };
            let _ = self.bars.println(format!(
                "{} {message}",
                console::style("FAILED").red().bold()
            ));
        }
    }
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

pub fn spinner() -> ProgressStyle {
    ProgressStyle::with_template("{spinner:.cyan} {prefix:.bold} {msg}")
        .expect("valid spinner template")
        .tick_strings(&["-", "\\", "|", "/"])
}

pub fn transfer() -> ProgressStyle {
    ProgressStyle::with_template("{prefix:.bold} [{bar:20.cyan/blue}] {percent:>3}% {msg}")
        .expect("valid transfer template")
        .progress_chars("=>-")
}

pub fn overall() -> ProgressStyle {
    ProgressStyle::with_template("[{pos}/{len}] [{bar:24.green/dim}] {msg}")
        .expect("valid overall template")
        .progress_chars("=>-")
}
