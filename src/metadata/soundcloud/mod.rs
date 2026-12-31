mod catalog;
mod discovery;
mod pagination;
mod parser;
mod resolve;
mod search;
use crate::Error;
pub(crate) use parser::{parse, parse_playable};

#[derive(Clone, Default)]
pub(crate) struct Soundcloud {
    client_id: std::sync::Arc<tokio::sync::OnceCell<String>>,
}

#[derive(Debug, Clone)]
pub(crate) struct User {
    pub id: u64,
    pub username: String,
}

impl Soundcloud {
    async fn client_id(&self, http: &reqwest::Client) -> Result<&str, Error> {
        let id = self
            .client_id
            .get_or_try_init(|| discovery::discover(http))
            .await?;
        Ok(id.as_str())
    }
}
