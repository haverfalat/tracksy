use super::json::{get_json, string};
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;

pub(crate) async fn search(
    http: &reqwest::Client,
    query: &str,
    kind: Kind,
    limit: u8,
) -> Result<Vec<Item>, Error> {
    let url = match kind {
        Kind::Track => "https://api.deezer.com/search/track",
        Kind::Album => "https://api.deezer.com/search/album",
    };
    let data: Value = get_json(http.get(url).query(&[("q", query), ("limit", &limit.to_string())])).await?;
    data["data"]
        .as_array()
        .ok_or(Error::InvalidResponse)?
        .iter()
        .map(|row| parse(row, kind))
        .collect()
}

pub(crate) struct Artist {
    pub id: String,
    pub name: String,
}

/// Find the artist whose name exactly matches `name`.
pub(crate) async fn find_artist(
    http: &reqwest::Client,
    name: &str,
) -> Result<Option<Artist>, Error> {
    let data: Value = get_json(
        http.get("https://api.deezer.com/search/artist")
            .query(&[("q", name), ("limit", "25")]),
    )
    .await?;
    let wanted = super::normalize_name(name);
    Ok(data["data"]
        .as_array()
        .ok_or(Error::InvalidResponse)?
        .iter()
        .find(|row| {
            row["name"]
                .as_str()
                .is_some_and(|candidate| super::normalize_name(candidate) == wanted)
        })
        .and_then(|row| {
            Some(Artist {
                id: row["id"].as_u64()?.to_string(),
                name: row["name"].as_str()?.to_owned(),
            })
        }))
}

pub(crate) async fn lookup_isrc(
    http: &reqwest::Client,
    isrc: &str,
) -> Result<Option<Item>, Error> {
    let data: Value =
        get_json(http.get(format!("https://api.deezer.com/track/isrc:{isrc}"))).await?;
    if data.get("error").is_some() {
        return Ok(None);
    }
    Ok(parse(&data, Kind::Track).ok())
}

pub(crate) fn parse(row: &Value, kind: Kind) -> Result<Item, Error> {
    let id = row["id"]
        .as_u64()
        .ok_or(Error::InvalidResponse)?
        .to_string();
    let artwork = if kind == Kind::Track {
        "/album/cover_xl"
    } else {
        "/cover_xl"
    };
    Ok(Item {
        release_date: string(row, "/release_date").or_else(|| string(row, "/album/release_date")),
        kind,
        title: string(row, "/title").ok_or(Error::InvalidResponse)?,
        artists: vec![string(row, "/artist/name").ok_or(Error::InvalidResponse)?],
        album: string(row, "/album/title"),
        duration_ms: row["duration"].as_u64().and_then(|n| n.checked_mul(1000)),
        isrc: string(row, "/isrc"),
        artwork_url: string(row, artwork),
        sources: vec![Source {
            provider: Provider::Deezer,
            id,
            url: string(row, "/link").ok_or(Error::InvalidResponse)?,
        }],
    })
}

#[cfg(test)]
#[path = "../../tests/unit/providers/deezer.rs"]
mod tests;
