use crate::{Item, Tracksy};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::id3::v2::{Frame, Id3v2Tag, UnsynchronizedTextFrame};
use lofty::picture::{Picture, PictureType};
use lofty::prelude::Accessor;
use lofty::probe::Probe;
use lofty::tag::{ItemKey, ItemValue, Tag, TagExt, TagItem, TagType};
use lofty::TextEncoding;
use std::io::Cursor;
use std::path::Path;

fn square_cover(bytes: Vec<u8>) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(&bytes) else {
        return bytes;
    };
    let (w, h) = (img.width(), img.height());
    if w == h || w == 0 || h == 0 {
        return bytes;
    }
    let side = w.min(h);
    let cropped = img.crop_imm((w - side) / 2, (h - side) / 2, side, side);
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92);
    if cropped.to_rgb8().write_with_encoder(encoder).is_ok() && !out.is_empty() {
        out
    } else {
        bytes
    }
}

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
        let cover = image.or_else(|| tag.pictures().first().map(|p| p.data().to_vec()));
        if let Some(raw) = cover
            && let Ok(mut picture) = Picture::from_reader(&mut Cursor::new(square_cover(raw)))
        {
            while !tag.pictures().is_empty() {
                tag.remove_picture(0);
            }
            picture.set_pic_type(PictureType::CoverFront);
            tag.push_picture(picture);
        }
        if tag.tag_type() == TagType::Id3v2 {
            let mut id3: Id3v2Tag = tag.clone().into();
            if let Some(lyrics) = lyrics {
                id3.insert(Frame::UnsynchronizedText(UnsynchronizedTextFrame::new(
                    TextEncoding::UTF8,
                    *b"XXX",
                    String::new(),
                    lyrics,
                )));
            }
            id3.save_to_path(&path, WriteOptions::default())
                .map_err(|e| e.to_string())
        } else {
            if let Some(lyrics) = lyrics {
                tag.insert(TagItem::new(ItemKey::Lyrics, ItemValue::Text(lyrics)));
            }
            tagged
                .save_to_path(&path, WriteOptions::default())
                .map_err(|e| e.to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use lofty::file::FileType;

    #[test]
    fn embeds_uslt_lyrics_in_id3v2_mp3() {
        let dir = tempfile::tempdir().unwrap();
        let mp3 = dir.path().join("test.mp3");
        // Two minimal valid MPEG1 Layer 3 frames (128 kbps, 44.1 kHz, 417 bytes each).
        let mut frame = vec![0u8; 417];
        frame[0] = 0xFF;
        frame[1] = 0xFB;
        frame[2] = 0x90;
        frame[3] = 0x00;
        let mut mp3_bytes = frame.clone();
        mp3_bytes.extend_from_slice(&frame);
        std::fs::write(&mp3, &mp3_bytes).unwrap();

        let mut tagged = Probe::open(&mp3).unwrap().read().unwrap();
        assert_eq!(tagged.file_type(), FileType::Mpeg);
        let tag_type = tagged.primary_tag_type();
        tagged.insert_tag(Tag::new(tag_type));
        let tag = tagged.primary_tag_mut().unwrap();
        tag.set_title("Blinding Lights".into());
        let mut id3: Id3v2Tag = tag.clone().into();
        id3.insert(Frame::UnsynchronizedText(UnsynchronizedTextFrame::new(
            TextEncoding::UTF8,
            *b"XXX",
            String::new(),
            "[00:27.39] I been tryna call",
        )));
        id3.save_to_path(&mp3, WriteOptions::default()).unwrap();

        let raw = std::fs::read(&mp3).unwrap();
        let lyric = b"[00:27.39] I been tryna call";
        assert!(raw.windows(4).any(|w| w == b"USLT"));
        assert!(raw.windows(lyric.len()).any(|w| w == lyric));
        let reread = Probe::open(&mp3).unwrap().read().unwrap();
        let reread_tag = reread.primary_tag().unwrap();
        assert_eq!(reread_tag.title().as_deref(), Some("Blinding Lights"));
    }

    #[test]
    fn crops_landscape_cover_to_square() {
        let img = image::RgbImage::new(320, 180);
        let mut raw = Vec::new();
        img.write_to(&mut Cursor::new(&mut raw), image::ImageFormat::Png)
            .unwrap();
        let squared = square_cover(raw);
        let decoded = image::load_from_memory(&squared).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (180, 180));
    }
}
