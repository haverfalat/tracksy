mod command;
use super::super::{
    AudioFormat, AudioQuality, DownloadError, DownloadOptions, DownloadProvider, DownloaderInfo,
    SourceQuality, StreamInfo, YtDlpConfig, configured_sources, process,
};
use crate::{Source, SourcePlatform};
use futures::future::BoxFuture;
use std::path::Path;

pub(crate) struct YtDlp {
    info: DownloaderInfo,
    config: YtDlpConfig,
    youtube_slots: tokio::sync::Semaphore,
}

impl YtDlp {
    pub(crate) const SUPPORTED_SOURCES: &[SourcePlatform] =
        &[SourcePlatform::YoutubeMusic, SourcePlatform::Soundcloud];

    // Share the limit between quality probes and actual attempts across the queue.
    async fn youtube_slot(&self, source: &Source) -> Option<tokio::sync::SemaphorePermit<'_>> {
        if source.provider != SourcePlatform::YoutubeMusic {
            return None;
        }
        Some(
            self.youtube_slots
                .acquire()
                .await
                .expect("private semaphore stays open"),
        )
    }
    pub(crate) fn new(
        id: String,
        sources: Option<Vec<SourcePlatform>>,
        config: YtDlpConfig,
    ) -> Result<Self, DownloadError> {
        if config.executable.as_os_str().is_empty()
            || config
                .format_selector
                .as_ref()
                .is_some_and(|s| s.trim().is_empty())
        {
            return Err(DownloadError::InvalidOptions(
                "yt-dlp requires an executable and a nonempty formatSelector when provided".into(),
            ));
        }
        let sources = configured_sources(sources, Self::SUPPORTED_SOURCES)?;
        Ok(Self {
            info: DownloaderInfo {
                id,
                engine: "yt_dlp".into(),
                sources,
                formats: AudioFormat::ALL.to_vec(),
                qualities: vec![AudioQuality::Best, AudioQuality::Worst],
            },
            config,
            youtube_slots: tokio::sync::Semaphore::new(2),
        })
    }
}

impl DownloadProvider for YtDlp {
    fn info(&self) -> DownloaderInfo {
        self.info.clone()
    }

    fn source_quality<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
    ) -> BoxFuture<'a, Option<SourceQuality>> {
        Box::pin(async move {
            let _slot = self.youtube_slot(source).await;
            let output = command::probe(&self.config, source, options)
                .kill_on_drop(true)
                .output()
                .await
                .ok()?;
            if !output.status.success() {
                return None;
            }
            quality(&serde_json::from_slice(&output.stdout).ok()?)
        })
    }

    fn stream<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
    ) -> BoxFuture<'a, Result<Option<StreamInfo>, DownloadError>> {
        Box::pin(async move {
            let _slot = self.youtube_slot(source).await;
            let output = command::stream(&self.config, source, options)
                .kill_on_drop(true)
                .output()
                .await?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                return Err(DownloadError::Process(if stderr.is_empty() {
                    "yt-dlp failed to resolve stream URL".into()
                } else {
                    stderr
                }));
            }
            let data: serde_json::Value = serde_json::from_slice(&output.stdout)
                .map_err(|e| DownloadError::Process(format!("invalid stream metadata: {e}")))?;
            Ok(parse_stream(&self.info.id, source, &data))
        })
    }

    fn download<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
        staging: &'a Path,
    ) -> BoxFuture<'a, Result<(), DownloadError>> {
        Box::pin(async move {
            let _slot = self.youtube_slot(source).await;
            let mut command = command::build(&self.config, source, options, staging);
            process::run(&mut command, options.progress.as_ref()).await
        })
    }
}

fn quality(data: &serde_json::Value) -> Option<SourceQuality> {
    match data["acodec"].as_str() {
        Some("flac" | "alac" | "wavpack") => return Some(SourceQuality::Lossless),
        Some(codec) if codec.starts_with("pcm_") => return Some(SourceQuality::Lossless),
        Some("none") => return None,
        _ => {}
    }
    let kbps = data["abr"].as_f64().or_else(|| {
        if data["vcodec"] == "none" {
            data["tbr"].as_f64()
        } else {
            None
        }
    })?;
    (kbps > 0.0).then_some(SourceQuality::LossyKbps(kbps.round() as u32))
}

fn parse_stream(downloader: &str, source: &Source, data: &serde_json::Value) -> Option<StreamInfo> {
    let url = data["url"].as_str()?.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    let extension = data["ext"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);
    let protocol = data["protocol"].as_str().unwrap_or_default();
    let mime_type = if protocol.contains("m3u8") {
        Some("application/vnd.apple.mpegurl".to_owned())
    } else {
        extension.as_deref().and_then(|ext| match ext {
            "m4a" | "mp4" => Some("audio/mp4"),
            "webm" => Some("audio/webm"),
            "mp3" => Some("audio/mpeg"),
            "opus" | "ogg" | "oga" => Some("audio/ogg"),
            "flac" => Some("audio/flac"),
            "wav" => Some("audio/wav"),
            "aac" => Some("audio/aac"),
            _ => None,
        })
        .map(str::to_owned)
    };
    let codec = data["acodec"]
        .as_str()
        .filter(|s| !s.is_empty() && *s != "none")
        .map(str::to_owned);
    let bitrate_kbps = data["abr"]
        .as_f64()
        .or_else(|| data["tbr"].as_f64())
        .filter(|kbps| *kbps > 0.0 && kbps.is_finite())
        .map(|kbps| kbps.round() as u32);
    let duration_ms = data["duration"]
        .as_f64()
        .filter(|secs| *secs >= 0.0 && secs.is_finite())
        .map(|secs| (secs * 1000.0).round() as u64);
    let headers = data["http_headers"]
        .as_object()
        .map(|map| {
            map.iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    Some(StreamInfo {
        downloader: downloader.to_owned(),
        source: source.clone(),
        url: url.to_owned(),
        mime_type,
        extension,
        codec,
        bitrate_kbps,
        duration_ms,
        headers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn compares_audio_only() {
        assert_eq!(
            quality(&json!({"acodec":"flac"})),
            Some(SourceQuality::Lossless)
        );
        assert_eq!(
            quality(&json!({"abr":127.8,"tbr":5000})),
            Some(SourceQuality::LossyKbps(128))
        );
        assert_eq!(
            quality(&json!({"vcodec":"none","tbr":192})),
            Some(SourceQuality::LossyKbps(192))
        );
        assert_eq!(quality(&json!({"vcodec":"h264","tbr":5000})), None);
    }

    #[test]
    fn parses_stream_info_and_headers() {
        let source = Source {
            provider: SourcePlatform::YoutubeMusic,
            id: "abc".into(),
            url: "https://music.youtube.com/watch?v=abc".into(),
        };
        let info = parse_stream(
            "yt-dlp",
            &source,
            &json!({
                "url": "https://example.com/audio.webm",
                "ext": "webm",
                "acodec": "opus",
                "abr": 131.4,
                "duration": 200.5,
                "protocol": "https",
                "http_headers": { "User-Agent": "test-agent" }
            }),
        )
        .unwrap();
        assert_eq!(info.url, "https://example.com/audio.webm");
        assert_eq!(info.mime_type.as_deref(), Some("audio/webm"));
        assert_eq!(info.codec.as_deref(), Some("opus"));
        assert_eq!(info.bitrate_kbps, Some(131));
        assert_eq!(info.duration_ms, Some(200_500));
        assert_eq!(info.headers.get("User-Agent").map(String::as_str), Some("test-agent"));
        assert!(parse_stream("yt-dlp", &source, &json!({"url": "file:///etc/passwd"})).is_none());
    }
}
