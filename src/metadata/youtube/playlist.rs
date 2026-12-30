use super::{parser, youtubei};
use crate::metadata::json::string;
use crate::{Error, Item, Kind};
use serde_json::Value;
use std::{collections::HashSet, future::Future};

async fn browse(http: &reqwest::Client, country: &str, body: Value) -> Result<Value, Error> {
    youtubei(http, "browse", country, body).await
}

fn renderer<'a>(data: &'a Value, key: &str) -> Option<&'a Value> {
    match data {
        Value::Object(map) => map
            .get(key)
            .or_else(|| map.values().find_map(|v| renderer(v, key))),
        Value::Array(values) => values.iter().find_map(|v| renderer(v, key)),
        _ => None,
    }
}

fn title(data: &Value) -> Option<String> {
    [
        "musicImmersiveHeaderRenderer",
        "musicVisualHeaderRenderer",
        "musicResponsiveHeaderRenderer",
        "musicDetailHeaderRenderer",
        "musicEditablePlaylistDetailHeaderRenderer",
        "musicHeaderRenderer",
    ]
    .iter()
    .find_map(|key| {
        renderer(data, key)?
            .pointer("/title/runs/0/text")?
            .as_str()
            .map(str::to_owned)
    })
}

pub(crate) async fn playlist(
    http: &reqwest::Client,
    id: &str,
    limit: Option<usize>,
    country: &str,
    artist: bool,
) -> Result<(Option<String>, Vec<Item>, bool), Error> {
    let browse_id = if artist || id.starts_with("MPRE") {
        id.to_owned()
    } else {
        format!("VL{id}")
    };
    let mut page = browse(http, country, serde_json::json!({"browseId":browse_id})).await?;
    let name = title(&page).or_else(|| {
        page.pointer("/microformat/microformatDataRenderer/title")?
            .as_str()
            .map(str::to_owned)
    });
    let album_artists: Vec<_> = renderer(&page, "musicResponsiveHeaderRenderer")
        .and_then(|header| header.pointer("/straplineTextOne/runs"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|run| {
            run.pointer("/navigationEndpoint/browseEndpoint/browseId")
                .and_then(Value::as_str)
                .is_some_and(|id| id.starts_with("UC"))
        })
        .filter_map(|run| run["text"].as_str().map(str::to_owned))
        .collect();
    if artist {
        let shelf = renderer(&page, "musicShelfRenderer")
            .ok_or_else(|| Error::Resolve("YouTube Music artist has no public songs".into()))?;
        page = if let Some(endpoint) = shelf.pointer("/bottomEndpoint/browseEndpoint").filter(|e| {
            e["browseId"]
                .as_str()
                .is_some_and(|id| id.starts_with("VL"))
        }) {
            let mut body = serde_json::json!({"browseId":endpoint["browseId"]});
            if let Some(params) = endpoint.get("params") {
                body["params"] = params.clone();
            }
            browse(http, country, body).await?
        } else {
            shelf.clone()
        };
    }
    let mut first = Some(page);
    let (mut items, limited) = collect(limit, |token| {
        let initial = first.take();
        async move {
            if let Some(data) = initial {
                Ok(data)
            } else {
                browse(http, country, serde_json::json!({"continuation":token})).await
            }
        }
    })
    .await?;
    if id.starts_with("MPRE") {
        for track in &mut items {
            if track.artists.is_empty() {
                track.artists.clone_from(&album_artists);
            }
        }
    }
    Ok((name, items, limited))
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
        let shelf = renderer(&data, "musicPlaylistShelfRenderer")
            .or_else(|| renderer(&data, "musicShelfRenderer"))
            .unwrap_or(&data);
        parser::renderers(shelf, &mut rows);
        items.extend(
            rows.into_iter()
                .filter_map(|row| parser::parse(row, Kind::Track).ok()),
        );
        token = continuation(shelf);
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
                if let Some(token) = string(data, path) {
                    return Some(token);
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
