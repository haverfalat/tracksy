use crate::metadata::json::string;
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;

pub(crate) fn parse(
    row: &Value,
    kind: Kind,
    album: Option<&str>,
    artwork: Option<&str>,
) -> Result<Item, Error> {
    let id = row["id"]
        .as_u64()
        .ok_or(Error::InvalidResponse)?
        .to_string();
    Ok(Item {
        release_date: string(row, "/release_date").or_else(|| string(row, "/display_date")),
        kind,
        title: string(row, "/title").ok_or(Error::InvalidResponse)?,
        artists: vec![
            string(row, "/publisher_metadata/artist")
                .or_else(|| string(row, "/user/username"))
                .ok_or(Error::InvalidResponse)?,
        ],
        album: string(row, "/publisher_metadata/album_title").or_else(|| album.map(str::to_owned)),
        duration_ms: row["duration"].as_u64(),
        isrc: string(row, "/publisher_metadata/isrc"),
        artwork_url: string(row, "/artwork_url").or_else(|| artwork.map(str::to_owned)),
        sources: vec![Source {
            provider: Provider::Soundcloud,
            id,
            url: string(row, "/permalink_url").ok_or(Error::InvalidResponse)?,
        }],
    })
}
