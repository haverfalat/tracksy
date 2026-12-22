mod command;
use super::super::{
    AudioFormat, AudioQuality, DownloadError, DownloadOptions, DownloadProvider, DownloaderInfo,
    YtDlpConfig, configured_sources, process,
};
use crate::{Source, SourcePlatform};
use futures::future::BoxFuture;
use std::path::Path;

pub(crate) struct YtDlp {
    info: DownloaderInfo,
    config: YtDlpConfig,
}

impl YtDlp {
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
        let sources = configured_sources(
            sources,
            &[SourcePlatform::YoutubeMusic, SourcePlatform::Soundcloud],
        )?;
        Ok(Self {
            info: DownloaderInfo {
                id,
                engine: "yt_dlp".into(),
                sources,
                formats: vec![
                    AudioFormat::Original,
                    AudioFormat::Mp3,
                    AudioFormat::Flac,
                    AudioFormat::M4a,
                    AudioFormat::Opus,
                    AudioFormat::Wav,
                    AudioFormat::Aac,
                    AudioFormat::Vorbis,
                    AudioFormat::Alac,
                ],
                qualities: vec![AudioQuality::Best, AudioQuality::Worst],
            },
            config,
        })
    }
}

impl DownloadProvider for YtDlp {
    fn info(&self) -> DownloaderInfo {
        self.info.clone()
    }

    fn download<'a>(
        &'a self,
        source: &'a Source,
        options: &'a DownloadOptions,
        staging: &'a Path,
    ) -> BoxFuture<'a, Result<(), DownloadError>> {
        Box::pin(async move {
            let mut command = command::build(&self.config, source, options, staging);
            process::run(&mut command, options.progress.as_ref()).await
        })
    }
}
