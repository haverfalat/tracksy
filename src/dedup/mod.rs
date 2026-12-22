mod credits;
mod matching;
pub(crate) mod normalize;
pub(crate) use matching::same_recording_loose;

use crate::Item;
use matching::same_recording;

pub fn deduplicate(items: Vec<Item>) -> Vec<Item> {
    let mut result: Vec<Item> = Vec::new();
    for mut item in items {
        normalize::clean(&mut item);
        if let Some(existing) = result.iter_mut().find(|other| same_recording(other, &item)) {
            for source in item.sources {
                if !existing.sources.contains(&source) {
                    existing.sources.push(source);
                }
            }
            for artist in item.artists {
                if !existing
                    .artists
                    .iter()
                    .any(|name| normalize::text(name) == normalize::text(&artist))
                {
                    existing.artists.push(artist);
                }
            }
            if existing.isrc.is_none() {
                existing.isrc = item.isrc;
            }
            if existing.release_date.is_none() {
                existing.release_date = item.release_date;
            }
            if existing.album.is_none() {
                existing.album = item.album;
            }
        } else {
            result.push(item);
        }
    }
    result
}
