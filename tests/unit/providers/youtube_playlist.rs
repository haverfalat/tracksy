use super::*;
use serde_json::json;

fn page(id: &str, next: Option<&str>) -> Value {
    json!({"contents": [{"musicResponsiveListItemRenderer": {
        "flexColumns": [
            {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":id,"navigationEndpoint":{"watchEndpoint":{"videoId":id}}}]}}},
            {"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":"1:00"}]}}}
        ]
    }}], "continuations": next.map(|token| json!([{"nextContinuationData":{"continuation":token}}]))})
}

#[tokio::test]
async fn follows_continuations_and_preserves_order() {
    let mut calls = Vec::new();
    let (items, limited) = collect(None, |token| {
        calls.push(token.clone());
        std::future::ready(Ok(if token.is_none() {
            page("one", Some("next"))
        } else {
            page("two", None)
        }))
    })
    .await
    .unwrap();
    assert_eq!(calls, [None, Some("next".into())]);
    assert_eq!(
        items
            .iter()
            .map(|item| item.title.as_str())
            .collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert!(!limited);
}

#[tokio::test]
async fn reports_an_unfetched_page_when_a_limit_is_reached() {
    let mut calls = 0;
    let (items, limited) = collect(Some(1), |_| {
        calls += 1;
        std::future::ready(Ok(page("one", Some("next"))))
    })
    .await
    .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(calls, 1);
    assert!(limited);
}

#[tokio::test]
async fn rejects_repeated_continuations() {
    assert!(
        collect(None, |_| std::future::ready(Ok(page("one", Some("same")))))
            .await
            .is_err()
    );
}

#[test]
fn reads_append_action_continuations() {
    let data = json!({"onResponseReceivedActions":[{"appendContinuationItemsAction":{"continuationItems":[{"continuationItemRenderer":{"continuationEndpoint":{"continuationCommand":{"token":"next"}}}}]}}]});
    assert_eq!(continuation(&data).as_deref(), Some("next"));
}

#[tokio::test]
async fn album_shelf_excludes_recommendations_and_their_continuations() {
    let album = json!({
        "header":{"musicResponsiveHeaderRenderer":{"title":{"runs":[{"text":"An EP"}]}}},
        "contents":[
            {"musicShelfRenderer":page("song",None)},
            {"musicCarouselShelfRenderer":page("unrelated",Some("next"))}
        ]
    });
    assert_eq!(title(&album).as_deref(), Some("An EP"));
    let (tracks, limited) = collect(None, |_| std::future::ready(Ok(album.clone())))
        .await
        .unwrap();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].title, "song");
    assert!(!limited);
}
