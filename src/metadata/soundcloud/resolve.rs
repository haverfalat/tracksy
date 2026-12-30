use super::Soundcloud;
use crate::Error;
use crate::metadata::json::get_json;
use futures::{StreamExt, stream};
use serde_json::Value;

impl Soundcloud {
    /// Resolve any SoundCloud permalink, including tracks and sets, to its API object.
    pub(crate) async fn resolve_url(
        &self,
        http: &reqwest::Client,
        url: &str,
    ) -> Result<Value, Error> {
        let id = self.client_id(http).await?;
        get_json(
            http.get("https://api-v2.soundcloud.com/resolve")
                .query(&[("url", url), ("client_id", id)]),
        )
        .await
    }

    /// Fetch full track objects. Playlist resolution can return shallow entries for
    /// tracks beyond the first few, so those IDs are looked up here.
    pub(crate) async fn tracks(
        &self,
        http: &reqwest::Client,
        ids: &[u64],
    ) -> Result<Vec<Value>, Error> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let client_id = self.client_id(http).await?;
        let requests: Vec<_> = ids
            .chunks(50)
            .map(|chunk| async move {
                let ids = chunk
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                get_json::<Vec<Value>>(
                    http.get("https://api-v2.soundcloud.com/tracks")
                        .query(&[("ids", ids.as_str()), ("client_id", client_id)]),
                )
                .await
            })
            .collect();
        let fetched: Vec<Result<Vec<Value>, Error>> =
            stream::iter(requests).buffer_unordered(4).collect().await;
        let mut tracks = Vec::new();
        for chunk in fetched {
            tracks.extend(chunk?);
        }
        Ok(tracks)
    }
}
