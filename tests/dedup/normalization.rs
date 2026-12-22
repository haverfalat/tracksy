use tracksy::{Item, Provider, deduplicate};

#[test]
fn returns_clean_title_and_three_artists_in_every_provider_order() {
    let mut items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/igazi-arcom.json")).unwrap();
    items.retain(|item| item.sources[0].provider != Provider::Soundcloud);
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let result = deduplicate(
            order
                .into_iter()
                .map(|index| items[index].clone())
                .collect(),
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "az igazi arcom");
        assert_eq!(result[0].artists, ["ászka", "glxy", "JUGGHÁLÓZAT"]);
        assert_eq!(result[0].album.as_deref(), Some("az igazi arcom"));
        assert_eq!(result[0].sources.len(), 3);
    }
}

#[test]
fn moves_case_insensitive_feature_credits_to_artists_and_preserves_versions() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/igazi-arcom.json")).unwrap();
    let mut item = items[0].clone();
    item.title = "Song (FEAT. glxy AND JUGGHÁLÓZAT) [Remix]".into();
    let result = deduplicate(vec![item]);
    assert_eq!(result[0].title, "Song [Remix]");
    assert_eq!(result[0].artists, ["ászka", "glxy", "JUGGHÁLÓZAT"]);
}

#[test]
fn cleans_upload_prefix_and_preserves_source_links() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/aszka.json")).unwrap();
    let upload = items[1].clone();
    let sources = upload.sources.clone();
    let result = deduplicate(vec![upload]);
    assert_eq!(result[0].title, "szét vagyok");
    assert_eq!(result[0].sources, sources);
}

#[test]
fn merges_partial_guest_credits_and_enriches_metadata_in_both_orders() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/igazi-arcom.json")).unwrap();
    for items in [items.clone(), items.into_iter().rev().collect()] {
        let result = deduplicate(items);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "az igazi arcom");
        assert_eq!(result[0].artists, ["ászka", "glxy", "JUGGHÁLÓZAT"]);
        assert_eq!(result[0].album.as_deref(), Some("az igazi arcom"));
        assert_eq!(result[0].sources.len(), 4);
    }
}

#[test]
fn keeps_live_and_remix_labels_after_plain_and_bracketed_feature_credits() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/igazi-arcom.json")).unwrap();
    for (title, expected) in [
        ("Song feat glxy (Live)", "Song (Live)"),
        ("Song [feat. glxy] [Remix]", "Song [Remix]"),
    ] {
        let mut item = items[0].clone();
        item.title = title.into();
        let result = deduplicate(vec![item]);
        assert_eq!(result[0].title, expected);
        assert_eq!(result[0].artists, ["ászka", "glxy"]);
    }
}

#[test]
fn merges_ft_credits_and_upload_titles_with_a_trailing_artist() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/aszka.json")).unwrap();
    let canonical = items[0].clone();
    let mut upload = items[1].clone();
    upload.title = "szét vagyok (ft hug dealer) ászka".into();
    upload.artists = vec!["ászka".into()];
    upload.album = None;
    let result = deduplicate(vec![canonical, upload]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].title, "szét vagyok");
    assert_eq!(result[0].artists, ["ászka", "hug dealer"]);
    assert!(
        result[0]
            .sources
            .iter()
            .any(|source| source.provider == Provider::Soundcloud)
    );
}
