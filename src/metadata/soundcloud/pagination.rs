use super::Soundcloud;
use crate::Error;
use serde_json::Value;

impl Soundcloud {
    /// Walk a SoundCloud v2 collection endpoint, following `next_href` until it runs out.
    pub(super) async fn paginate(
        &self,
        http: &reqwest::Client,
        mut url: String,
        limit: Option<usize>,
    ) -> Result<Vec<Value>, Error> {
        let client_id = self.client_id(http).await?;
        let mut rows = Vec::new();
        let mut seen = std::collections::HashSet::new();
        loop {
            let mut parsed = reqwest::Url::parse(&url).map_err(|_| Error::InvalidResponse)?;
            if parsed.scheme() != "https"
                || parsed.host_str() != Some("api-v2.soundcloud.com")
                || !seen.insert(url.clone())
            {
                return Err(Error::InvalidResponse);
            }
            let pairs: Vec<_> = parsed
                .query_pairs()
                .filter(|(key, _)| key != "client_id")
                .map(|(key, value)| (key.into_owned(), value.into_owned()))
                .collect();
            parsed.set_query(None);
            parsed
                .query_pairs_mut()
                .extend_pairs(pairs)
                .append_pair("client_id", client_id);
            let data: Value = http
                .get(parsed)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            let page = data["collection"]
                .as_array()
                .ok_or(Error::InvalidResponse)?;
            rows.extend(page.iter().cloned());
            if limit.is_some_and(|limit| rows.len() >= limit) {
                break;
            }
            match data["next_href"].as_str() {
                Some(next) if !next.is_empty() => url = next.to_owned(),
                _ => break,
            }
        }
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }
}
