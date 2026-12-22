use super::{credits, normalize};
use crate::{Item, Kind, Provider};

fn is_upload(item: &Item) -> bool {
    item.sources.iter().any(|source| {
        matches!(
            source.provider,
            Provider::Soundcloud | Provider::YoutubeMusic
        )
    })
}

fn metadata(item: &Item) -> (String, Vec<String>) {
    let mut title = normalize::text(&item.title);
    let mut artists: Vec<_> = item
        .artists
        .iter()
        .map(|name| normalize::text(name))
        .collect();
    if is_upload(item) && artists.len() == 1 {
        title = normalize::strip_artist(&title, &artists[0]);
    }
    let (base, featured) = credits::split(&title);
    artists.extend(featured);
    let title = credits::version(&base);
    artists.sort();
    artists.dedup();
    (title, artists)
}

fn same_metadata(a: &Item, b: &Item) -> bool {
    let (a_title, a_artists) = metadata(a);
    let (b_title, b_artists) = metadata(b);
    let shared_lead = a
        .artists
        .first()
        .zip(b.artists.first())
        .is_some_and(|(a, b)| normalize::text(a) == normalize::text(b));
    let partial_credits = shared_lead
        && !a_artists.is_empty()
        && !b_artists.is_empty()
        && (a_artists.iter().all(|artist| b_artists.contains(artist))
            || b_artists.iter().all(|artist| a_artists.contains(artist)));
    a_title == b_title && (a_artists == b_artists || partial_credits)
}

pub(crate) fn same_recording_loose(a: &Item, b: &Item) -> bool {
    if a.kind != b.kind {
        return false;
    }
    if a.sources.iter().any(|s| b.sources.contains(s)) {
        return true;
    }
    if let (Some(a), Some(b)) = (&a.isrc, &b.isrc) {
        return a.eq_ignore_ascii_case(b);
    }
    let tolerance = if is_upload(a) || is_upload(b) {
        5000
    } else {
        2000
    };
    a.kind == Kind::Track
        && !a.title.trim().is_empty()
        && !b.title.trim().is_empty()
        && !a.artists.is_empty()
        && !b.artists.is_empty()
        && same_metadata(a, b)
        && matches!((a.duration_ms, b.duration_ms), (Some(a), Some(b)) if a.abs_diff(b) <= tolerance)
}

pub(super) fn same_recording(a: &Item, b: &Item) -> bool {
    if a.kind != b.kind {
        return false;
    }
    if a.sources.iter().any(|s| b.sources.contains(s)) {
        return true;
    }
    if let (Some(a), Some(b)) = (&a.isrc, &b.isrc) {
        return a.eq_ignore_ascii_case(b);
    }
    let metadata_title = metadata(a).0;
    let tolerance = if is_upload(a) || is_upload(b) {
        5000
    } else {
        2000
    };
    // shortcut: metadata matching, add audio verification when stronger identity is required.
    a.kind == Kind::Track
        && !a.title.trim().is_empty()
        && !b.title.trim().is_empty()
        && !a.artists.is_empty()
        && !b.artists.is_empty()
        && same_metadata(a, b)
        && match (&a.album, &b.album) {
            (Some(a), Some(b)) => {
                let a = normalize::text(a);
                let b = normalize::text(b);
                credits::split(&a).0 == credits::split(&b).0
                    || credits::split(&a).0 == metadata_title
                    || credits::split(&b).0 == metadata_title
            }
            _ => true,
        }
        && matches!((a.duration_ms, b.duration_ms), (Some(a), Some(b)) if a.abs_diff(b) <= tolerance)
}
