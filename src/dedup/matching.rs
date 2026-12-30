use super::normalize::is_upload;
use super::{credits, normalize};
use crate::{Item, Kind};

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

fn matched_title(a: &Item, b: &Item) -> Option<String> {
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
    (a_title == b_title && (a_artists == b_artists || partial_credits)).then_some(a_title)
}

// A collaborator may upload "Lead-Title" with their account as the primary
// credit. Require the exact lead and title plus an independent collaborator match.
fn collaborator_upload(original: &Item, upload: &Item) -> bool {
    if !is_upload(upload)
        || original.artists.len() < 2
        || !matches!((original.duration_ms,upload.duration_ms),(Some(a),Some(b)) if a.abs_diff(b)<=1500)
    {
        return false;
    }
    let lead = normalize::text(&original.artists[0]);
    let title = normalize::text(&original.title);
    let name = normalize::text(&upload.title);
    if !lead.is_empty()
        && name == title
        && upload.artists.len() == original.artists.len()
        && normalize::text(&upload.artists[0]) == lead
    {
        // Some catalogs drop punctuation at the end of featured credits.
        let credits = |item: &Item| {
            let mut names: Vec<_> = item.artists[1..]
                .iter()
                .map(|name| normalize::text(name.trim_end_matches('!')))
                .collect();
            names.sort();
            names
        };
        let expected = credits(original);
        return expected.iter().all(|s| !s.is_empty()) && expected == credits(upload);
    }
    !lead.is_empty()
        && name
            .strip_prefix(&lead)
            .and_then(|rest| {
                rest.trim_start()
                    .strip_prefix(['-', '\u{2013}', '\u{2014}'])
            })
            .is_some_and(|rest| rest.trim() == title)
        && original.artists[1..].iter().any(|artist| {
            let credit = normalize::text(artist);
            !credit.is_empty()
                && credit != lead
                && upload.artists.iter().any(|a| normalize::text(a) == credit)
        })
}

fn match_recording(a: &Item, b: &Item, loose: bool) -> bool {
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
    if a.kind != Kind::Track
        || a.title.trim().is_empty()
        || b.title.trim().is_empty()
        || a.artists.is_empty()
        || b.artists.is_empty()
        || !matches!((a.duration_ms, b.duration_ms), (Some(a), Some(b)) if a.abs_diff(b) <= tolerance)
    {
        return false;
    }
    if let Some(title) = matched_title(a, b) {
        if loose {
            return true;
        }
        return match (&a.album, &b.album) {
            (Some(a), Some(b)) => {
                let a = credits::split(&normalize::text(a)).0;
                let b = credits::split(&normalize::text(b)).0;
                a == b || a == title || b == title
            }
            _ => true,
        };
    }
    loose && collaborator_upload(a, b)
}

pub(crate) fn same_recording_loose(a: &Item, b: &Item) -> bool {
    match_recording(a, b, true)
}

pub(super) fn same_recording(a: &Item, b: &Item) -> bool {
    match_recording(a, b, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Provider;
    #[test]
    fn upload_allows_missing_guest_punctuation_only_with_independent_matches() {
        let mut items: Vec<Item> =
            serde_json::from_str(include_str!("../../tests/fixtures/dedup/aszka.json")).unwrap();
        let mut original = items.remove(0);
        original.artists = vec!["Lead".into(), "Guest!".into()];
        original.sources.clear();
        let mut upload = original.clone();
        upload.sources.push(crate::Source {
            provider: Provider::Soundcloud,
            id: "1".into(),
            url: "https://soundcloud.com/test/1".into(),
        });
        upload.isrc = None;
        upload.artists[1] = "Guest".into();
        assert!(same_recording_loose(&original, &upload));
        upload.artists[0] = "Other".into();
        assert!(!same_recording_loose(&original, &upload));
        upload.artists[0] = "Lead".into();
        upload.title.push_str(" (Live)");
        assert!(!same_recording_loose(&original, &upload));
    }

    #[test]
    fn collaborator_upload_requires_matching_title_credit_and_duration() {
        let mut original = Item {
            kind: Kind::Track,
            title: "Kinect".into(),
            artists: vec!["\u{e1}szka".into(), "Kattos".into()],
            duration_ms: Some(104585),
            isrc: None,
            album: None,
            artwork_url: None,
            release_date: None,
            sources: vec![],
        };
        let mut upload = original.clone();
        upload.sources.push(crate::Source {
            provider: Provider::Soundcloud,
            id: "1".into(),
            url: "https://soundcloud.com/test/1".into(),
        });
        upload.title = "\u{c1}szka-Kinect".into();
        upload.artists = vec!["Uploader".into(), "Kattos".into()];
        upload.duration_ms = Some(105319);
        assert!(same_recording_loose(&original, &upload));
        assert!(!same_recording(&original, &upload));
        for title in [
            "Other-Kinect",
            "\u{c1}szka-Kinect (Remix)",
            "\u{c1}szka-Other",
        ] {
            let mut other = upload.clone();
            other.title = title.into();
            assert!(!same_recording_loose(&original, &other));
        }
        let mut other = upload.clone();
        other.artists.pop();
        assert!(!same_recording_loose(&original, &other));
        other = upload.clone();
        other.duration_ms = Some(108000);
        assert!(!same_recording_loose(&original, &other));
        original.isrc = Some("ONE".into());
        upload.isrc = Some("TWO".into());
        assert!(!same_recording_loose(&original, &upload));
    }
}
