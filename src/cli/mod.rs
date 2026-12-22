mod args;
mod config;
mod deps;
mod progress;
mod ui;

use args::{Args, Mode};
use clap::Parser;
use std::time::Instant;
use tracksy::pipeline::QueryMode;
use tracksy::resolve::ResourceKind;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn query_mode(mode: Mode) -> QueryMode {
    match mode {
        Mode::Track => QueryMode::Track,
        Mode::Album => QueryMode::Album,
        Mode::Ep => QueryMode::Ep,
        Mode::Artist => QueryMode::Artist,
    }
}

pub async fn run() -> Result {
    let args = Args::parse();
    let ui = ui::Ui::new(&args.display);
    let start = Instant::now();
    let client = config::load(&args).await?;
    let phase = ui.phase("Resolving music and source links");
    let mut request = client.config().resolve_request(&args.input.join(" "));
    request.mode = query_mode(args.mode);
    request.artist = args.artist.clone();
    request.pick = args.pick;
    request.max_tracks = args.max_tracks.map(|n| n as usize);
    let resolved = client.resolve_query(&request).await;
    phase.finish_and_clear();
    let resolved = resolved?;
    if resolved.tracks.is_empty() {
        return Err("the provider returned no tracks for this input".into());
    }
    ui.say(
        "FOUND",
        format!(
            "{} - {} track(s){}",
            resolved.title,
            resolved.tracks.len(),
            if resolved.limited {
                " (requested limit reached)"
            } else {
                ""
            }
        ),
    );
    if args.dry_run || args.display.verbose {
        for track in &resolved.tracks {
            ui.say(
                "TRACK",
                format!("{} - {}", track.artists.join(", "), track.title),
            );
            for source in &track.sources {
                ui.say("SOURCE", format!("{:?} {}", source.provider, source.url));
            }
        }
    }
    if args.dry_run {
        if args.display.json {
            println!("{}", serde_json::to_string_pretty(&resolved)?);
        }
        return Ok(());
    }
    if args.download.lyrics_only {
        return run_lyrics_only(&client, &resolved, &args, &ui, start).await;
    }
    let yt_dlp_path = args
        .download
        .yt_dlp
        .as_ref()
        .and_then(|p| p.to_str())
        .or_else(|| {
            client
                .config()
                .downloaders
                .as_deref()?
                .iter()
                .find_map(|d| match d {
                    tracksy::downloaders::DownloaderConfig::YtDlp { options, .. } => {
                        options.executable.to_str()
                    }
                    _ => None,
                })
        });
    deps::ensure(yt_dlp_path, &ui)?;
    let collection = resolved.kind != ResourceKind::Track;
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    let mut options = client.config().collection_options();
    let output_dir = options.download.directory.clone();
    options.progress = Some(sender);
    let renderer = tokio::spawn(progress::render(ui.clone(), output_dir, receiver));
    let summary = client
        .download_collection(resolved.tracks.clone(), collection, &options)
        .await;
    drop(options);
    let _ = renderer.await;
    let skipped = summary
        .results
        .iter()
        .filter(|job| {
            job.error
                .as_deref()
                .is_some_and(ui::is_already_exists)
        })
        .count();
    let failed = summary.failed.saturating_sub(skipped);
    if args.display.json {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        let mut parts = vec![format!("{} saved", summary.completed)];
        if skipped > 0 {
            parts.push(format!("{skipped} existed"));
        }
        if failed > 0 {
            parts.push(format!("{failed} failed"));
        }
        ui.say(
            "DONE",
            format!("{} in {:.2}s", parts.join(", "), start.elapsed().as_secs_f64()),
        );
    }
    if failed > 0 {
        return Err(format!("{failed} track(s) failed to download").into());
    }
    Ok(())
}

async fn run_lyrics_only(
    client: &tracksy::Tracksy,
    resolved: &tracksy::resolve::Resolved,
    args: &Args,
    ui: &ui::Ui,
    start: Instant,
) -> Result {
    use futures::{StreamExt, stream};

    let collection = resolved.kind != ResourceKind::Track;
    let save_files = args.download.lrc || args.download.output.is_some() || collection;
    let cfg = client.config();
    let template = if collection {
        &cfg.naming.collection
    } else {
        &cfg.naming.single
    };
    let mut albums = std::collections::HashMap::new();
    let numbered: Vec<_> = resolved
        .tracks
        .iter()
        .enumerate()
        .map(|(index, track)| {
            let key = (track.artists.first().cloned(), track.album.clone());
            let number = albums.entry(key).or_insert(0usize);
            *number += 1;
            (index, *number, track)
        })
        .collect();

    let mut fetched: Vec<_> = stream::iter(numbered.into_iter().map(|(index, number, track)| async move {
        let lyrics = client.lyrics_for_track(track, None).await;
        (index, number, track, lyrics)
    }))
    .buffer_unordered(cfg.jobs.clamp(1, 16))
    .collect()
    .await;
    fetched.sort_by_key(|(index, _, _, _)| *index);

    let mut found = 0usize;
    let mut missing = 0usize;
    let mut json_rows = Vec::new();
    for (_, number, track, lyrics) in fetched {
        if let Some(lyrics) = lyrics {
            found += 1;
            if args.display.json {
                json_rows.push(serde_json::json!({ "track": track, "lyrics": lyrics }));
            } else if save_files {
                let path = tracksy::pipeline::save_lyrics_only(
                    track,
                    &lyrics,
                    &cfg.download.directory,
                    template,
                    collection,
                    number,
                )
                .await
                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { e.into() })?;
                ui.saved(path.display().to_string());
            } else {
                println!("{}", lyrics.lrc.as_deref().unwrap_or(&lyrics.plain));
            }
        } else {
            missing += 1;
            if args.display.json {
                json_rows.push(serde_json::json!({ "track": track, "lyrics": null }));
            } else {
                ui.exists(format!("{} - no lyrics found", track.title));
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
