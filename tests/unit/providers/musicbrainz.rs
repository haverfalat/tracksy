use super::*;
use serde_json::json;

#[test]
fn validates_mbids() {
    assert!(is_valid_mbid("b9ad642e-b012-41c7-b72a-42cf4911f9ff"));
    assert!(!is_valid_mbid("not-a-uuid"));
    assert!(!is_valid_mbid("b9ad642eb01241c7b72a42cf4911f9ff"));
}

#[test]
fn parses_recording_with_isrc_release_and_url_relations() {
    let row = json!({
        "id": "b9ad642e-b012-41c7-b72a-42cf4911f9ff",
        "title": "Blinding Lights",
        "length": 200040,
        "first-release-date": "2019-11-29",
        "isrcs": ["USUG11904206"],
        "artist-credit": [
            { "name": "The Weeknd", "artist": { "name": "The Weeknd" } }
        ],
        "releases": [
            { "id": "9c7a7669-b43a-3323-906b-c3f0bedc10c9", "title": "After Hours", "date": "2020-03-20" }
        ],
        "relations": [
            { "url": { "resource": "https://open.spotify.com/track/0VjIjW4GlUZAMYd2vXMi3b" } },
            { "url": { "resource": "https://www.deezer.com/track/815628092" } }
        ]
    });
    let item = parse_recording(&row, None).unwrap();
    assert_eq!(item.title, "Blinding Lights");
    assert_eq!(item.artists, ["The Weeknd"]);
    assert_eq!(item.album.as_deref(), Some("After Hours"));
    assert_eq!(item.duration_ms, Some(200040));
    assert_eq!(item.isrc.as_deref(), Some("USUG11904206"));
    assert_eq!(item.release_date.as_deref(), Some("2019-11-29"));
    assert_eq!(
        item.artwork_url.as_deref(),
        Some("https://coverartarchive.org/release/9c7a7669-b43a-3323-906b-c3f0bedc10c9/front-500")
    );
    assert_eq!(item.sources.len(), 3);
    assert_eq!(item.sources[0].provider, Provider::Musicbrainz);
    assert_eq!(item.sources[1].provider, Provider::Spotify);
    assert_eq!(item.sources[2].provider, Provider::Deezer);
}
