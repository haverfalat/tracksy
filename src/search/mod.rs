use crate::{Error, Item, Provider, ProviderFailure, SearchResult, deduplicate};
use futures::future::join_all;
use std::{future::Future, time::Duration};

pub(crate) async fn collect<F>(
    searches: impl IntoIterator<Item = (Provider, F)>,
    timeout: Duration,
) -> SearchResult
where
    F: Future<Output = Result<Vec<Item>, Error>>,
{
    let responses = join_all(searches.into_iter().map(|(provider, search)| async move {
        let response = tokio::time::timeout(timeout, search)
            .await
            .unwrap_or(Err(Error::SearchTimeout));
        (provider, response)
    }))
    .await;
    let mut result = SearchResult {
        items: Vec::new(),
        failures: Vec::new(),
    };
    for (provider, response) in responses {
        match response {
            Ok(items) => result.items.extend(items),
            Err(error) => result.failures.push(ProviderFailure {
                provider,
                message: error.to_string(),
            }),
        }
    }
    result.items = deduplicate(result.items);
    result
}

#[cfg(test)]
#[path = "../../tests/unit/search.rs"]
mod tests;
