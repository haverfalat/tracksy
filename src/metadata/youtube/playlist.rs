use super::{context, parser};
use crate::{Error, Item, Kind};
use serde_json::Value;
use std::{collections::HashSet, future::Future};

pub(crate) async fn playlist(
    http: &reqwest::Client,
    id: &str,
    limit: Option<usize>,
    country: &str,
) -> Result<(Vec<Item>, bool), Error> {
    collect(limit, |token| async move {
        let mut body = serde_json::json!({"context": context(country)});
        if let Some(token) = token {
            body["continuation"] = Value::String(token);
        } else {
            body["browseId"] = Value::String(format!("VL{id}"));
        }
        Ok(http
            .post("https://music.youtube.com/youtubei/v1/browse")
            .header("Origin", "https://music.youtube.com")
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    })
    .await
}

async fn collect<F, Fut>(limit: Option<usize>, mut fetch: F) -> Result<(Vec<Item>, bool), Error>
where
    F: FnMut(Option<String>) -> Fut,
    Fut: Future<Output = Result<Value, Error>>,
{
    let mut items = Vec::new();
    let mut token = None;
    let mut seen = HashSet::new();
    loop {
        let data = fetch(token).await?;
        if data.get("error").is_some() {
            return Err(Error::InvalidResponse);
        }
        let mut rows = Vec::new();
        parser::renderers(&data, &mut rows);
        items.extend(
            rows.into_iter()
                .filter_map(|row| parser::parse(row, Kind::Track).ok()),
        );
        token = continuation(&data);
        if let Some(limit) = limit
            && items.len() >= limit
        {
            let limited = items.len() > limit || token.is_some();
            items.truncate(limit);
            return Ok((items, limited));
        }
        let Some(next) = &token else {
            return Ok((items, false));
        };
        if !seen.insert(next.clone()) {
            return Err(Error::InvalidResponse);
        }
    }
}

fn continuation(data: &Value) -> Option<String> {
    match data {
        Value::Object(map) => {
            for path in [
                "/nextContinuationData/continuation",
                "/continuationCommand/token",
            ] {
                if let Some(token) = data
                    .pointer(path)
                    .and_then(Value::as_str)
                    .filter(|token| !token.is_empty())
                {
                    return Some(token.to_owned());
                }
            }
            map.values().find_map(continuation)
        }
        Value::Array(values) => values.iter().find_map(continuation),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/providers/youtube_playlist.rs"]
mod tests;
