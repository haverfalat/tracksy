use tracksy::{
    SourcePlatform,
    resolve::{Link, ResourceKind},
};

#[test]
fn decodes_localized_spotify_deezer_and_uri_links() {
    for input in [
        "https://open.spotify.com/intl-hu/album/2noRn2Aes5aoNVsU6iWThc?si=test",
        "spotify:album:2noRn2Aes5aoNVsU6iWThc",
    ] {
        let link = Link::parse(input).unwrap();
        assert_eq!(link.platform, SourcePlatform::Spotify);
        assert_eq!(link.kind, ResourceKind::Album);
        assert_eq!(link.id, "2noRn2Aes5aoNVsU6iWThc");
    }
    let link = Link::parse("https://www.deezer.com/en/artist/27").unwrap();
    assert_eq!(link.kind, ResourceKind::Artist);
    assert_eq!(link.id, "27");
}

#[test]
fn parses_soundcloud_tracks_and_sets() {
    let track =
        Link::parse("https://soundcloud.com/mateuszzs/aszka-70mg-2?in=mateuszzs/sets/aszka-snm")
            .unwrap();
    assert_eq!(track.platform, SourcePlatform::Soundcloud);
    assert_eq!(track.kind, ResourceKind::Track);
    assert_eq!(track.id, "aszka-70mg-2");

    let set = Link::parse("https://soundcloud.com/mateuszzs/sets/panaxia").unwrap();
    assert_eq!(set.platform, SourcePlatform::Soundcloud);
    assert_eq!(set.kind, ResourceKind::Album);
    assert_eq!(set.id, "panaxia");

    let private_track =
        Link::parse("https://soundcloud.com/kattosx/turnup-demo/s-8rgwynzZqhQ").unwrap();
    assert_eq!(private_track.kind, ResourceKind::Track);
    assert_eq!(private_track.id, "turnup-demo");

    let private_set = Link::parse("https://soundcloud.com/user/sets/album/s-token123").unwrap();
    assert_eq!(private_set.kind, ResourceKind::Album);
    assert_eq!(private_set.id, "album");
}

#[test]
fn parses_youtube_tracks_and_playlists() {
    let track = Link::parse("https://www.youtube.com/watch?v=tuTaMiPJyco").unwrap();
    assert_eq!(track.platform, SourcePlatform::YoutubeMusic);
    assert_eq!(track.kind, ResourceKind::Track);
    assert_eq!(track.id, "tuTaMiPJyco");

    let album = Link::parse(
        "https://www.youtube.com/watch?v=tuTaMiPJyco&list=OLAK5uy_m4eXRdwTfvcfPeh2uoScSXm-cKbGdr7ow",
    )
    .unwrap();
    assert_eq!(album.kind, ResourceKind::Album);
    assert_eq!(album.id, "OLAK5uy_m4eXRdwTfvcfPeh2uoScSXm-cKbGdr7ow");

    let playlist = Link::parse("https://music.youtube.com/playlist?list=PLabc123").unwrap();
    assert_eq!(playlist.kind, ResourceKind::Playlist);
    assert_eq!(playlist.id, "PLabc123");

    let radio =
        Link::parse("https://www.youtube.com/watch?v=tuTaMiPJyco&list=RDtuTaMiPJyco").unwrap();
    assert_eq!(radio.kind, ResourceKind::Track);
    assert_eq!(radio.id, "tuTaMiPJyco");
}

#[test]
fn parses_public_collection_and_share_formats() {
    use ResourceKind::*;
    for (url, kind, id) in [
        (
            "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M",
            Playlist,
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "spotify:user:example:playlist:37i9dQZF1DXcBWIGoYBM5M",
            Playlist,
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "https://open.spotify.com/embed/playlist/37i9dQZF1DXcBWIGoYBM5M?si=xyz",
            Playlist,
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "https://open.spotify.com/album/3dzwayfKJFk9mNM63fA3HO",
            Album,
            "3dzwayfKJFk9mNM63fA3HO",
        ),
        (
            "https://music.youtube.com/browse/MPREb_K8qWMWVqXGi",
            Album,
            "MPREb_K8qWMWVqXGi",
        ),
        (
            "https://music.youtube.com/browse/VLPLabc",
            Playlist,
            "PLabc",
        ),
        (
            "https://music.youtube.com/channel/UCabc?si=xyz",
            Artist,
            "UCabc",
        ),
        ("https://music.youtube.com/browse/UCabc", Artist, "UCabc"),
        (
            "https://youtube.com/@example.music/videos",
            Artist,
            "@example.music",
        ),
        (
            "https://m.youtube.com/shorts/tuTaMiPJyco",
            Track,
            "tuTaMiPJyco",
        ),
        ("https://youtu.be/tuTaMiPJyco?si=test", Track, "tuTaMiPJyco"),
        ("https://soundcloud.com/mateuszzs", Artist, "mateuszzs"),
        ("https://www.deezer.com/en/playlist/123", Playlist, "123"),
        (
            "https://music.apple.com/us/album/discovery/697194953?i=697195462",
            Track,
            "697195462",
        ),
        (
            "https://music.apple.com/us/artist/daft-punk/5468295",
            Artist,
            "5468295",
        ),
        (
            "https://musicbrainz.org/recording/b9ad642e-b012-41c7-b72a-42cf4911f9ff",
            Track,
            "b9ad642e-b012-41c7-b72a-42cf4911f9ff",
        ),
        (
            "https://musicbrainz.org/release/9c7a7669-b43a-3323-906b-c3f0bedc10c9",
            Album,
            "9c7a7669-b43a-3323-906b-c3f0bedc10c9",
        ),
        (
            "https://musicbrainz.org/artist/6f1a58bf-9b1b-49cf-a44a-6cefad7ae04f",
            Artist,
            "6f1a58bf-9b1b-49cf-a44a-6cefad7ae04f",
        ),
    ] {
        let link = Link::parse(url).unwrap();
        assert_eq!((link.kind, link.id.as_str()), (kind, id), "{url}");
    }
}

#[test]
fn rejects_untrusted_hosts_invalid_identifiers_and_unsupported_collections() {
    for input in [
        "http://open.spotify.com/track/2R7N5t4JgU0guNgJDISxqn",
        "https://open.spotify.com.attacker.test/track/2R7N5t4JgU0guNgJDISxqn",
        "https://open.spotify.com/track/bad",
        "spotify:playlist:bad",
        "https://music.youtube.com/browse/VL",
        "https://music.youtube.com/watch?v=abc%26list%3Dfoo",
        "https://music.youtube.com/playlist?list=RDabc",
        "https://music.apple.com/us/album/discovery/nope",
        "https://www.deezer.com/album/invalid",
        "https://user@www.deezer.com/track/123",
        "https://soundcloud.com/user/track/recommended",
        "https://musicbrainz.org/recording/not-a-uuid",
    ] {
        assert!(Link::parse(input).is_err(), "must reject {input}");
    }
}

#[tokio::test]
async fn enrichment_without_new_sources_preserves_the_original_track() {
    let client = tracksy::Tracksy::with_timeout(std::time::Duration::from_nanos(1)).unwrap();
    let mut tracks: Vec<tracksy::Item> =
        serde_json::from_str(include_str!("fixtures/dedup/aszka.json")).unwrap();
    let track = tracks.remove(0);
    let sources = track.sources.clone();
    let enriched = client.enrich_track(track, "US").await.unwrap();
    assert_eq!(enriched.sources, sources);
}
