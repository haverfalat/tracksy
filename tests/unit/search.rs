use super::*;
use crate::{Kind, Source};
use futures::{FutureExt, future};

#[tokio::test(start_paused = true)]
async fn returns_completed_results_when_another_provider_stalls() {
    let item = Item {
        release_date: None,
        kind: Kind::Track,
        title: "Song".into(),
        artists: vec!["Artist".into()],
        album: None,
        duration_ms: None,
        isrc: None,
        artwork_url: None,
        sources: vec![Source {
            provider: Provider::Deezer,
            id: "1".into(),
            url: "https://example.com".into(),
        }],
    };
    let searches = [
        (Provider::Spotify, future::pending().boxed()),
        (Provider::Deezer, future::ready(Ok(vec![item])).boxed()),
    ];
    let start = tokio::time::Instant::now();
    let budget = Duration::from_millis(2700);
    let result = collect(searches, budget).await;

    assert_eq!(start.elapsed(), budget);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].title, "Song");
    assert_eq!(result.failures.len(), 1);
    assert_eq!(result.failures[0].provider, Provider::Spotify);
    assert_eq!(result.failures[0].message, Error::SearchTimeout.to_string());
}
