use super::credits;
use crate::{Item, Kind, Provider};

pub(super) fn is_upload(item: &Item) -> bool {
    item.sources.iter().any(|source| {
        matches!(
            source.provider,
            Provider::Soundcloud | Provider::YoutubeMusic
        )
    })
}

pub(crate) fn text(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub(super) fn push_unique_artist(artists: &mut Vec<String>, artist: String) {
    let needle = text(&artist);
    if !artists.iter().any(|existing| text(existing) == needle) {
        artists.push(artist);
    }
}

pub(super) fn strip_artist(title: &str, artist: &str) -> String {
    let artist = artist.trim();
    let mut title = title.trim().to_owned();
    if artist.is_empty() || title.len() <= artist.len() {
        return title;
    }
    let artist_norm = text(artist);
    if title.is_char_boundary(artist.len())
        && text(&title[..artist.len()]) == artist_norm
        && let Some(rest) = title[artist.len()..].strip_prefix(' ')
    {
        title = rest.strip_prefix("- ").unwrap_or(rest).trim().to_owned();
    }
    let cut = title.len().saturating_sub(artist.len());
    if cut > 0
        && title.is_char_boundary(cut)
        && text(&title[cut..]) == artist_norm
        && title[..cut].ends_with([' ', '-', '('])
    {
        let head = title[..cut].trim_end();
        let head = head.strip_suffix('-').unwrap_or(head).trim_end();
        if !head.is_empty() {
            title = head.to_owned();
        }
    }
    title
}

pub(super) fn clean(item: &mut Item) {
    if item.kind != Kind::Track {
        return;
    }
    let mut title = item.title.split_whitespace().collect::<Vec<_>>().join(" ");
    if is_upload(item) && item.artists.len() == 1 {
        title = strip_artist(&title, &item.artists[0]);
    }
    let (title, featured) = credits::split(&title);
    item.title = title;
    for artist in featured {
        push_unique_artist(&mut item.artists, artist);
    }
    if let Some(album) = &mut item.album {
        *album = credits::split(album).0;
    }
}
