use crate::{Item, Tracksy};
use std::{path::Path, process::Stdio};

async fn fetch_cover(client: &Tracksy, url: &str) -> Option<Vec<u8>> {
    if let Some(cached) = client.cover_cache.lock().await.get(url).cloned() {
        return cached;
    }
    let bytes = client
        .http
        .get(url)
        .send()
        .await
        .ok()
        .and_then(|r| r.error_for_status().ok());
    let data = match bytes {
        Some(resp) => resp.bytes().await.ok().map(|b| b.to_vec()),
        None => None,
    };
    client
        .cover_cache
        .lock()
        .await
        .insert(url.to_owned(), data.clone());
    data
}

pub async fn write(
    client: &Tracksy,
    track: &Item,
    path: &Path,
    number: Option<usize>,
    lyrics: Option<&str>,
) -> Result<(), String> {
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("m4a");
    let output = path.with_file_name(format!(".tagged.{extension}"));
    let mut command = tokio::process::Command::new("ffmpeg");
    command
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path);
    let cover = path.with_file_name(".cover.jpg");
    let embed_cover = matches!(extension, "mp3" | "m4a" | "flac" | "opus" | "ogg");
    let image = match &track.artwork_url {
        Some(url) if embed_cover => fetch_cover(client, url).await,
        _ => None,
    };
    if let Some(image) = image {
        tokio::fs::write(&cover, &image)
            .await
            .map_err(|e| e.to_string())?;
        if matches!(extension, "opus" | "ogg") {
            command.args(["-map", "0:a", "-metadata"]).arg(format!(
                "METADATA_BLOCK_PICTURE={}",
                super::picture::encode(&image)
            ));
        } else {
            command.arg("-i").arg(&cover).args([
                "-map",
                "0:a",
                "-map",
                "1:v",
                "-c:v",
                "mjpeg",
                "-disposition:v",
                "attached_pic",
            ]);
        }
    } else {
        command.args(["-map", "0:a", "-map", "0:v?", "-c:v", "copy"]);
    }
    command.args(["-map_metadata", "0", "-c:a", "copy"]);
    for (name, value) in [
        ("title", track.title.clone()),
        ("artist", track.artists.join("; ")),
        (
            "album_artist",
            track.artists.first().cloned().unwrap_or_default(),
        ),
        ("album", track.album.clone().unwrap_or_default()),
        ("ISRC", track.isrc.clone().unwrap_or_default()),
    ] {
        if !value.is_empty() {
            command.arg("-metadata").arg(format!("{name}={value}"));
        }
    }
    if let Some(date) = &track.release_date {
        command.arg("-metadata").arg(format!("date={date}"));
    }
    if let Some(number) = number {
        command.arg("-metadata").arg(format!("track={number}"));
    }
    if let Some(lyrics) = lyrics.filter(|text| !text.trim().is_empty()) {
        command.arg("-metadata").arg(format!("lyrics={lyrics}"));
    }
    command.arg(&output).stdin(Stdio::null()).kill_on_drop(true);
    let result = command.output().await.map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).to_string());
    }
    tokio::fs::rename(output, path)
        .await
        .map_err(|e| e.to_string())?;
    let _ = tokio::fs::remove_file(cover).await;
    Ok(())
}
