use crate::downloaders::{AudioFormat, AudioQuality, DownloadOptions, YtDlpConfig};
use crate::{Source, SourcePlatform};
use std::path::Path;
use std::sync::OnceLock;
use tokio::process::Command;

fn detect_js_runtime() -> Option<&'static str> {
    static RUNTIME: OnceLock<Option<&'static str>> = OnceLock::new();
    *RUNTIME.get_or_init(|| {
        let path_var = std::env::var_os("PATH")?;
        for runtime in ["deno", "node", "bun"] {
            let names: &[&str] = if cfg!(windows) {
                match runtime {
                    "deno" => &["deno.exe", "deno.cmd"],
                    "node" => &["node.exe", "node.cmd"],
                    "bun" => &["bun.exe", "bun.cmd"],
                    _ => &[],
                }
            } else {
                &[runtime]
            };
            for dir in std::env::split_paths(&path_var) {
                if names.iter().any(|name| dir.join(name).is_file()) {
                    return Some(runtime);
                }
            }
        }
        None
    })
}

fn apply_youtube_ejs(command: &mut Command, source: &Source) {
    if source.provider != SourcePlatform::YoutubeMusic {
        return;
    }
    if let Some(runtime) = detect_js_runtime() {
        command
            .args(["--js-runtimes", runtime, "--remote-components", "ejs:github"]);
    }
}

pub(super) fn build(
    config: &YtDlpConfig,
    source: &Source,
    options: &DownloadOptions,
    staging: &Path,
) -> Command {
    let mut command = base(config, options);
    apply_youtube_ejs(&mut command, source);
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
        .arg(config.retries.max(5).to_string())
        .args([
            "--fragment-retries",
            "10",
            "--file-access-retries",
            "5",
            "--retry-sleep",
            "http:exp=1:10",
            "--retry-sleep",
            "fragment:exp=1:10",
            "--concurrent-fragments",
            "4",
        ]);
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
    apply_youtube_ejs(&mut command, source);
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
