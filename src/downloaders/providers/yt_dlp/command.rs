use crate::Source;
use crate::downloaders::{AudioFormat, AudioQuality, DownloadOptions, YtDlpConfig};
use std::path::Path;
use tokio::process::Command;

pub(super) fn build(
    config: &YtDlpConfig,
    source: &Source,
    options: &DownloadOptions,
    staging: &Path,
) -> Command {
    let mut command = base(config, options);
    command
        .args([
            "--progress",
            "--newline",
            "--no-overwrites",
            "--extract-audio",
        ])
        .arg("--paths")
        .arg(staging)
        .arg("--output")
        .arg("%(title)s [%(id)s].%(ext)s")
        .arg("--audio-format")
        .arg(options.format.argument())
        .arg("--retries")
        .arg(config.retries.to_string())
        .arg("--concurrent-fragments")
        .arg("4");
    command
        .arg("--progress-template")
        .arg("download:tracksy-progress:%(progress)j");
    if let Some(bitrate) = options.bitrate_kbps {
        command.arg("--audio-quality").arg(format!("{bitrate}K"));
    } else if options.quality == AudioQuality::Best {
        match options.format {
            AudioFormat::Mp3 => {
                command.arg("--audio-quality").arg("320K");
            }
            AudioFormat::M4a | AudioFormat::Aac | AudioFormat::Opus | AudioFormat::Vorbis => {
                command.arg("--audio-quality").arg("0");
            }
            _ => {}
        }
    }
    if let Some(path) = &config.ffmpeg_location {
        command.arg("--ffmpeg-location").arg(path);
    }
    if config.metadata {
        command.arg("--embed-metadata");
    }
    if config.thumbnail {
        command.arg("--embed-thumbnail");
    }
    command.arg("--").arg(&source.url);
    command
}

fn base(config: &YtDlpConfig, options: &DownloadOptions) -> Command {
    let selector = match options.quality {
        AudioQuality::Best => "bestaudio/best",
        AudioQuality::Worst => "worstaudio/worst",
    };
    let mut command = Command::new(&config.executable);
    command.args([
        "--ignore-config",
        "--no-playlist",
        "--format",
        config.format_selector.as_deref().unwrap_or(selector),
    ]);
    if let Some(path) = &config.cookies_file {
        command.arg("--cookies").arg(path);
    }
    command
}

pub(super) fn probe(config: &YtDlpConfig, source: &Source, options: &DownloadOptions) -> Command {
    let mut command = base(config, options);
    command.args([
        "--simulate",
        "--no-warnings",
        "--no-check-formats",
        "--retries",
        "0",
        "--print",
        "%(.{acodec,abr,tbr,vcodec})j",
        "--",
        &source.url,
    ]);
    command
}

pub(super) fn stream(config: &YtDlpConfig, source: &Source, options: &DownloadOptions) -> Command {
    let mut command = base(config, options);
    command.args([
        "--simulate",
        "--no-warnings",
        "--no-check-formats",
        "--retries",
        "0",
        "--print",
        "%(.{url,ext,acodec,abr,tbr,duration,protocol,http_headers})j",
        "--",
        &source.url,
    ]);
    command
}
