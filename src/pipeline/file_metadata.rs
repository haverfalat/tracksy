use crate::Item;
use lofty::file::TaggedFileExt;
use lofty::prelude::Accessor;
use lofty::probe::Probe;
use lofty::tag::ItemKey;
use std::path::Path;

pub async fn fill(track: &mut Item, path: &Path) -> Result<(), String> {
    if !track.artists.is_empty() {
        return Ok(());
    }
    let path = path.to_path_buf();
    let (title, artist, album, date) = tokio::task::spawn_blocking(move || {
        let tagged = Probe::open(&path)
            .map_err(|e| e.to_string())?
            .read()
            .map_err(|e| e.to_string())?;
        let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) else {
            return Ok::<_, String>((None, None, None, None));
        };
        Ok((
            tag.title().map(std::borrow::Cow::into_owned),
            tag.artist().map(std::borrow::Cow::into_owned),
            tag.album().map(std::borrow::Cow::into_owned),
            tag.get_string(ItemKey::RecordingDate).map(str::to_owned),
        ))
    })
    .await
    .map_err(|e| e.to_string())??;

    if let Some(title) = title {
        track.title = title;
    }
    if let Some((parsed_artist, parsed_title)) =
        crate::metadata::youtube::split_upload_title(&track.title)
    {
        track.artists = vec![parsed_artist];
        track.title = parsed_title;
    } else if let Some(artist) = artist {
        track.artists = artist.split(';').map(|s| s.trim().to_owned()).collect();
    }
    if track.album.is_none() {
        track.album = album;
    }
    if track.release_date.is_none() {
        track.release_date = date;
    }
    Ok(())
}
