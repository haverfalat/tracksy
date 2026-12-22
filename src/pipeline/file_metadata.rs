use crate::Item;
use std::path::Path;

pub async fn fill(track: &mut Item, path: &Path) -> Result<(), String> {
    if !track.artists.is_empty() {
        return Ok(());
    }
    let output = tokio::process::Command::new("ffprobe")
        .args(["-v", "error", "-show_format", "-of", "json"])
        .arg(path)
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let tags = &metadata["format"]["tags"];
    let get = |name: &str| {
        tags.as_object()
            .and_then(|tags| tags.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)))
            .and_then(|(_, value)| value.as_str())
            .map(str::to_owned)
    };
    if let Some(title) = get("title") {
        track.title = title;
    }
    if let Some(artist) = get("artist") {
        track.artists = artist.split(';').map(|s| s.trim().to_owned()).collect();
    }
    if track.album.is_none() {
        track.album = get("album");
    }
    if track.release_date.is_none() {
        track.release_date = get("date");
    }
    Ok(())
}
