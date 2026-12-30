use crate::{Item, Tracksy};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::{Picture, PictureType};
use lofty::prelude::Accessor;
use lofty::probe::Probe;
use lofty::tag::{ItemKey, Tag};
use std::io::Cursor;
use std::path::Path;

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
    let image = match &track.artwork_url {
        Some(url) => fetch_cover(client, url).await,
        None => None,
    };
    let path = path.to_path_buf();
    let title = track.title.clone();
    let artist = track.artists.join("; ");
    let album_artist = track.artists.first().cloned().unwrap_or_default();
    let album = track.album.clone();
    let isrc = track.isrc.clone();
    let date = track.release_date.clone();
    let lyrics = lyrics
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned);

    tokio::task::spawn_blocking(move || {
        let mut tagged = Probe::open(&path)
            .map_err(|e| e.to_string())?
            .read()
            .map_err(|e| e.to_string())?;
        let tag = match tagged.primary_tag_mut() {
            Some(tag) => tag,
            None => {
                let tag_type = tagged.primary_tag_type();
                tagged.insert_tag(Tag::new(tag_type));
                tagged
                    .primary_tag_mut()
                    .ok_or_else(|| "audio format does not support tags".to_owned())?
            }
        };
        if !title.is_empty() {
            tag.set_title(title);
        }
        if !artist.is_empty() {
            tag.set_artist(artist);
        }
        if !album_artist.is_empty() {
            tag.insert_text(ItemKey::AlbumArtist, album_artist);
        }
        if let Some(album) = album.filter(|s| !s.is_empty()) {
            tag.set_album(album);
        }
        if let Some(isrc) = isrc.filter(|s| !s.is_empty()) {
            tag.insert_text(ItemKey::Isrc, isrc);
        }
        if let Some(date) = date.filter(|s| !s.is_empty()) {
            tag.insert_text(ItemKey::RecordingDate, date);
        }
        if let Some(number) = number.and_then(|n| u32::try_from(n).ok()) {
            tag.set_track(number);
        }
        if let Some(lyrics) = lyrics {
            tag.insert_text(ItemKey::Lyrics, lyrics);
        }
        if let Some(image) = image
            && let Ok(mut picture) = Picture::from_reader(&mut Cursor::new(image))
        {
            picture.set_pic_type(PictureType::CoverFront);
            tag.push_picture(picture);
        }
        tagged
            .save_to_path(&path, WriteOptions::default())
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
