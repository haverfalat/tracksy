use crate::Error;
use serde_json::Value;

pub(super) async fn get(
    http: &reqwest::Client,
    first: &str,
    limit: Option<usize>,
) -> Result<Vec<Value>, Error> {
    let mut next = Some(first.to_owned());
    let mut seen = Vec::new();
    let mut rows = Vec::new();
    while let Some(url) = next {
        let mut parsed = reqwest::Url::parse(&url).map_err(|_| Error::InvalidResponse)?;
        if !["http", "https"].contains(&parsed.scheme())
            || parsed.host_str() != Some("api.deezer.com")
            || seen.contains(&url)
        {
            return Err(Error::InvalidResponse);
        }
        parsed
            .set_scheme("https")
            .map_err(|_| Error::InvalidResponse)?;
        seen.push(url.clone());
        let page: Value = http
            .get(parsed)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        rows.extend(
            page["data"]
                .as_array()
                .ok_or(Error::InvalidResponse)?
                .iter()
                .cloned(),
        );
        if let Some(limit) = limit
            && rows.len() >= limit
        {
            rows.truncate(limit);
            break;
        }
        next = page["next"].as_str().map(str::to_owned);
    }
    Ok(rows)
}
