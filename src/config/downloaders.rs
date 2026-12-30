use crate::downloaders::providers::{lucida::Lucida, yt_dlp::YtDlp};
use crate::downloaders::{DownloaderConfig, LucidaConfig, YtDlpConfig};
use crate::{Error, SourcePlatform};
use std::path::PathBuf;

pub fn default_downloaders() -> Vec<DownloaderConfig> {
    let local = PathBuf::from(".tools/bin/lucida");
    let lucida = LucidaConfig {
        executable: if local.is_file() {
            local
        } else {
            "lucida".into()
        },
        ..Default::default()
    };
    vec![
        DownloaderConfig::YtDlp {
            id: "yt-dlp".into(),
            sources: None,
            options: YtDlpConfig::default(),
        },
        DownloaderConfig::Lucida {
            id: "lucida".into(),
            sources: None,
            options: lucida,
        },
    ]
}

pub(super) fn resolve(
    configured: Option<&[DownloaderConfig]>,
    sources: Option<&[SourcePlatform]>,
) -> Result<Vec<DownloaderConfig>, Error> {
    let configured = configured
        .map(<[DownloaderConfig]>::to_vec)
        .unwrap_or_else(default_downloaders);
    let Some(requested) = sources else {
        return Ok(configured);
    };
    let out: Vec<_> = configured
        .into_iter()
        .filter_map(|downloader| filter_downloader(downloader, requested))
        .collect();
    if out.is_empty() {
        return Err(Error::Resolve(
            "no configured downloader supports the requested source platform(s)".into(),
        ));
    }
    Ok(out)
}

fn filter_sources(
    configured: Option<Vec<SourcePlatform>>,
    requested: &[SourcePlatform],
    supported: &[SourcePlatform],
) -> Option<Vec<SourcePlatform>> {
    let allowed = configured.as_deref().unwrap_or(supported);
    let mut filtered = Vec::new();
    for platform in requested {
        if allowed.contains(platform) && !filtered.contains(platform) {
            filtered.push(*platform);
        }
    }
    (!filtered.is_empty()).then_some(filtered)
}

fn filter_downloader(
    downloader: DownloaderConfig,
    requested: &[SourcePlatform],
) -> Option<DownloaderConfig> {
    match downloader {
        DownloaderConfig::Lucida {
            id,
            sources,
            options,
        } => filter_sources(sources, requested, Lucida::SUPPORTED_SOURCES).map(|filtered| {
            DownloaderConfig::Lucida {
                id,
                sources: Some(filtered),
                options,
            }
        }),
        DownloaderConfig::YtDlp {
            id,
            sources,
            options,
        } => filter_sources(sources, requested, YtDlp::SUPPORTED_SOURCES).map(|filtered| {
            DownloaderConfig::YtDlp {
                id,
                sources: Some(filtered),
                options,
            }
        }),
    }
}
