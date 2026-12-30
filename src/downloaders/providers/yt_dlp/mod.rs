mod command;
use super::super::{
    AudioFormat, AudioQuality, DownloadError, DownloadOptions, DownloadProvider, DownloaderInfo,
    SourceQuality, YtDlpConfig, configured_sources, process,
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
}
