use crate::metadata::json::string;
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;

pub(crate) fn is_full_track(row: &Value) -> bool {
    if matches!(row["policy"].as_str(), Some("SNIP" | "BLOCK")) {
        return false;
    }
    if let Some(transcodings) = row["media"]["transcodings"].as_array()
        && !transcodings.is_empty()
        && transcodings
            .iter()
            .all(|t| t["snipped"].as_bool().unwrap_or(false))
    {
        return false;
    }
    !matches!(
        (row["duration"].as_u64(), row["full_duration"].as_u64()),
        (Some(dur), Some(full)) if dur <= 31_000 && full > dur + 10_000
    )
}

pub(crate) fn parse_playable(row: &Value, kind: Kind) -> Option<Item> {
    if kind == Kind::Track && !is_full_track(row) {
        return None;
    }
    parse(row, kind, None, None).ok()
}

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
    let url = string(row, "/permalink_url").ok_or(Error::InvalidResponse)?;
    let sources = (kind != Kind::Track || is_full_track(row))
        .then(|| Source {
            provider: Provider::Soundcloud,
            id,
            url,
        })
        .into_iter()
        .collect();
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
        duration_ms: row["full_duration"]
            .as_u64()
            .or_else(|| row["duration"].as_u64()),
        isrc: string(row, "/publisher_metadata/isrc"),
        artwork_url: string(row, "/artwork_url").or_else(|| artwork.map(str::to_owned)),
        sources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn skips_snipped_go_plus_previews_and_preserves_full_duration() {
        let row = json!({
            "id": 2366118086u64,
            "title": "One More Time",
            "policy": "SNIP",
            "duration": 30000,
            "full_duration": 320357,
            "permalink_url": "https://soundcloud.com/daft-punk/one-more-time",
            "publisher_metadata": {
                "artist": "Daft Punk",
                "isrc": "GBDUW0000053"
            },
            "media": {
                "transcodings": [
                    { "snipped": true, "url": "https://api-v2.soundcloud.com/preview/progressive" }
                ]
            }
        });
        assert!(parse_playable(&row, Kind::Track).is_none());
        let item = parse(&row, Kind::Track, None, None).unwrap();
        assert_eq!(item.duration_ms, Some(320357));
        assert_eq!(item.isrc.as_deref(), Some("GBDUW0000053"));
        assert!(item.sources.is_empty());
    }
}
