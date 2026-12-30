use super::json::{get_json, string};
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;

pub(crate) async fn search(
    http: &reqwest::Client,
    query: &str,
    kind: Kind,
    limit: u8,
    country: &str,
) -> Result<Vec<Item>, Error> {
    let entity = if kind == Kind::Track { "song" } else { "album" };
    let data: Value = get_json(http.get("https://itunes.apple.com/search").query(&[
        ("term", query),
        ("entity", entity),
        ("limit", &limit.to_string()),
        ("country", country),
        ("media", "music"),
    ]))
    .await?;
    data["results"]
        .as_array()
        .ok_or(Error::InvalidResponse)?
        .iter()
        .map(|row| parse(row, kind))
        .collect()
}

pub(crate) fn parse(row: &Value, kind: Kind) -> Result<Item, Error> {
    let (id_field, title, url) = match kind {
        Kind::Track => ("trackId", "/trackName", "/trackViewUrl"),
        Kind::Album => ("collectionId", "/collectionName", "/collectionViewUrl"),
    };
    let id = row[id_field]
        .as_u64()
        .ok_or(Error::InvalidResponse)?
        .to_string();
    let release_date = string(row, "/releaseDate").map(|mut date| {
        if let Some(idx) = date.find('T') {
            date.truncate(idx);
        }
        date
    });
    Ok(Item {
        release_date,
        kind,
        title: string(row, title).ok_or(Error::InvalidResponse)?,
        artists: vec![string(row, "/artistName").ok_or(Error::InvalidResponse)?],
        album: string(row, "/collectionName"),
        duration_ms: row["trackTimeMillis"].as_u64(),
        isrc: string(row, "/isrc"),
        artwork_url: string(row, "/artworkUrl100")
            .map(|url| url.replace("/100x100bb.", "/1200x1200bb.")),
        sources: vec![Source {
            provider: Provider::Itunes,
            id,
            url: string(row, url).ok_or(Error::InvalidResponse)?,
        }],
    })
}
