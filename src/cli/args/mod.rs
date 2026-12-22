mod display;
mod download;
mod search;

use clap::{Parser, ValueEnum};
pub use display::{Color, DisplayArgs};
pub use download::DownloadArgs;
pub use search::SearchArgs;
use std::path::PathBuf;

fn default_jobs() -> u8 {
    std::thread::available_parallelism()
        .map(|count| count.get().clamp(1, 8) as u8)
        .unwrap_or(4)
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
    about = "Find music, collect source links, and download recordings.",
    after_help = "Examples:\n  tracksy \"aszka szetvagyok\"\n  tracksy \"ászka panaxia\" --type album\n  tracksy \"ászka\" --type artist\n  tracksy https://open.spotify.com/album/ID --dry-run\n  tracksy \"ászka kinect\" --format mp3 --bitrate 320"
)]
pub struct Args {
    /// Song query or a Spotify, Deezer, YouTube, or SoundCloud link
    #[arg(required = true, num_args = 1..)]
    pub input: Vec<String>,
    /// Query type. Album and EP links expand into their tracks
    #[arg(long = "type", value_enum, default_value = "track")]
    pub mode: Mode,
    /// Artist to add to a song or album query
    #[arg(long)]
    pub artist: Option<String>,
    /// JSON configuration file with downloader profiles and defaults
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// Concurrent track downloads (defaults to available CPUs, capped at 8)
    #[arg(short = 'j', long, default_value_t = default_jobs(), value_parser = clap::value_parser!(u8).range(1..=16))]
    pub jobs: u8,
    /// Limit artist or collection expansion to this many tracks
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub max_tracks: Option<u32>,
    /// Choose a ranked search result, starting at 1
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub pick: u32,
    /// Resolve and display the queue without downloading
    #[arg(long)]
    pub dry_run: bool,
    #[command(flatten)]
    pub search: SearchArgs,
    #[command(flatten)]
    pub download: DownloadArgs,
    #[command(flatten)]
    pub display: DisplayArgs,
}
