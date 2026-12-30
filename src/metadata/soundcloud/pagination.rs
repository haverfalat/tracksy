use super::Soundcloud;
use crate::Error;
use crate::metadata::json::{get_json, string};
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
                || !seen.insert(url)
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
            let mut data: Value = get_json(http.get(parsed)).await?;
            let next_href = string(&data, "/next_href");
            let page = data
                .get_mut("collection")
                .and_then(Value::as_array_mut)
                .ok_or(Error::InvalidResponse)?;
            rows.append(page);
            if limit.is_some_and(|limit| rows.len() >= limit) {
                break;
            }
            let Some(next) = next_href else {
                break;
            };
            url = next;
        }
        if let Some(limit) = limit {
            rows.truncate(limit);
        }
        Ok(rows)
    }
}
