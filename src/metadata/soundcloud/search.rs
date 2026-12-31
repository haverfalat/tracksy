use super::{Soundcloud, parse_playable};
use crate::metadata::json::get_json;
use crate::{Error, Item, Kind};
use serde_json::Value;

impl Soundcloud {
    /// Search tracks and return as many matches as the cap allows.
    pub(crate) async fn search_tracks(
        &self,
        http: &reqwest::Client,
        query: &str,
        limit: usize,
    ) -> Result<Vec<Item>, Error> {
        let mut url = reqwest::Url::parse("https://api-v2.soundcloud.com/search/tracks")
            .map_err(|_| Error::InvalidResponse)?;
        url.query_pairs_mut()
            .append_pair("q", query)
            .append_pair("limit", &limit.min(200).to_string());
        let rows = self.paginate(http, url.to_string(), Some(limit)).await?;
        Ok(rows
            .iter()
            .filter_map(|row| parse_playable(row, Kind::Track))
            .collect())
    }

    pub(crate) async fn search(
        &self,
        http: &reqwest::Client,
        query: &str,
        kind: Kind,
        limit: u8,
    ) -> Result<Vec<Item>, Error> {
        let id = self.client_id(http).await?;
        let path = if kind == Kind::Track {
            "tracks"
        } else {
            "albums"
        };
        let data: Value = get_json(
            http.get(format!("https://api-v2.soundcloud.com/search/{path}"))
                .query(&[
                    ("q", query),
                    ("limit", &limit.to_string()),
                    ("client_id", id),
                ]),
        )
        .await?;
        Ok(data["collection"]
            .as_array()
            .ok_or(Error::InvalidResponse)?
            .iter()
            .filter_map(|row| parse_playable(row, kind))
            .collect())
    }
}
