use crate::{Error, SourcePlatform};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Track,
    Album,
    Artist,
}

#[derive(Debug)]
pub struct Link {
    pub platform: SourcePlatform,
    pub kind: ResourceKind,
    pub id: String,
    pub url: String,
}

impl Link {
    pub fn parse(input: &str) -> Result<Self, Error> {
        let invalid = || Error::Resolve("unsupported or invalid music link".into());
        if let Some(uri) = input.strip_prefix("spotify:") {
            let (kind, id) = uri.split_once(':').ok_or_else(invalid)?;
            return Self::parse(&format!("https://open.spotify.com/{kind}/{id}"));
        }
        let url = reqwest::Url::parse(input).map_err(|_| invalid())?;
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
        {
            return Err(invalid());
        }
        let host = url.host_str().ok_or_else(invalid)?;
        let parts: Vec<_> = url
            .path_segments()
            .ok_or_else(invalid)?
            .filter(|s| !s.is_empty())
            .collect();
        let platform = match host {
            "open.spotify.com" => SourcePlatform::Spotify,
            "deezer.com" | "www.deezer.com" => SourcePlatform::Deezer,
            "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" | "on.soundcloud.com" => {
                SourcePlatform::Soundcloud
            }
            "youtube.com" | "www.youtube.com" | "music.youtube.com" | "youtu.be" => {
                SourcePlatform::YoutubeMusic
            }
            "tidal.com" | "listen.tidal.com" | "browse.tidal.com" => SourcePlatform::Tidal,
            "play.qobuz.com" | "open.qobuz.com" | "www.qobuz.com" => SourcePlatform::Qobuz,
            _ => return Err(invalid()),
        };
        let (kind, id) = if platform == SourcePlatform::YoutubeMusic {
            let list = url
                .query_pairs()
                .find(|(key, _)| key == "list")
                .map(|(_, value)| value.into_owned())
                .filter(|value| !value.is_empty() && !value.starts_with("RD"))
                .filter(|value| {
                    parts.first().copied() == Some("playlist") || value.starts_with("OLAK5uy_")
                });
            if let Some(list) = list {
                (ResourceKind::Album, list)
            } else {
                let id = if host == "youtu.be" {
                    parts.first().map(|s| (*s).to_owned())
                } else {
                    url.query_pairs()
                        .find(|(key, _)| key == "v")
                        .map(|(_, value)| value.into_owned())
                };
                (ResourceKind::Track, id.ok_or_else(invalid)?)
            }
        } else if platform == SourcePlatform::Soundcloud {
            match parts.as_slice() {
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
        } else {
            let pair = parts
                .windows(2)
                .find(|pair| ["track", "album", "artist"].contains(&pair[0]))
                .ok_or_else(invalid)?;
            let kind = match pair[0] {
                "track" => ResourceKind::Track,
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
            || (platform == SourcePlatform::Spotify
                && (id.len() != 22 || !id.bytes().all(|c| c.is_ascii_alphanumeric())))
            || (platform == SourcePlatform::Deezer && !id.bytes().all(|c| c.is_ascii_digit()))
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
