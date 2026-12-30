use crate::Error;
use crate::metadata::json::get_json;
use serde_json::Value;
use std::collections::HashSet;

pub(super) async fn get(
    http: &reqwest::Client,
    first: &str,
    limit: Option<usize>,
) -> Result<(Vec<Value>, bool), Error> {
    let mut next = Some(first.to_owned());
    let mut seen = HashSet::new();
    let mut rows = Vec::new();
    while let Some(url) = next {
        let mut parsed = reqwest::Url::parse(&url).map_err(|_| Error::InvalidResponse)?;
        if !["http", "https"].contains(&parsed.scheme())
            || parsed.host_str() != Some("api.deezer.com")
            || !seen.insert(url)
        {
            return Err(Error::InvalidResponse);
        }
        parsed
            .set_scheme("https")
            .map_err(|_| Error::InvalidResponse)?;
        let mut page: Value = get_json(http.get(parsed)).await?;
        if page.get("error").is_some() {
            return Err(Error::Resolve("Deezer could not resolve the link".into()));
        }
        let next_url = page["next"].as_str().map(str::to_owned);
        let data = page
            .get_mut("data")
            .and_then(Value::as_array_mut)
            .ok_or(Error::InvalidResponse)?;
        rows.append(data);
        if let Some(limit) = limit
            && rows.len() >= limit
        {
            let limited = rows.len() > limit || next_url.is_some();
            rows.truncate(limit);
            return Ok((rows, limited));
        }
        next = next_url;
    }
    Ok((rows, false))
}
