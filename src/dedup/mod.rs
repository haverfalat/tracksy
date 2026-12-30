mod credits;
mod matching;
pub(crate) mod normalize;
pub(crate) use matching::same_recording_loose;

use crate::Item;
use matching::same_recording;

/// Merge missing sources and recording metadata from `src` into `dst`.
pub(crate) fn merge_metadata(dst: &mut Item, src: Item) {
    for source in src.sources {
        if !dst.sources.contains(&source) {
            dst.sources.push(source);
        }
    }
    if dst.album.is_none() {
        dst.album = src.album;
    }
    if dst.isrc.is_none() {
        dst.isrc = src.isrc;
    }
    if dst.release_date.is_none() {
        dst.release_date = src.release_date;
    }
    if dst.artwork_url.is_none() {
        dst.artwork_url = src.artwork_url;
    }
    if dst.duration_ms.is_none() {
        dst.duration_ms = src.duration_ms;
    }
}

pub fn deduplicate(items: Vec<Item>) -> Vec<Item> {
    let mut result: Vec<Item> = Vec::new();
    for mut item in items {
        normalize::clean(&mut item);
        if let Some(existing) = result.iter_mut().find(|other| same_recording(other, &item)) {
            for artist in std::mem::take(&mut item.artists) {
                normalize::push_unique_artist(&mut existing.artists, artist);
            }
            merge_metadata(existing, item);
        } else {
            result.push(item);
        }
    }
    result
}
