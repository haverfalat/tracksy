use super::*;

fn track(id: u64, title: &str, artist: &str, album: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "kind": "track",
        "id": id,
        "title": title,
        "duration": 120000,
        "permalink_url": format!("https://soundcloud.com/user/{title}"),
        "user": {"username": "user"},
        "publisher_metadata": {
            "artist": artist,
            "album_title": album,
        },
    })
}

#[tokio::test]
async fn expands_fully_resolved_playlists_into_an_album() {
    let data = serde_json::json!({
        "kind": "playlist",
        "title": "Panaxia",
        "tracks": [
            track(1, "ászka - xia", "ászka", None),
            track(2, "ászka - mechanix", "ászka", None),
        ],
    });
    let resolved = from_data(&reqwest::Client::new(), &Soundcloud::default(), &data, None)
        .await
        .unwrap();
    assert_eq!(resolved.title, "Panaxia");
    assert_eq!(resolved.kind, ResourceKind::Album);
    assert_eq!(resolved.tracks.len(), 2);
    assert_eq!(resolved.tracks[0].album.as_deref(), Some("Panaxia"));
    assert_eq!(
        resolved.tracks[0].sources[0].provider,
        crate::Provider::Soundcloud
    );
    assert!(!resolved.limited);
}

#[tokio::test]
async fn expands_a_single_track() {
    let data = track(7, "turnup", "Kattos", None);
    let resolved = from_data(&reqwest::Client::new(), &Soundcloud::default(), &data, None)
        .await
        .unwrap();
    assert_eq!(resolved.kind, ResourceKind::Track);
    assert_eq!(resolved.tracks.len(), 1);
    assert_eq!(resolved.tracks[0].artists, ["Kattos"]);
}

#[tokio::test]
async fn stops_at_the_track_limit() {
    let data = serde_json::json!({
        "kind": "playlist",
        "title": "Set",
        "tracks": [
            track(1, "one", "artist", None),
            track(2, "two", "artist", None),
            track(3, "three", "artist", None),
        ],
    });
    let resolved = from_data(
        &reqwest::Client::new(),
        &Soundcloud::default(),
        &data,
        Some(2),
    )
    .await
    .unwrap();
    assert_eq!(resolved.tracks.len(), 2);
    assert!(resolved.limited);
}
