use super::*;

#[test]
fn youtube_extracts_recording_metadata_and_duration() {
    let artist = serde_json::json!({"text":"Daft Punk","navigationEndpoint":{"browseEndpoint":{
            "browseEndpointContextSupportedConfigs":{"browseEndpointContextMusicConfig":{
                "pageType":"MUSIC_PAGE_TYPE_ARTIST"}}}}});
    let row = serde_json::json!({"flexColumns":[
        {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{
            "text":"One More Time","navigationEndpoint":{"watchEndpoint":{"videoId":"abc"}}
        }]}}},
        {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[artist,{"text":"5:20"}]}}}
    ]});
    let item = parse(&row, Kind::Track).unwrap();
    assert_eq!(item.title, "One More Time");
    assert_eq!(item.artists, ["Daft Punk"]);
    assert_eq!(item.duration_ms, Some(320000));
    assert_eq!(item.sources[0].url, "https://music.youtube.com/watch?v=abc");
    assert!(parse(&serde_json::json!({}), Kind::Track).is_err());
}
