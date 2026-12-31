mod oembed;
mod parser;
mod playlist;
use super::json::get_json;
use crate::{Error, Item, Kind};
pub(crate) use oembed::oembed;
pub(crate) use parser::split_upload_title;
pub(crate) use playlist::playlist;
use serde_json::Value;

pub(super) async fn youtubei(
    http: &reqwest::Client,
    endpoint: &str,
    country: &str,
    mut body: Value,
) -> Result<Value, Error> {
    body["context"] = serde_json::json!({
        "client": {
            "clientName": "WEB_REMIX",
            "clientVersion": "1.20261210.01.00",
            "hl": "en",
            "gl": country,
        },
    });
    get_json(
        http.post(format!("https://music.youtube.com/youtubei/v1/{endpoint}"))
            .header("Origin", "https://music.youtube.com")
            .json(&body),
    )
    .await
}

pub(crate) async fn search(
    http: &reqwest::Client,
    query: &str,
    kind: Kind,
    limit: u8,
    country: &str,
) -> Result<Vec<Item>, Error> {
    let params = if kind == Kind::Track {
        "EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D"
    } else {
        "EgWKAQIYAWoKEAkQBRAKEAMQBA%3D%3D"
    };
    let data = youtubei(
        http,
        "search",
        country,
        serde_json::json!({ "query": query, "params": params }),
    )
    .await?;
    let contents = data.get("contents").ok_or(Error::InvalidResponse)?;
    let mut rows = Vec::new();
    parser::renderers(contents, &mut rows);
    rows.into_iter()
        .take(limit as usize)
        .map(|row| parser::parse(row, kind))
        .collect()
}
