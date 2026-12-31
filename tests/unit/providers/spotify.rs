use super::*;

#[test]
fn maps_search_metadata_to_shared_schema() {
    let hit = serde_json::from_value(serde_json::json!({
        "id":"abc", "uri":"spotify:track:abc", "name":"Song",
        "artists":["Artist"], "album":"Album", "duration_ms":320357,
        "cover_url":"https://example.com/cover.jpg"
    }))
    .unwrap();
    let item = from_hit(hit);
    assert_eq!(item.title, "Song");
    assert_eq!(item.artists, ["Artist"]);
    assert_eq!(item.album.as_deref(), Some("Album"));
    assert_eq!(item.duration_ms, Some(320357));
    assert_eq!(item.sources[0].url, "https://open.spotify.com/track/abc");
}

#[tokio::test]
async fn album_search_reports_unsupported_without_starting_client() {
    let spotify = Spotify::default();
    let http = reqwest::Client::new();
    assert!(matches!(
        spotify.search(&http, "Discovery", Kind::Album, 5).await,
        Err(Error::UnsupportedSearch)
    ));
    assert!(spotify.state.lock().await.session.is_none());
}
