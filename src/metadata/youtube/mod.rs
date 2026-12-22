mod oembed;
mod parser;
mod playlist;
use crate::{Error, Item, Kind};
pub(crate) use oembed::oembed;
pub(crate) use playlist::playlist;
use serde_json::Value;

fn context(country: &str) -> Value {
    serde_json::json!({
        "client": {
            "clientName": "WEB_REMIX",
            "clientVersion": "1.20261210.01.00",
            "hl": "en",
            "gl": country,
        },
    })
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
    let body = serde_json::json!({
        "context": context(country),
        "query": query,
        "params": params,
    });
    let data: Value = http
        .post("https://music.youtube.com/youtubei/v1/search")
        .header("Origin", "https://music.youtube.com")
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let contents = data.get("contents").ok_or(Error::InvalidResponse)?;
    let mut rows = Vec::new();
    parser::renderers(contents, &mut rows);
    rows.into_iter()
        .take(limit as usize)
        .map(|row| parser::parse(row, kind))
        .collect()
}
