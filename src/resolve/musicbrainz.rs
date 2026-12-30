use super::{Link, Resolved, ResourceKind, truncate_tracks};
use crate::metadata::json::string;
use crate::metadata::musicbrainz::parse_recording;
use crate::{Error, Tracksy};

pub(super) async fn resolve(
    tracksy: &Tracksy,
    link: &Link,
    limit: Option<usize>,
) -> Result<Resolved, Error> {
    let mb = &tracksy.musicbrainz;
    match link.kind {
        ResourceKind::Track => {
            let data = mb
                .get_json(
                    &tracksy.http,
                    &format!("recording/{}", link.id),
                    &[("inc", "artist-credits+isrcs+releases+url-rels")],
                )
                .await?;
            let track = parse_recording(&data, None)?;
            Ok(Resolved {
                title: track.title.clone(),
                kind: ResourceKind::Track,
                tracks: vec![track],
                limited: false,
            })
        }
        ResourceKind::Album => {
            let data = mb
                .get_json(
                    &tracksy.http,
                    &format!("release/{}", link.id),
                    &[("inc", "recordings+artist-credits+isrcs")],
                )
                .await?;
            let title = string(&data, "/title").ok_or(Error::InvalidResponse)?;
            let date = string(&data, "/date");
            let fallback = (link.id.as_str(), Some(title.as_str()), date.as_deref());
            let mut tracks = Vec::new();
            for medium in data["media"].as_array().into_iter().flatten() {
                for row in medium["tracks"].as_array().into_iter().flatten() {
                    let rec = row.get("recording").unwrap_or(row);
                    if let Ok(mut track) = parse_recording(rec, Some(fallback)) {
                        if let Some(track_title) = string(row, "/title") {
                            track.title = track_title;
                        }
                        if track.duration_ms.is_none() {
                            track.duration_ms = row["length"].as_u64();
                        }
                        tracks.push(track);
                    }
                }
            }
            let limited = truncate_tracks(&mut tracks, limit);
            Ok(Resolved {
                title,
                kind: ResourceKind::Album,
                tracks,
                limited,
            })
        }
        ResourceKind::Artist => {
            let artist = mb
                .get_json(&tracksy.http, &format!("artist/{}", link.id), &[])
                .await?;
            let title = string(&artist, "/name").ok_or(Error::InvalidResponse)?;
            let cap = limit.map_or(100, |n| n.saturating_add(1).min(100));
            let cap_str = cap.to_string();
            let data = mb
                .get_json(
                    &tracksy.http,
                    "recording",
                    &[
                        ("artist", link.id.as_str()),
                        ("inc", "artist-credits+isrcs+releases"),
                        ("limit", &cap_str),
                    ],
                )
                .await?;
            let mut tracks: Vec<_> = data["recordings"]
                .as_array()
                .ok_or(Error::InvalidResponse)?
                .iter()
                .filter_map(|row| parse_recording(row, None).ok())
                .collect();
            let limited = truncate_tracks(&mut tracks, limit);
            Ok(Resolved {
                title,
                kind: ResourceKind::Artist,
                tracks,
                limited,
            })
        }
        ResourceKind::Playlist => Err(Error::Resolve(
            "MusicBrainz playlists are unsupported".into(),
        )),
    }
}
