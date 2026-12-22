use tracksy::{Item, Provider, deduplicate};

#[test]
fn merges_multiple_featured_artists_but_keeps_conflicting_spelling_separate() {
    let items = serde_json::from_str(include_str!("../fixtures/dedup/mertek.json")).unwrap();
    let result = deduplicate(items);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].sources.len(), 3);
    assert!(
        result[0]
            .sources
            .iter()
            .any(|source| source.provider == Provider::Spotify)
    );
    assert_eq!(result[1].sources[0].provider, Provider::Soundcloud);
}

#[test]
fn merges_album_formatting_and_partial_credits_with_a_shared_guest() {
    let items = serde_json::from_str(include_str!("../fixtures/dedup/igazi-arcom.json")).unwrap();
    let result = deduplicate(items);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].sources.len(), 4);
}

#[test]
fn merges_live_label_formatting_without_merging_studio_and_longer_uploads() {
    let items = serde_json::from_str(include_str!("../fixtures/dedup/introvertalt.json")).unwrap();
    let result: Vec<Item> = deduplicate(items);
    assert_eq!(result.len(), 3);
    let studio = result
        .iter()
        .find(|item| item.duration_ms == Some(169000))
        .unwrap();
    assert_eq!(studio.sources.len(), 5);
    assert!(result.iter().any(|item| item.duration_ms == Some(197244)));
    let live: Vec<_> = result
        .iter()
        .filter(|item| item.title.to_lowercase().contains("live"))
        .collect();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].sources.len(), 2);
    assert_eq!(live[0].duration_ms, Some(214000));
}
