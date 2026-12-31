mod display;
mod download;
mod search;

use clap::{Parser, ValueEnum};
pub use display::{Color, DisplayArgs};
pub use download::DownloadArgs;
pub use search::SearchArgs;
use std::path::PathBuf;

#[derive(clap::Subcommand)]
pub enum Command {
    /// Manage persistent per-user settings
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Update tracksy to the latest GitHub Release
    Update {
        /// Check for updates without installing
        #[arg(long)]
        check: bool,
        /// Reinstall the latest release even if already up to date
        #[arg(long)]
        force: bool,
    },
}

#[derive(clap::Subcommand)]
pub enum ConfigAction {
    /// Create a starter file without overwriting existing settings
    #[command(visible_alias = "setup")]
    Init {
        /// Prefer Spicy Lyrics for display and saving, then use the six default providers
        #[arg(long)]
        spicy_lyrics: bool,
    },
    /// Print the settings file location
    Path,
    /// Print the saved settings
    Show,
    /// Validate settings and report developer key availability
    Check,
    /// Set a dotted key to a string or JSON value
    Set { key: String, value: String },
    /// Remove a setting and restore the default
    Unset { key: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    Track,
    Album,
    Ep,
    Artist,
}

#[derive(Parser)]
#[command(
    version,
    subcommand_negates_reqs = true,
    about = "Find music, collect source links, and download recordings.",
    after_help = "Examples:\n  tracksy \"aszka szetvagyok\"\n  tracksy \"ászka panaxia\" --type album\n  tracksy \"ászka\" --type artist\n  tracksy https://open.spotify.com/album/ID --dry-run\n  tracksy \"ászka kinect\" --format mp3 --bitrate 320"
)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Command>,
    /// Music query or a Spotify, Deezer, YouTube Music, SoundCloud, or Apple Music link
    #[arg(required = true, num_args = 1..)]
    pub input: Vec<String>,
    /// Query type. Album and EP links expand into their tracks
    #[arg(long = "type", value_enum, default_value = "track")]
    pub mode: Mode,
    /// Artist to add to a song or album query
    #[arg(long)]
    pub artist: Option<String>,
    /// JSON configuration file with downloader profiles and defaults
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,
    /// Concurrent track downloads (defaults to available CPUs, capped at 8)
    #[arg(short = 'j', long, value_parser = clap::value_parser!(u8).range(1..=16))]
    pub jobs: Option<u8>,
    /// Limit artist or collection expansion to this many tracks
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub max_tracks: Option<u32>,
    /// Choose a ranked search result, starting at 1
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub pick: u32,
    /// Preview the queue and output paths without downloading
    #[arg(long)]
    pub dry_run: bool,
    #[command(flatten, next_help_heading = "Search")]
    pub search: SearchArgs,
    #[command(flatten, next_help_heading = "Downloads and naming")]
    pub download: DownloadArgs,
    #[command(flatten, next_help_heading = "Display")]
    pub display: DisplayArgs,
}
