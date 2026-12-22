use crate::Error;

pub(super) async fn discover(http: &reqwest::Client) -> Result<String, Error> {
    let html = http
        .get("https://soundcloud.com")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    for part in html
        .split("src=\"")
        .skip(1)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let url = part.split('"').next().unwrap_or_default();
        if !url.starts_with("https://a-v2.sndcdn.com/") || !url.ends_with(".js") {
            continue;
        }
        let js = http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        if let Some(tail) = js.split("client_id:\"").nth(1) {
            let id = tail.split('"').next().unwrap_or_default();
            if id.len() == 32 && id.bytes().all(|c| c.is_ascii_alphanumeric()) {
                return Ok::<_, Error>(id.to_owned());
            }
        }
    }
    Err(Error::InvalidResponse)
}
