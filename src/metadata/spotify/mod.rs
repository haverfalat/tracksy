mod bundle;
pub(crate) mod model;
mod session;

use crate::{Error, Item, Kind, Provider, Source};
pub(crate) use model::{Album, Artist, Track, TrackHit, gid_to_id};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use session::{HOME, Session, USER_AGENT};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

const PATHFINDER_URL: &str = "https://api-partner.spotify.com/pathfinder/v1/query";
const SPC_URL: &str = "https://spclient.wg.spotify.com";

pub(crate) fn is_valid_id(id: &str) -> bool {
    id.len() == 22 && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub(crate) fn pad_id(id: &str) -> String {
    format!("{id:0>22}")
}

pub(crate) fn track_source(id: impl Into<String>) -> Source {
    let id = id.into();
    Source {
        provider: Provider::Spotify,
        url: format!("https://open.spotify.com/track/{id}"),
        id,
    }
}

#[derive(Default)]
struct State {
    secrets: Option<BTreeMap<u32, Vec<u8>>>,
    session: Option<Session>,
    hashes: BTreeMap<String, String>,
}

#[derive(Clone, Default)]
pub(crate) struct Spotify {
    state: Arc<Mutex<State>>,
}

impl Spotify {
    pub(crate) async fn search(
        &self,
        http: &reqwest::Client,
        query: &str,
        kind: Kind,
        limit: u8,
    ) -> Result<Vec<Item>, Error> {
        if kind == Kind::Album {
            return Err(Error::UnsupportedSearch);
        }
        Ok(self
            .search_tracks(http, query, usize::from(limit))
            .await?
            .into_iter()
            .map(from_hit)
            .collect())
    }

    pub(crate) async fn find_artist(
        &self,
        http: &reqwest::Client,
        name: &str,
    ) -> Result<Option<(String, String)>, Error> {
        let wanted = super::normalize_name(name);
        for hit in self.search_tracks(http, name, 20).await? {
            if !hit
                .artists
                .iter()
                .any(|artist| super::normalize_name(artist) == wanted)
            {
                continue;
            }
            let track = self.track(http, &hit.id).await?;
            if let Some(artist) = track
                .artist
                .iter()
                .find(|artist| super::normalize_name(&artist.name) == wanted)
                && let Some(id) = gid_to_id(&artist.gid)
            {
                return Ok(Some((pad_id(&id), artist.name.clone())));
            }
        }
        Ok(None)
    }

    pub(crate) async fn track(&self, http: &reqwest::Client, id: &str) -> Result<Track, Error> {
        self.entity(http, "track", id).await
    }

    pub(crate) async fn tracks(
        &self,
        http: &reqwest::Client,
        ids: &[String],
    ) -> Result<Vec<Track>, Error> {
        use futures::{StreamExt, stream};
        let requests: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| async move { (i, self.track(http, id).await) })
            .collect();
        let mut results: Vec<_> = stream::iter(requests).buffer_unordered(4).collect().await;
        results.sort_by_key(|(i, _)| *i);
        results.into_iter().map(|(_, res)| res).collect()
    }

    pub(crate) async fn album(&self, http: &reqwest::Client, id: &str) -> Result<Album, Error> {
        self.entity(http, "album", id).await
    }

    pub(crate) async fn artist(&self, http: &reqwest::Client, id: &str) -> Result<Artist, Error> {
        self.entity(http, "artist", id).await
    }

    async fn search_tracks(
        &self,
        http: &reqwest::Client,
        query: &str,
        limit: usize,
    ) -> Result<Vec<TrackHit>, Error> {
        let value = self
            .pathfinder(
                http,
                "searchTracks",
                json!({ "searchTerm": query, "offset": 0, "limit": limit.clamp(1, 50) }),
            )
            .await?;
        let root: model::SearchRoot =
            serde_json::from_value(value).map_err(|_| Error::InvalidResponse)?;
        Ok(root
            .data
            .and_then(|d| d.search_v2)
            .and_then(|s| s.tracks_v2)
            .map(|p| p.items.into_iter().map(|i| i.item.data.into_hit()).collect())
            .unwrap_or_default())
    }

    async fn entity<T: DeserializeOwned>(
        &self,
        http: &reqwest::Client,
        kind: &str,
        id: &str,
    ) -> Result<T, Error> {
        if !is_valid_id(id) {
            return Err(Error::InvalidResponse);
        }
        let gid = model::id_to_gid(id).ok_or(Error::InvalidResponse)?;
        let url = format!("{SPC_URL}/metadata/4/{kind}/{gid}");
        let mut auth_retries = 0;
        loop {
            let session = self.session(http).await?;
            let request = http
                .get(&url)
                .header("Authorization", format!("Bearer {}", session.access_token))
                .header("Client-Token", &session.client_token)
                .header("Spotify-App-Version", &session.client_version)
                .header("App-Platform", "WebPlayer")
                .header(reqwest::header::ACCEPT, "application/json");
            let (status, body) = execute(request).await?;
            if status == 401 && auth_retries == 0 {
                auth_retries += 1;
                self.invalidate().await;
                continue;
            }
            if !(200..300).contains(&status) {
                return Err(Error::Spotify(format!("HTTP {status}: {body}")));
            }
            return serde_json::from_str(&body).map_err(|_| Error::InvalidResponse);
        }
    }

    async fn pathfinder(
        &self,
        http: &reqwest::Client,
        operation: &str,
        variables: Value,
    ) -> Result<Value, Error> {
        let mut auth_retries = 0;
        let mut rediscoveries = 0;
        loop {
            let (hash, session) =
                tokio::try_join!(self.persisted_hash(http, operation), self.session(http))?;
            let extensions = json!({ "persistedQuery": { "version": 1, "sha256Hash": hash } });
            let request = http
                .post(PATHFINDER_URL)
                .query(&[
                    ("operationName", operation),
                    ("variables", &variables.to_string()),
                    ("extensions", &extensions.to_string()),
                ])
                .header("Authorization", format!("Bearer {}", session.access_token))
                .header("Client-Token", &session.client_token)
                .header("Spotify-App-Version", &session.client_version)
                .header("App-Platform", "WebPlayer")
                .header(reqwest::header::REFERER, format!("{HOME}/"))
                .header(reqwest::header::ORIGIN, HOME)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .header(reqwest::header::CONTENT_LENGTH, "0")
                .body(Vec::new());
            let (status, body) = execute(request).await?;
            if status == 401 && auth_retries == 0 {
                auth_retries += 1;
                self.invalidate().await;
                continue;
            }
            if matches!(status, 400 | 404)
                && body.contains("PersistedQuery")
                && rediscoveries == 0
            {
                rediscoveries += 1;
                self.state.lock().await.hashes.remove(operation);
                continue;
            }
            if !(200..300).contains(&status) {
                return Err(Error::Spotify(format!("HTTP {status}: {body}")));
            }
            let value: Value =
                serde_json::from_str(&body).map_err(|_| Error::InvalidResponse)?;
            if value.get("errors").is_some_and(|e| !e.is_null()) {
                return Err(Error::Spotify(value["errors"].to_string()));
            }
            return Ok(value);
        }
    }

    async fn session(&self, http: &reqwest::Client) -> Result<Session, Error> {
        let (secrets, fresh) = {
            let mut state = self.state.lock().await;
            if let Some(session) = state.session.as_ref().filter(|s| s.is_fresh()) {
                return Ok(session.clone());
            }
            let secrets = state
                .secrets
                .get_or_insert_with(session::bundled_secrets)
                .clone();
            (secrets, state.session.is_none())
        };
        let session = match session::fetch(http, &secrets).await {
            Ok(session) => session,
            Err(_) if fresh => {
                let mut refreshed = secrets;
                session::refresh_secrets(http, &mut refreshed).await;
                let fetched = session::fetch(http, &refreshed).await?;
                self.state.lock().await.secrets = Some(refreshed);
                fetched
            }
            Err(err) => return Err(err),
        };
        self.state.lock().await.session = Some(session.clone());
        Ok(session)
    }

    async fn invalidate(&self) {
        self.state.lock().await.session = None;
    }

    async fn persisted_hash(
        &self,
        http: &reqwest::Client,
        operation: &str,
    ) -> Result<String, Error> {
        if let Some(hash) = self.state.lock().await.hashes.get(operation).cloned() {
            return Ok(hash);
        }
        let html = http
            .get(HOME)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .send()
            .await?
            .text()
            .await?;
        let pack = bundle::script_src(&html, "web-player/web-player")
            .ok_or_else(|| Error::Spotify(format!("persisted query hash unavailable for {operation}")))?;
        let (base, _) = pack
            .rsplit_once('/')
            .ok_or_else(|| Error::Spotify(format!("invalid web player script URL: {pack}")))?;
        let pack_js = http
            .get(pack)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .send()
            .await?
            .text()
            .await?;
        use futures::{StreamExt, stream};
        let chunks = bundle::chunk_files(&pack_js);
        let mut fetches = stream::iter(chunks.into_iter().map(|chunk| {
            let url = format!("{base}/{chunk}");
            async move {
                let response = http
                    .get(url)
                    .header(reqwest::header::USER_AGENT, USER_AGENT)
                    .send()
                    .await
                    .ok()?;
                let text = response.text().await.ok()?;
                bundle::operation_hash(&text, operation)
            }
        }))
        .buffer_unordered(8);
        while let Some(found) = fetches.next().await {
            if let Some(hash) = found {
                self.state
                    .lock()
                    .await
                    .hashes
                    .insert(operation.to_owned(), hash.clone());
                return Ok(hash);
            }
        }
        Err(Error::Spotify(format!(
            "persisted query hash unavailable for {operation}"
        )))
    }
}

async fn execute(request: reqwest::RequestBuilder) -> Result<(u16, String), Error> {
    let request = request.header(reqwest::header::USER_AGENT, USER_AGENT);
    let mut wait = Duration::from_millis(800);
    for attempt in 0..4 {
        let response = request
            .try_clone()
            .ok_or_else(|| Error::Spotify("request body not cloneable".into()))?
            .send()
            .await?;
        let status = response.status().as_u16();
        let retryable = status == 429 || status >= 500;
        let text = response.text().await?;
        if !retryable || attempt == 3 {
            return Ok((status, text));
        }
        tokio::time::sleep(wait).await;
        wait *= 2;
    }
    unreachable!()
}

fn from_hit(hit: TrackHit) -> Item {
    Item {
        release_date: None,
        kind: Kind::Track,
        title: hit.name,
        artists: hit.artists,
        album: hit.album,
        duration_ms: hit.duration_ms.map(u64::from),
        isrc: None,
        artwork_url: hit.cover_url,
        sources: vec![track_source(hit.id)],
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/providers/spotify.rs"]
mod tests;
