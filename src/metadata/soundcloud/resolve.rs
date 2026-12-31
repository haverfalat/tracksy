use super::Soundcloud;
use crate::Error;
use crate::metadata::json::get_json;
use futures::{StreamExt, stream};
use serde_json::Value;

impl Soundcloud {
    /// Resolve any SoundCloud permalink, including tracks and sets, to its API object.
    pub(crate) async fn resolve_url(
        &self,
        http: &reqwest::Client,
        url: &str,
    ) -> Result<Value, Error> {
        let id = self.client_id(http).await?;
        get_json(
            http.get("https://api-v2.soundcloud.com/resolve")
                .query(&[("url", url), ("client_id", id)]),
        )
        .await
    }

    /// Fetch full track objects. Playlist resolution can return shallow entries for
    /// tracks beyond the first few, so those IDs are looked up here.
    pub(crate) async fn tracks(
        &self,
        http: &reqwest::Client,
        ids: &[u64],
    ) -> Result<Vec<Value>, Error> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let client_id = self.client_id(http).await?;
        let requests: Vec<_> = ids
            .chunks(50)
            .map(|chunk| async move {
                let ids = chunk
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                get_json::<Vec<Value>>(
                    http.get("https://api-v2.soundcloud.com/tracks")
                        .query(&[("ids", ids.as_str()), ("client_id", client_id)]),
                )
                .await
            })
            .collect();
        let fetched: Vec<Result<Vec<Value>, Error>> =
            stream::iter(requests).buffer_unordered(4).collect().await;
        let mut tracks = Vec::new();
        for chunk in fetched {
            tracks.extend(chunk?);
        }
        Ok(tracks)
    }

    /// Resolve a direct playable stream URL via SoundCloud's HTTP API without spawning yt-dlp.
    pub(crate) async fn stream_url(
        &self,
        http: &reqwest::Client,
        source: &crate::Source,
        options: &crate::downloaders::DownloadOptions,
    ) -> Option<crate::downloaders::StreamInfo> {
        if source.provider != crate::SourcePlatform::Soundcloud {
            return None;
        }
        let id = source.id.parse::<u64>().ok()?;
        let client_id = self.client_id(http).await.ok()?;
        let track = get_json::<Value>(
            http.get(format!("https://api-v2.soundcloud.com/tracks/{id}"))
                .query(&[("client_id", client_id)]),
        )
        .await
        .ok()?;
        let transcodings = track["media"]["transcodings"].as_array()?;
        // Prefer progressive MP3 for instant browser/player compatibility without HLS muxing.
        let mut candidates: Vec<_> = transcodings
            .iter()
            .filter(|t| {
                let url = t["url"].as_str().unwrap_or_default();
                !url.is_empty() && !t["snipped"].as_bool().unwrap_or(false)
            })
            .collect();
        candidates.sort_by_key(|t| {
            let proto = t["format"]["protocol"].as_str().unwrap_or_default();
            let mime = t["format"]["mime_type"].as_str().unwrap_or_default();
            let preset = t["preset"].as_str().unwrap_or_default();
            let quality = t["quality"].as_str().unwrap_or_default();
            let want_best = options.quality == crate::downloaders::AudioQuality::Best;
            let proto_score = if proto == "progressive" {
                4
            } else if proto == "hls" {
                2
            } else {
                0
            };
            let is_direct_mp3 = mime == "audio/mpeg";
            let is_abr = preset.starts_with("abr_") || mime == "audio/mpegurl";
            let mime_score = if is_direct_mp3 {
                3
            } else if is_abr {
                0
            } else {
                2
            };
            let quality_score = match (quality, want_best) {
                ("hq", true) | ("lq", false) => 2,
                ("sq", _) => 1,
                _ => 0,
            };
            std::cmp::Reverse((proto_score, mime_score, quality_score))
        });
        let auth = track["track_authorization"].as_str();
        for best in candidates {
            let Some(transcoding_url) = best["url"].as_str() else {
                continue;
            };
            let mut req = http
                .get(transcoding_url)
                .query(&[("client_id", client_id)]);
            if let Some(ta) = auth.filter(|s| !s.is_empty()) {
                req = req.query(&[("track_authorization", ta)]);
            }
            let Ok(signed) = get_json::<Value>(req).await else {
                continue;
            };
            let Some(url) = signed["url"].as_str().map(str::trim) else {
                continue;
            };
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                continue;
            }
            let proto = best["format"]["protocol"].as_str().unwrap_or_default();
            let raw_mime = best["format"]["mime_type"].as_str().unwrap_or_default();
            let (mime_type, extension, codec) = if proto == "hls" {
                let ext = if raw_mime.contains("ogg") { "opus" } else { "m4a" };
                (
                    Some("application/vnd.apple.mpegurl".to_owned()),
                    Some(ext.to_owned()),
                    raw_mime.contains("ogg").then(|| "opus".to_owned()),
                )
            } else {
                (
                    Some("audio/mpeg".to_owned()),
                    Some("mp3".to_owned()),
                    Some("mp3".to_owned()),
                )
            };
            return Some(crate::downloaders::StreamInfo {
                downloader: "soundcloud".to_owned(),
                source: source.clone(),
                url: url.to_owned(),
                mime_type,
                extension,
                codec,
                bitrate_kbps: (best["quality"].as_str() == Some("hq"))
                    .then_some(256)
                    .or_else(|| {
                        best["preset"]
                            .as_str()
                            .and_then(|p| p.contains("160k").then_some(160))
                    })
                    .or(Some(128)),
                duration_ms: track["duration"].as_u64(),
                headers: Default::default(),
            });
        }
        None
    }
}
