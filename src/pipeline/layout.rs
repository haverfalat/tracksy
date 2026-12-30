use super::naming::{self, Naming};
use crate::{
    Item,
    resolve::{Resolved, ResourceKind},
};
use std::collections::HashMap;

/// Collection context is fixed before parallel downloads or enrichment can change credits.
pub struct OutputPlan<'a> {
    pub(super) template: &'a str,
    pub(super) folder: String,
    pub(super) number: Option<usize>,
    pub(super) tag_number: Option<usize>,
}

fn folder(value: &str, fallback: &str) -> String {
    let name = naming::safe(value);
    if name.trim_matches([' ', '-', '.']).is_empty() {
        fallback.to_owned()
    } else {
        name
    }
}

fn release_folder(artist: &str, album: &str) -> String {
    folder(&format!("{artist} - {album}"), "Unknown release")
}

impl Naming {
    pub fn plan(&self, resolved: &Resolved) -> Vec<OutputPlan<'_>> {
        let tracks = &resolved.tracks;
        let mut counts = HashMap::new();
        let mut numbers = HashMap::new();
        let parent = match resolved.kind {
            ResourceKind::Track => String::new(),
            ResourceKind::Artist => {
                for album in tracks.iter().filter_map(|t| t.album.as_deref()) {
                    *counts.entry(album.trim()).or_insert(0usize) += 1;
                }
                folder(&resolved.title, "Unknown artist")
            }
            ResourceKind::Playlist => folder(&resolved.title, "Playlist"),
            ResourceKind::Album => {
                let artist = tracks
                    .first()
                    .and_then(|t| {
                        t.artists
                            .iter()
                            .find(|a| tracks.iter().all(|t| t.artists.contains(a)))
                    })
                    .map(String::as_str)
                    .unwrap_or("Various Artists");
                release_folder(artist, &resolved.title)
            }
        };
        tracks
            .iter()
            .enumerate()
            .map(|(index, track)| {
                let mut directory = parent.clone();
                let number = match resolved.kind {
                    ResourceKind::Track => None,
                    ResourceKind::Artist => {
                        let album = track.album.as_deref().unwrap_or("").trim();
                        // A capped artist queue may contain only the opening track of an album.
                        let multiple = counts.get(album).copied().unwrap_or(0) > 1;
                        if !album.is_empty()
                            && (multiple
                                || (resolved.limited
                                    && !album.eq_ignore_ascii_case(track.title.trim())))
                        {
                            directory.push('/');
                            directory.push_str(&folder(album, "Unknown release"));
                            let n = numbers.entry(album).or_insert(0usize);
                            *n += 1;
                            Some(*n)
                        } else {
                            None
                        }
                    }
                    ResourceKind::Playlist | ResourceKind::Album => Some(index + 1),
                };
                OutputPlan {
                    template: if resolved.kind == ResourceKind::Track {
                        &self.single
                    } else {
                        &self.collection
                    },
                    folder: directory,
                    number,
                    // Playlist order is unrelated to the original release's track numbers.
                    tag_number: if resolved.kind == ResourceKind::Playlist {
                        None
                    } else {
                        number
                    },
                }
            })
            .collect()
    }

    // Callers passing a bare list have no resolved artist or playlist title.
    pub(super) fn for_tracks(&self, tracks: &[Item], grouped: bool) -> Vec<OutputPlan<'_>> {
        let mut numbers = HashMap::new();
        tracks
            .iter()
            .map(|track| {
                let key = (track.artists.first(), track.album.as_deref());
                let n = numbers.entry(key).or_insert(0usize);
                *n += 1;
                OutputPlan::legacy(
                    track,
                    if grouped {
                        &self.collection
                    } else {
                        &self.single
                    },
                    grouped,
                    *n,
                )
            })
            .collect()
    }
}

impl<'a> OutputPlan<'a> {
    pub(super) fn legacy(track: &Item, template: &'a str, grouped: bool, n: usize) -> Self {
        let number = grouped.then_some(n);
        let folder = if grouped {
            release_folder(
                track
                    .artists
                    .first()
                    .map(String::as_str)
                    .unwrap_or("Unknown artist"),
                track.album.as_deref().unwrap_or(""),
            )
        } else {
            String::new()
        };
        Self {
            template,
            folder,
            number,
            tag_number: number,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn song(title: &str, artists: &[&str], album: Option<&str>) -> Item {
        Item {
            kind: crate::Kind::Track,
            title: title.into(),
            artists: artists.iter().map(|s| s.to_string()).collect(),
            album: album.map(str::to_owned),
            duration_ms: None,
            release_date: None,
            isrc: None,
            artwork_url: None,
            sources: vec![],
        }
    }

    fn paths(naming: &Naming, queue: &Resolved) -> Vec<String> {
        naming
            .plan(queue)
            .iter()
            .zip(&queue.tracks)
            .map(|(plan, track)| {
                plan.destination(track, Path::new(""), "mp3")
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect()
    }

    #[test]
    fn playlist_order_ignores_album_and_artist_changes() {
        let queue = Resolved {
            title: "Mix/2026".into(),
            kind: ResourceKind::Playlist,
            limited: false,
            tracks: vec![
                song("First", &["A"], Some("EP")),
                song("Second", &["B", "C"], None),
            ],
        };
        let naming = Naming::default();
        assert_eq!(
            paths(&naming, &queue),
            ["Mix_2026/01 A - First.mp3", "Mix_2026/02 B, C - Second.mp3"]
        );
        assert!(naming.plan(&queue).iter().all(|p| p.tag_number.is_none()));
        let custom = Naming {
            collection: "Custom/{track:02} {title}".into(),
            ..naming
        };
        assert_eq!(
            paths(&custom, &queue),
            ["Custom/01 First.mp3", "Custom/02 Second.mp3"]
        );
    }

    #[test]
    fn artist_keeps_collaborations_together_and_singles_flat() {
        let queue = Resolved {
            title: "A".into(),
            kind: ResourceKind::Artist,
            limited: false,
            tracks: vec![
                song("First", &["A"], Some("EP")),
                song("Solo", &["A"], Some("Release")),
                song("Second", &["B", "A"], Some("EP")),
                song("Loose", &["A"], None),
                song("Three", &["A"], Some("LP")),
                song("Four", &["A"], Some("LP")),
            ],
        };
        assert_eq!(
            paths(&Naming::default(), &queue),
            [
                "A/EP/01 A - First.mp3",
                "A/A - Solo.mp3",
                "A/EP/02 B, A - Second.mp3",
                "A/A - Loose.mp3",
                "A/LP/01 A - Three.mp3",
                "A/LP/02 A - Four.mp3"
            ]
        );
    }

    #[test]
    fn explicit_album_and_single_have_distinct_paths() {
        let mut queue = Resolved {
            title: "EP".into(),
            kind: ResourceKind::Album,
            limited: false,
            tracks: vec![song("Song", &["A", "B"], Some("EP"))],
        };
        let naming = Naming::default();
        assert_eq!(paths(&naming, &queue), ["A - EP/01 A, B - Song.mp3"]);
        queue.kind = ResourceKind::Track;
        assert_eq!(paths(&naming, &queue), ["A, B - Song.mp3"]);
        queue.kind = ResourceKind::Artist;
        queue.title = "A".into();
        queue.limited = true;
        assert_eq!(paths(&naming, &queue), ["A/EP/01 A, B - Song.mp3"]);
    }
}
