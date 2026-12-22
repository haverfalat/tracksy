use crate::Error;
use serde_json::Value;

pub(crate) async fn oembed(
    http: &reqwest::Client,
    url: &str,
) -> Result<(String, Option<String>, Option<String>), Error> {
    let data: Value = http
        .get("https://www.youtube.com/oembed")
        .query(&[("url", url), ("format", "json")])
        .send()
        .await?
        .error_for_status()?
        .json()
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
    let artwork = data["thumbnail_url"]
        .as_str()
        .filter(|url| !url.is_empty())
        .map(str::to_owned);
    Ok((title, artist, artwork))
}
