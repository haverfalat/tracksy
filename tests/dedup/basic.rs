use tracksy::{Kind, Provider, Source};

use tracksy::{Item, deduplicate};
fn track(provider: Provider, title: &str) -> Item {
    Item {
        release_date: None,
        kind: Kind::Track,
        title: title.into(),
        artists: vec!["Artist".into()],
        album: Some("Album".into()),
        duration_ms: Some(200000),
        isrc: None,
        artwork_url: None,
        sources: vec![Source {
            provider,
            id: "1".into(),
            url: "https://example.com".into(),
        }],
    }
}
#[test]
fn merges_sources_but_preserves_versions_and_conflicting_isrcs() {
    let a = track(Provider::Deezer, "Song");
    let b = track(Provider::Itunes, " song ");
    let merged = deduplicate(vec![a.clone(), b.clone()]);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].sources.len(), 2);
    assert_eq!(
        deduplicate(vec![a.clone(), track(Provider::Itunes, "Song (Live)")]).len(),
        2
    );
    let mut c = a;
    c.isrc = Some("A".into());
    let mut d = b;
    d.isrc = Some("B".into());
    assert_eq!(deduplicate(vec![c, d]).len(), 2);
}

#[test]
fn merges_single_and_album_sources_without_losing_album_context() {
    let mut album = track(Provider::Spotify, "NIGHTMARE BLUNT ROTATION");
    album.artists = vec!["ászka".into(), "AGENT H".into()];
    album.album = Some("秘 33".into());
    album.duration_ms = Some(97351);
    let mut single = album.clone();
    single.album = Some("NIGHTMARE BLUNT ROTATION".into());
    single.duration_ms = Some(98000);
    single.sources[0].provider = Provider::YoutubeMusic;
    let merged = deduplicate(vec![album.clone(), single.clone()]);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].sources.len(), 2);
    assert_eq!(merged[0].album.as_deref(), Some("秘 33"));
    single.title.push_str(" (Live)");
    assert_eq!(deduplicate(vec![album, single]).len(), 2);
}
