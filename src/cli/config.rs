use super::{Result, args::Args};
use tracksy::{
    ClientConfig, SourcePlatform, Tracksy,
    config::default_downloaders,
    downloaders::DownloaderConfig,
};

pub async fn load(args: &Args) -> Result<Tracksy> {
    let mut config: ClientConfig = match &args.config {
        Some(path) => serde_json::from_slice(&tokio::fs::read(path).await?)?,
        None => {
            let mut config = ClientConfig::default();
            config.download.directory = ".".into();
            config
        }
    };
    if let Some(country) = &args.search.country {
        config.country = country.clone();
    }
    if let Some(seconds) = args.search.search_timeout {
        config.search_timeout_ms = seconds * 1000;
    }
    config.search_limit = args.search.limit;
    config.jobs = usize::from(args.jobs);
    if args.download.no_enrich {
        config.enrich = false;
    }
    if let Some(names) = &args.search.providers {
        config.providers = Some(parse_platforms(names)?);
    }
    if let Some(names) = &args.download.source {
        let sources = parse_platforms(names)?;
        if sources.len() == 1 {
            config.download.source = Some(sources[0]);
        }
        config.sources = Some(sources);
    }
    if args.download.yt_dlp.is_some() || args.download.lucida.is_some() {
        let mut downloaders = config.downloaders.take().unwrap_or_else(default_downloaders);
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
        options.format = serde_json::from_value(format.clone().into())?;
    }
    if let Some(quality) = &args.download.quality {
        options.quality = serde_json::from_value(quality.clone().into())?;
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
        config.lyrics.providers = Some(
            names
                .iter()
                .map(|name| Ok(serde_json::from_value(name.trim().to_owned().into())?))
                .collect::<Result<Vec<_>>>()?,
        );
    }
    Ok(Tracksy::from_config(config)?)
}

fn parse_platforms(names: &[String]) -> Result<Vec<SourcePlatform>> {
    names
        .iter()
        .map(|name| Ok(serde_json::from_value(name.trim().to_owned().into())?))
        .collect()
}
