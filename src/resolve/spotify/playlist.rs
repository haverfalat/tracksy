use super::{Resolved, ResourceKind, truncate_tracks};
use crate::metadata::spotify::{is_valid_id, track_source};
use crate::{Error, Item, Kind};
use serde_json::Value;

pub(super) async fn resolve(
    http: &reqwest::Client,
    id: &str,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let html = http
        .get(format!("https://open.spotify.com/embed/playlist/{id}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse(&html, limit)
}

fn parse(html: &str, limit: Option<usize>) -> Result<Resolved, Error> {
    let payload = html
        .split_once(r#"id="__NEXT_DATA__""#)
        .and_then(|(_, s)| s.split_once('>'))
        .and_then(|(_, s)| s.split_once("</script>"))
        .ok_or(Error::InvalidResponse)?
        .0;
    let data: Value = serde_json::from_str(payload).map_err(|_| Error::InvalidResponse)?;
    let playlist = data
        .pointer("/props/pageProps/state/data/entity")
        .filter(|p| p["type"] == "playlist")
        .ok_or_else(|| Error::Resolve("Spotify playlist is unavailable or private".into()))?;
    let title = playlist["title"]
        .as_str()
        .ok_or(Error::InvalidResponse)?
        .to_owned();
    let rows = playlist["trackList"]
        .as_array()
        .ok_or(Error::InvalidResponse)?;
    let mut tracks: Vec<_> = rows
        .iter()
        .filter_map(|row| {
            let id = row["uri"].as_str()?.strip_prefix("spotify:track:")?;
            if !is_valid_id(id) {
                return None;
            }
            Some(Item {
                kind: Kind::Track,
                title: row["title"].as_str()?.to_owned(),
                artists: row["subtitle"]
                    .as_str()
                    .unwrap_or_default()
                    .split(",\u{a0}")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect(),
                duration_ms: row["duration"].as_u64(),
                album: None,
                release_date: None,
                artwork_url: None,
                isrc: None,
                sources: vec![track_source(id)],
            })
        })
        .collect();
    if tracks.is_empty() {
        return Err(Error::Resolve(
            "Spotify playlist has no public music tracks".into(),
        ));
    }
    let limited = truncate_tracks(&mut tracks, limit);
    Ok(Resolved {
        kind: ResourceKind::Playlist,
        title,
        tracks,
        limited,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_tracks_only_in_playlist_order() {
        let html = r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"state":{"data":{"entity":{"type":"playlist","title":"Mix","trackList":[
        {"uri":"spotify:episode:other"},
        {"uri":"spotify:track:1pFNg4k5aHPcbbDjAuRt6V","title":"Song","subtitle":"A,\u00a0B","duration":103500},
        {"uri":"spotify:track:2R7N5t4JgU0guNgJDISxqn","title":"Next"}
        ]}}}}}}</script>"#;
        let result = parse(html, Some(1)).unwrap();
        assert_eq!(result.tracks.len(), 1);
        assert!(result.limited);
        assert_eq!(result.tracks[0].artists, ["A", "B"]);
        assert_eq!(result.tracks[0].duration_ms, Some(103500));
        assert_eq!(result.tracks[0].album, None);
        assert!(parse("", None).is_err());
    }
}
