mod args;
mod config;
mod deps;
mod progress;
mod settings;
mod ui;
mod update;

use args::{Args, Mode};
use clap::Parser;
use std::process::ExitCode;
use std::time::Instant;
use tracksy::pipeline::QueryMode;
use tracksy::resolve::ResourceKind;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

impl From<Mode> for QueryMode {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Track => Self::Track,
            Mode::Album => Self::Album,
            Mode::Ep => Self::Ep,
            Mode::Artist => Self::Artist,
        }
    }
}

fn should_save_lyrics(args: &Args, kind: ResourceKind) -> bool {
    args.download.lrc || args.download.output.is_some() || kind != ResourceKind::Track
}

fn track_label(track: &tracksy::Item) -> String {
    if track.artists.is_empty() {
        track.title.clone()
    } else {
        format!("{} - {}", track.artists.join(", "), track.title)
    }
}

pub async fn run() -> Result<ExitCode> {
    let args = Args::parse();
    match &args.command {
        Some(args::Command::Config { action }) => {
            settings::run(action, args.config.as_deref())?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(args::Command::Update { check, force }) => {
            update::run(*check, *force).await?;
            return Ok(ExitCode::SUCCESS);
        }
        None => {}
    }
    let ui = ui::Ui::new(&args.display);
    let start = Instant::now();
    let client = config::load(&args)?;
    let phase = ui.phase("Resolving music and source links");
    let mut request = client.config().resolve_request(&args.input.join(" "));
    request.mode = args.mode.into();
    request.artist = args.artist.clone();
    request.pick = args.pick;
    request.max_tracks = args.max_tracks.map(|n| n as usize);
    let resolved = client.resolve_query(&request).await;
    phase.finish_and_clear();
    let resolved = resolved?;
    if resolved.tracks.is_empty() {
        return Err("the provider returned no tracks for this input".into());
    }
    let cfg = client.config();
    let count = resolved.tracks.len();
    let kind = match resolved.kind {
        ResourceKind::Playlist => "PLAYLIST",
        ResourceKind::Artist => "ARTIST",
        ResourceKind::Album => "ALBUM",
        ResourceKind::Track => "TRACK",
    };
    if resolved.kind == ResourceKind::Track {
        ui.say(kind, track_label(&resolved.tracks[0]));
    } else {
        let unit = if count == 1 { "track" } else { "tracks" };
        let limit = if resolved.limited { " (limited)" } else { "" };
        ui.say(
            kind,
            format!("{}  |  {count} {unit}{limit}", resolved.title),
        );
    }
    let lyrics = args.download.lyrics_only;
    let format = if lyrics {
        "Lyrics".to_owned()
    } else {
        let mut format = format!("{:?}", cfg.download.format).to_uppercase();
        if let Some(rate) = cfg.download.bitrate_kbps {
            format.push_str(&format!(" {rate} kbps"));
        }
        format
    };
    if !lyrics || should_save_lyrics(&args, resolved.kind) {
        let directory = std::path::absolute(&cfg.download.directory)
            .unwrap_or_else(|_| cfg.download.directory.clone());
        ui.say("OUTPUT", format!("{format}  |  {}", directory.display()));
    }
    if !ui.hidden && (args.dry_run || ui.verbose) {
        for (i, (track, plan)) in resolved
            .tracks
            .iter()
            .zip(cfg.naming.plan(&resolved))
            .enumerate()
        {
            let number = i + 1;
            if args.dry_run {
                let ext = if lyrics {
                    "lrc"
                } else {
                    cfg.download.format.expected_extension().unwrap_or("audio")
                };
                let path = plan.destination(track, std::path::Path::new(""), ext)?;
                ui.say("PATH", path.display().to_string());
            } else if resolved.kind != ResourceKind::Track {
                ui.say("TRACK", format!("{number:02}  {}", track_label(track)));
            }
            if ui.verbose {
                for source in &track.sources {
                    ui.say(
                        "SOURCE",
                        format!("    {}  {}", ui::provider(source.provider), source.url),
                    );
                }
            }
        }
    }
    if args.dry_run {
        if args.display.json {
            println!("{}", serde_json::to_string_pretty(&resolved)?);
        }
        return Ok(ExitCode::SUCCESS);
    }
    if args.download.lyrics_only {
        run_lyrics_only(&client, &resolved, &args, &ui, start).await?;
        return Ok(ExitCode::SUCCESS);
    }
    let yt_dlp_path = client
        .config()
        .downloaders
        .as_deref()
        .and_then(|downloaders| {
            downloaders.iter().find_map(|d| match d {
                tracksy::downloaders::DownloaderConfig::YtDlp { options, .. } => {
                    options.executable.to_str()
                }
                _ => None,
            })
        });
    deps::ensure(yt_dlp_path, &ui)?;
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let mut options = client.config().collection_options();
    let output_dir = options.download.directory.clone();
    options.progress = Some(sender);
    let renderer = tokio::spawn(progress::render(ui.clone(), output_dir, receiver));
    let summary = client.download_resolved(&resolved, &options).await;
    drop(options);
    renderer.await?;
    let skipped = summary
        .results
        .iter()
        .filter(|job| job.error.as_deref().is_some_and(ui::is_already_exists))
        .count();
    let failed = summary.failed.saturating_sub(skipped);
    if args.display.json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        let counts = progress::counts(summary.completed, skipped, failed);
        ui.say(
            if failed == 0 {
                "DONE"
            } else if failed == count {
                "SUMMARY"
            } else {
                "PARTIAL"
            },
            format!("{counts}  |  {:.1}s", start.elapsed().as_secs_f64()),
        );
    }
    if failed > 0 && args.display.quiet && !args.display.json {
        return Err(format!("{failed} of {count} downloads failed").into());
    }
    Ok(if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

async fn run_lyrics_only(
    client: &tracksy::Tracksy,
    resolved: &tracksy::resolve::Resolved,
    args: &Args,
    ui: &ui::Ui,
    start: Instant,
) -> Result {
    use futures::{StreamExt, stream};

    let save_files = should_save_lyrics(args, resolved.kind);
    let cfg = client.config();
    use tracksy::lyrics::LyricsQuery;
    let plans = cfg.naming.plan(resolved);
    let fetched: Vec<_> = stream::iter(resolved.tracks.iter().zip(plans).map(
        |(track, plan)| async move {
            let query = LyricsQuery::from_track(track);
            let lyrics = client.try_lyrics(&query, None).await;
            (plan, track, lyrics)
        },
    ))
    .buffered(cfg.jobs.clamp(1, 16))
    .collect()
    .await;

    let mut found = 0usize;
    let mut missing = 0usize;
    let mut json_rows = Vec::new();
    for (plan, track, lyrics) in fetched {
        if let Some(lyrics) = lyrics? {
            found += 1;
            if args.display.json {
                json_rows.push(serde_json::json!({ "track": track, "lyrics": lyrics }));
            } else if save_files {
                let path = plan
                    .save_lyrics(track, &lyrics, &cfg.download.directory)
                    .await?;
                ui.say("SAVED", path.display().to_string());
            } else {
                use std::io::IsTerminal;
                if let Some(credit) = &lyrics.attribution
                    && std::io::stdout().is_terminal()
                {
                    for line in &lyrics.lines {
                        println!("{}", ui::clean(&line.text));
                    }
                    println!(
                        "\n{}",
                        match credit.source.as_str() {
                            "apple_music" => "Apple Music",
                            _ => "Spicy Lyrics",
                        }
                    );
                    for (label, person) in [
                        ("Uploaded by", &credit.uploader),
                        ("Made by", &credit.maker),
                    ] {
                        if let Some(person) = person {
                            println!(
                                "{label} {}  {}",
                                ui::clean(&person.username),
                                ui::clean(&person.url)
                            );
                        }
                    }
                } else {
                    println!("{}", lyrics.lrc.as_deref().unwrap_or(&lyrics.plain));
                }
            }
        } else {
            missing += 1;
            if args.display.json {
                json_rows.push(serde_json::json!({ "track": track, "lyrics": null }));
            } else {
                ui.say("MISSING", format!("{} - no lyrics found", track.title));
            }
        }
    }
    if args.display.json {
        println!("{}", serde_json::to_string_pretty(&json_rows)?);
    } else if save_files {
        ui.say(
            "DONE",
            format!(
                "{found} lyrics saved, {missing} not found in {:.2}s",
                start.elapsed().as_secs_f64()
            ),
        );
    }
    Ok(())
}
