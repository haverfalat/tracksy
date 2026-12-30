use super::{Link, Resolved, ResourceKind, truncate_tracks};
use crate::metadata::json::get_json;
use crate::{Error, Kind};
use serde_json::Value;

pub(super) async fn resolve(
    http: &reqwest::Client,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let url = reqwest::Url::parse(&link.url).map_err(|_| Error::InvalidResponse)?;
    let country = url
        .path_segments()
        .and_then(|mut s| s.next())
        .filter(|s| s.len() == 2)
        .unwrap_or("us");
    let data: Value = get_json(http.get("https://itunes.apple.com/lookup").query(&[
        ("id", link.id.as_str()),
        ("country", country),
        ("entity", "song"),
        ("limit", "200"),
    ]))
    .await?;
    let rows = data["results"].as_array().ok_or(Error::InvalidResponse)?;
    let field = match link.kind {
        ResourceKind::Artist => "artistName",
        ResourceKind::Track => "trackName",
        ResourceKind::Album => "collectionName",
        ResourceKind::Playlist => return Err(Error::InvalidResponse),
    };
    let title = rows
        .first()
        .and_then(|row| row[field].as_str())
        .ok_or_else(|| Error::Resolve("Apple Music item unavailable in this storefront".into()))?
        .to_owned();
    let mut tracks: Vec<_> = rows
        .iter()
        .filter(|row| row["kind"] == "song")
        .map(|row| crate::metadata::itunes::parse(row, Kind::Track))
        .collect::<Result<_, _>>()?;
    let limited = truncate_tracks(&mut tracks, limit);
    Ok(Resolved {
        title,
        kind: link.kind,
        tracks,
        limited,
    })
}
