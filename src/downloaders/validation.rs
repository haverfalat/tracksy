use super::{AudioFormat, DownloadError, DownloadOptions};
use crate::{Source, SourcePlatform};

pub(super) fn options(options: &DownloadOptions) -> Result<(), DownloadError> {
    if options.directory.as_os_str().is_empty() || options.timeout_ms == 0 {
        return Err(DownloadError::InvalidOptions(
            "directory and a positive timeoutMs are required".into(),
        ));
    }
    if let Some(bitrate) = options.bitrate_kbps
        && (!(8..=1536).contains(&bitrate)
            || !matches!(
                options.format,
                AudioFormat::Mp3
                    | AudioFormat::M4a
                    | AudioFormat::Opus
                    | AudioFormat::Aac
                    | AudioFormat::Vorbis
            ))
    {
        return Err(DownloadError::InvalidOptions(
            "bitrateKbps requires a lossy output format and a value between 8 and 1536".into(),
        ));
    }
    Ok(())
}

pub(super) fn source(source: &Source) -> Result<(), DownloadError> {
    let url = reqwest::Url::parse(&source.url)
        .map_err(|error| DownloadError::InvalidOptions(error.to_string()))?;
    let allowed: &[&str] = match source.provider {
        SourcePlatform::Deezer => &["deezer.com", "www.deezer.com"],
        SourcePlatform::Soundcloud => &[
            "soundcloud.com",
            "www.soundcloud.com",
            "m.soundcloud.com",
            "on.soundcloud.com",
        ],
        SourcePlatform::YoutubeMusic => &[
            "music.youtube.com",
            "youtube.com",
            "www.youtube.com",
            "youtu.be",
        ],
        SourcePlatform::Spotify => &["open.spotify.com"],
        SourcePlatform::Itunes => &["music.apple.com", "itunes.apple.com"],
        SourcePlatform::Qobuz => &["play.qobuz.com", "www.qobuz.com", "open.qobuz.com"],
        SourcePlatform::Tidal => &[
            "tidal.com",
            "www.tidal.com",
            "listen.tidal.com",
            "browse.tidal.com",
        ],
        SourcePlatform::AmazonMusic => &[
            "music.amazon.com",
            "music.amazon.co.uk",
            "music.amazon.de",
            "music.amazon.fr",
            "music.amazon.es",
            "music.amazon.it",
            "music.amazon.co.jp",
            "music.amazon.in",
            "music.amazon.ca",
            "music.amazon.com.au",
        ],
        SourcePlatform::Yandex => &["music.yandex.ru", "music.yandex.com"],
        SourcePlatform::Grilledcheese => &[],
    };
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !allowed.contains(&url.host_str().unwrap_or_default())
        || source.id.trim().is_empty()
    {
        return Err(DownloadError::InvalidOptions(
            "source must have an ID and an HTTPS URL on its platform's supported hosts".into(),
        ));
    }
    Ok(())
}
