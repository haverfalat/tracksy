use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct DownloadArgs {
    /// Parent download directory
    #[arg(short, long)]
    pub output: Option<PathBuf>,
    /// Output encoding or original audio
    #[arg(short, long, value_parser = ["original", "mp3", "flac", "m4a", "opus", "wav", "aac", "vorbis", "alac"])]
    pub format: Option<String>,
    /// Input audio quality selection
    #[arg(long, value_parser = ["best", "worst"])]
    pub quality: Option<String>,
    /// Lossy encoding rate in kbps, for example 320 with --format mp3
    #[arg(long, value_parser = clap::value_parser!(u32).range(8..=1536))]
    pub bitrate: Option<u32>,
    /// Restrict downloads to a configured downloader ID
    #[arg(long)]
    pub downloader: Option<String>,
    /// Restrict downloads to one or more source platforms in priority order (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub source: Option<Vec<String>>,
    /// Total download-attempt budget in seconds per track
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=86400))]
    pub timeout: Option<u32>,
    /// Path to the yt-dlp executable
    #[arg(long)]
    pub yt_dlp: Option<PathBuf>,
    /// Path to the lucida executable
    #[arg(long)]
    pub lucida: Option<PathBuf>,
    /// Stop trying alternate download routes after a failure
    #[arg(long)]
    pub no_fallback: bool,
    /// Use only links provided by the input, without searching for alternatives
    #[arg(long)]
    pub no_enrich: bool,
    /// Path template for single tracks (for example "{artist} - {title}")
    #[arg(long)]
    pub single_template: Option<String>,
    /// Path template for albums and EPs with more than one track (for example "{album_artist}/{album}/{track:02} {title}")
    #[arg(long)]
    pub collection_template: Option<String>,
    /// Disable automatic lyrics embedding into downloaded audio files
    #[arg(long)]
    pub no_lyrics: bool,
    /// Save a sidecar .lrc (or .txt) lyrics file next to each downloaded audio file
    #[arg(long)]
    pub lrc: bool,
    /// Fetch lyrics only (without downloading audio)
    #[arg(long)]
    pub lyrics_only: bool,
    /// Lyrics providers in priority order, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub lyrics_providers: Option<Vec<String>>,
}
