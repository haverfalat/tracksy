use crate::Error;
use crate::metadata::json::{get_json, string};
use serde_json::Value;

pub(crate) async fn oembed(
    http: &reqwest::Client,
    url: &str,
) -> Result<(String, Option<String>, Option<String>), Error> {
    let data: Value = get_json(
        http.get("https://www.youtube.com/oembed")
            .query(&[("url", url), ("format", "json")]),
    )
    .await?;
    let title = data["title"]
        .as_str()
        .filter(|title| !title.trim().is_empty())
        .ok_or(Error::InvalidResponse)?
        .to_owned();
    let artist = data["author_name"]
        .as_str()
        .map(|name| name.trim_end_matches(" - Topic").trim().to_owned())
        .filter(|name| !name.is_empty());
    let artwork = string(&data, "/thumbnail_url");
    Ok((title, artist, artwork))
}
