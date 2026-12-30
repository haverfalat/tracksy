use super::{Result, args::Args};
use serde::de::DeserializeOwned;
use tracksy::{Tracksy, config::default_downloaders, downloaders::DownloaderConfig};

pub fn load(args: &Args) -> Result<Tracksy> {
    let mut config = super::settings::load(args.config.as_deref())?;
    if let Ok(secret_key) = std::env::var("SPICY_LYRICS_SECRET_KEY") {
        config.lyrics.spicy_lyrics = Some(tracksy::lyrics::SpicyLyricsConfig { secret_key });
    }
    if let Some(country) = &args.search.country {
        config.country = country.clone();
    }
    if let Some(seconds) = args.search.search_timeout {
        config.search_timeout_ms = seconds * 1000;
    }
    if let Some(limit) = args.search.limit {
        config.search_limit = limit;
    }
    if let Some(jobs) = args.jobs {
        config.jobs = jobs.into();
    }
    if args.download.no_enrich {
        config.enrich = false;
    }
    if let Some(names) = &args.search.providers {
        config.providers = Some(parse_list(names)?);
    }
    if let Some(names) = &args.download.source {
        let sources = parse_list(names)?;
        config.download.source = match sources.as_slice() {
            [only] => Some(*only),
            _ => None,
        };
        config.sources = Some(sources);
    }
    if args.download.yt_dlp.is_some() || args.download.lucida.is_some() {
        let mut downloaders = config
            .downloaders
            .take()
            .unwrap_or_else(default_downloaders);
        for downloader in &mut downloaders {
            match downloader {
                DownloaderConfig::YtDlp { options, .. } => {
                    if let Some(path) = &args.download.yt_dlp {
                        options.executable = path.clone();
                    }
                }
                DownloaderConfig::Lucida { options, .. } => {
                    if let Some(path) = &args.download.lucida {
                        options.executable = path.clone();
                    }
                }
            }
        }
        config.downloaders = Some(downloaders);
    }
    let options = &mut config.download;
    if let Some(path) = &args.download.output {
        options.directory = path.clone();
    }
    if let Some(format) = &args.download.format {
        options.format = parse_enum(format)?;
    }
    if let Some(quality) = &args.download.quality {
        options.quality = parse_enum(quality)?;
    }
    if let Some(bitrate) = args.download.bitrate {
        options.bitrate_kbps = Some(bitrate);
    }
    if let Some(id) = &args.download.downloader {
        options.downloader = Some(id.clone());
    }
    if let Some(seconds) = args.download.timeout {
        options.timeout_ms = seconds * 1000;
    }
    if args.download.no_fallback {
        options.fallback = false;
    }
    if let Some(template) = &args.download.single_template {
        config.naming.single.clone_from(template);
    }
    if let Some(template) = &args.download.collection_template {
        config.naming.collection.clone_from(template);
    }
    if args.download.no_lyrics {
        config.lyrics.embed = false;
    }
    if args.download.lrc {
        config.lyrics.save_lrc = true;
    }
    if let Some(names) = &args.download.lyrics_providers {
        config.lyrics.providers = Some(parse_list(names)?);
    }
    Ok(Tracksy::from_config(config)?)
}

fn parse_enum<T: DeserializeOwned>(raw: &str) -> Result<T> {
    Ok(serde_json::from_value(raw.trim().into())?)
}

fn parse_list<T: DeserializeOwned>(names: &[String]) -> Result<Vec<T>> {
    names.iter().map(|name| parse_enum(name)).collect()
}
