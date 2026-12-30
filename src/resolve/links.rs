use crate::{Error, SourcePlatform};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Track,
    Album,
    Artist,
    Playlist,
}

#[derive(Debug)]
pub struct Link {
    pub platform: SourcePlatform,
    pub kind: ResourceKind,
    pub id: String,
    pub url: String,
}

fn valid_youtube_id(id: &str, kind: ResourceKind) -> bool {
    let handle = kind == ResourceKind::Artist && id.starts_with('@');
    let value = if handle { &id[1..] } else { id };
    value
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_') || (handle && c == b'.'))
}

fn youtube_list(id: String) -> (ResourceKind, String) {
    if id.starts_with("OLAK5uy_") {
        (ResourceKind::Album, id)
    } else {
        (ResourceKind::Playlist, id)
    }
}

impl Link {
    pub fn parse(input: &str) -> Result<Self, Error> {
        let input = input.trim();
        let invalid = || Error::Resolve("unsupported or invalid music link".into());
        if let Some(uri) = input.strip_prefix("spotify:") {
            let uri = match uri.strip_prefix("user:").and_then(|s| s.split_once(':')) {
                Some((_, playlist)) if playlist.starts_with("playlist:") => playlist,
                _ => uri,
            };
            let (kind, id) = uri.split_once(':').ok_or_else(invalid)?;
            return Self::parse(&format!("https://open.spotify.com/{kind}/{id}"));
        }
        let url = reqwest::Url::parse(input).map_err(|_| invalid())?;
        if !super::is_plain_https(&url) {
            return Err(invalid());
        }
        let host = url.host_str().ok_or_else(invalid)?;
        let parts: Vec<_> = url
            .path_segments()
            .ok_or_else(invalid)?
            .filter(|s| !s.is_empty())
            .collect();
        let platform = match host {
            "music.apple.com" | "itunes.apple.com" => SourcePlatform::Itunes,
            "open.spotify.com" | "play.spotify.com" => SourcePlatform::Spotify,
            "deezer.com" | "www.deezer.com" => SourcePlatform::Deezer,
            "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" => {
                SourcePlatform::Soundcloud
            }
            "m.youtube.com" | "youtube.com" | "www.youtube.com" | "music.youtube.com"
            | "youtu.be" => SourcePlatform::YoutubeMusic,
            "tidal.com" | "listen.tidal.com" | "browse.tidal.com" => SourcePlatform::Tidal,
            "play.qobuz.com" | "open.qobuz.com" | "www.qobuz.com" => SourcePlatform::Qobuz,
            "musicbrainz.org" | "www.musicbrainz.org" => SourcePlatform::Musicbrainz,
            _ => return Err(invalid()),
        };
        let (kind, id) = if platform == SourcePlatform::YoutubeMusic {
            let param = |name| {
                url.query_pairs()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.into_owned())
            };
            let list = param("list").filter(|id| !id.starts_with("RD") && !id.is_empty());
            match parts.as_slice() {
                [id] if host == "youtu.be" => (ResourceKind::Track, id.to_string()),
                _ if host == "youtu.be" => return Err(invalid()),
                ["channel" | "browse", id, ..] if id.starts_with("UC") => {
                    (ResourceKind::Artist, id.to_string())
                }
                [handle, ..] if handle.starts_with('@') && handle.len() > 1 => {
                    (ResourceKind::Artist, handle.to_string())
                }
                ["browse", id] if id.starts_with("MPRE") => (ResourceKind::Album, id.to_string()),
                ["browse", id] if id.starts_with("VL") => youtube_list(id[2..].to_string()),
                ["playlist"] | ["embed", "videoseries"] => youtube_list(list.ok_or_else(invalid)?),
                ["watch"] if let Some(id) = list && id.starts_with("OLAK5uy_") => youtube_list(id),
                ["watch"] => (ResourceKind::Track, param("v").ok_or_else(invalid)?),
                ["shorts" | "embed" | "live" | "v", id] => (ResourceKind::Track, id.to_string()),
                _ => return Err(invalid()),
            }
        } else if platform == SourcePlatform::Itunes {
            let resource = parts
                .iter()
                .find(|p| matches!(**p, "album" | "song" | "artist"))
                .ok_or_else(invalid)?;
            let id = parts.last().ok_or_else(invalid)?.trim_start_matches("id");
            match *resource {
                "album" => url
                    .query_pairs()
                    .find(|(k, _)| k == "i")
                    .map(|(_, v)| (ResourceKind::Track, v.into_owned()))
                    .unwrap_or((ResourceKind::Album, id.to_owned())),
                "song" => (ResourceKind::Track, id.to_owned()),
                _ => (ResourceKind::Artist, id.to_owned()),
            }
        } else if platform == SourcePlatform::Soundcloud {
            match parts.as_slice() {
                [user] => (ResourceKind::Artist, user.to_string()),
                [_, "sets", id] => (ResourceKind::Album, (*id).to_owned()),
                [_, "sets", id, _] => (ResourceKind::Album, (*id).to_owned()),
                [_, id] if *id != "sets" => (ResourceKind::Track, (*id).to_owned()),
                // Private links carry a secret token after the slug, for example /user/track/s-abc.
                [_, id, token]
                    if *id != "sets" && !["albums", "sets", "recommended"].contains(token) =>
                {
                    (ResourceKind::Track, (*id).to_owned())
                }
                _ => return Err(invalid()),
            }
        } else if platform == SourcePlatform::Musicbrainz {
            match parts.as_slice() {
                ["recording", id] => (ResourceKind::Track, (*id).to_owned()),
                ["release", id] => (ResourceKind::Album, (*id).to_owned()),
                ["artist", id] => (ResourceKind::Artist, (*id).to_owned()),
                _ => return Err(invalid()),
            }
        } else {
            let pair = parts
                .windows(2)
                .rev()
                .find(|pair| ["track", "album", "artist", "playlist"].contains(&pair[0]))
                .ok_or_else(invalid)?;
            let kind = match pair[0] {
                "track" => ResourceKind::Track,
                "playlist" => ResourceKind::Playlist,
                "album" => ResourceKind::Album,
                _ => ResourceKind::Artist,
            };
            if !matches!(platform, SourcePlatform::Spotify | SourcePlatform::Deezer)
                && kind != ResourceKind::Track
            {
                return Err(invalid());
            }
            (kind, pair[1].to_owned())
        };
        if id.is_empty()
            || (platform == SourcePlatform::Spotify && !crate::metadata::spotify::is_valid_id(&id))
            || (platform == SourcePlatform::Musicbrainz
                && !crate::metadata::musicbrainz::is_valid_mbid(&id))
            || (platform == SourcePlatform::YoutubeMusic && !valid_youtube_id(&id, kind))
            || (matches!(platform, SourcePlatform::Deezer | SourcePlatform::Itunes)
                && !id.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid());
        }
        Ok(Self {
            platform,
            kind,
            id,
            url: url.to_string(),
        })
    }
}
