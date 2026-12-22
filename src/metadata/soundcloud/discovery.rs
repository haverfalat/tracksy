use crate::Error;
use futures::stream::{FuturesUnordered, StreamExt};

pub(super) async fn discover(http: &reqwest::Client) -> Result<String, Error> {
    let html = http
        .get("https://soundcloud.com")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let urls: Vec<String> = html
        .split("src=\"")
        .skip(1)
        .filter_map(|part| {
            let url = part.split('"').next().unwrap_or_default();
            (url.starts_with("https://a-v2.sndcdn.com/") && url.ends_with(".js"))
                .then(|| url.to_owned())
        })
        .collect();
    let mut pending = FuturesUnordered::new();
    for url in urls.into_iter().rev() {
        pending.push(async move {
            let js = http
                .get(url)
                .send()
                .await
                .ok()?
                .error_for_status()
                .ok()?
                .text()
                .await
                .ok()?;
            let tail = js.split("client_id:\"").nth(1)?;
            let id = tail.split('"').next().unwrap_or_default();
            (id.len() == 32 && id.bytes().all(|c| c.is_ascii_alphanumeric())).then(|| id.to_owned())
        });
    }
    while let Some(found) = pending.next().await {
        if let Some(id) = found {
            return Ok(id);
        }
    }
    Err(Error::InvalidResponse)
}
