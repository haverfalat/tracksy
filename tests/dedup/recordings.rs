use tracksy::{Item, Provider, deduplicate};

fn aszka() -> Vec<Item> {
    serde_json::from_str(include_str!("../fixtures/dedup/aszka.json")).unwrap()
}

#[test]
fn merges_live_aszka_results_and_preserves_every_source() {
    let results = deduplicate(aszka());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "szét vagyok");
    assert_eq!(results[0].sources.len(), 3);
    for provider in [Provider::Deezer, Provider::Spotify, Provider::Soundcloud] {
        assert!(
            results[0]
                .sources
                .iter()
                .any(|source| source.provider == provider)
        );
    }
}

#[test]
fn upload_matching_preserves_artist_version_duration_and_album_boundaries() {
    let original = aszka();
    for field in ["artist", "version", "duration", "album", "isrc"] {
        let mut items = original.clone();
        let upload = &mut items[1];
        match field {
            "artist" => upload.artists = vec!["Another Artist".into()],
            "version" => upload.title.push_str(" (Live)"),
            "duration" => upload.duration_ms = Some(172863),
            "album" => upload.album = Some("Another Album".into()),
            "isrc" => upload.isrc = Some("DIFFERENT".into()),
            _ => unreachable!(),
        }
        assert_eq!(
            deduplicate(items).len(),
            2,
            "must preserve {field} differences"
        );
    }
}

#[test]
fn aszka_merge_is_independent_of_provider_order() {
    let mut items = aszka();
    items.reverse();
    let result = deduplicate(items);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].sources.len(), 3);
}

#[test]
fn allows_small_duration_drift_for_uploads_but_not_large_drift() {
    for (duration, expected) in [(Some(111500), 1), (Some(115500), 2)] {
        let mut items = aszka();
        items[1].duration_ms = duration;
        assert_eq!(
            deduplicate(items).len(),
            expected,
            "upload length {duration:?} against 109000ms"
        );
    }
}
