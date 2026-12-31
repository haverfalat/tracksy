use super::{Soundcloud, User, parse_playable};
use crate::{Error, Item, Kind};
use serde_json::Value;

impl Soundcloud {
    /// Find a SoundCloud user whose username or permalink exactly matches `name`.
    pub(crate) async fn find_user(
        &self,
        http: &reqwest::Client,
        name: &str,
    ) -> Result<Option<User>, Error> {
        let mut url = reqwest::Url::parse("https://api-v2.soundcloud.com/search/users")
            .map_err(|_| Error::InvalidResponse)?;
        url.query_pairs_mut()
            .append_pair("q", name)
            .append_pair("limit", "25");
        let rows = self.paginate(http, url.to_string(), Some(25)).await?;
        let wanted = crate::metadata::normalize_name(name);
        Ok(rows
            .iter()
            .find(|row| {
                ["username", "permalink"].iter().any(|field| {
                    row[*field]
                        .as_str()
                        .is_some_and(|value| crate::metadata::normalize_name(value) == wanted)
                })
            })
            .and_then(|row| {
                Some(User {
                    id: row["id"].as_u64()?,
                    username: row["username"].as_str()?.to_owned(),
                })
            }))
    }

    /// Uploaded tracks for a user, newest first.
    pub(crate) async fn user_tracks(
        &self,
        http: &reqwest::Client,
        user_id: u64,
        limit: Option<usize>,
    ) -> Result<Vec<Item>, Error> {
        let url = format!("https://api-v2.soundcloud.com/users/{user_id}/tracks?limit=200");
        let rows = self.paginate(http, url, limit).await?;
        Ok(rows
            .iter()
            .filter_map(|row| parse_playable(row, Kind::Track))
            .collect())
    }

    /// Playlists (sets) or albums owned by a user.
    pub(crate) async fn user_collections(
        &self,
        http: &reqwest::Client,
        user_id: u64,
        albums: bool,
        limit: Option<usize>,
    ) -> Result<Vec<Value>, Error> {
        let path = if albums { "albums" } else { "playlists" };
        let url = format!("https://api-v2.soundcloud.com/users/{user_id}/{path}?limit=200");
        self.paginate(http, url, limit).await
    }
}
