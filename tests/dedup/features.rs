use tracksy::{Item, Provider, deduplicate};

fn szopdki() -> Vec<Item> {
    serde_json::from_str(include_str!("../fixtures/dedup/szopdki.json")).unwrap()
}

#[test]
fn merges_observed_feature_credit_formats_in_every_provider_order() {
    for fixture in [
        include_str!("../fixtures/dedup/szopdki.json"),
        include_str!("../fixtures/dedup/2cbunny.json"),
    ] {
        let items: Vec<Item> = serde_json::from_str(fixture).unwrap();
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let ordered = order
                .into_iter()
                .map(|index| items[index].clone())
                .collect();
            let results = deduplicate(ordered);
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].sources.len(), 4);
        }
    }
}

#[test]
fn keeps_conflicting_featured_artists_and_versions_separate() {
    for field in ["feature", "version", "artist", "duration", "album", "isrc"] {
        let mut items = szopdki();
        let spotify = items.last_mut().unwrap();
        match field {
            "feature" => spotify.artists[1] = "Another Guest".into(),
            "version" => spotify.title.push_str(" (Live)"),
            "artist" => spotify.artists[0] = "Another Artist".into(),
            "duration" => spotify.duration_ms = Some(200000),
            "album" => spotify.album = Some("Another Album".into()),
            "isrc" => spotify.isrc = Some("DIFFERENT".into()),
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
fn merges_when_a_provider_omits_a_featured_artist() {
    let mut items = szopdki();
    let spotify = items.last_mut().unwrap();
    spotify.artists.pop();
    let result = deduplicate(items);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].sources.len(), 4);
}

#[test]
fn preserves_vaultt_sources() {
    let items = serde_json::from_str(include_str!("../fixtures/dedup/vaultt.json")).unwrap();
    let result = deduplicate(items);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].sources.len(), 3);
    assert!(
        result[0]
            .sources
            .iter()
            .any(|source| source.provider == Provider::Spotify)
    );
}
