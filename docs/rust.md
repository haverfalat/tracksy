# Rust Guide

## Add Dependency

```toml
[dependencies]
tracksy = { git = "https://github.com/haverfalat/tracksy", default-features = false }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

Enable the `cli` feature (enabled by default) only if you want the binary dependencies (`clap`, `indicatif`, `console`).

## Configure Once, Reuse Everywhere

```rust
use tracksy::config::ClientConfig;
use tracksy::downloaders::{AudioFormat, AudioQuality, DownloadOptions};
use tracksy::lyrics::{LyricsConfig, LyricsQuery};
use tracksy::{SourcePlatform, Tracksy};

#[tokio::main]
async fn main() -> Result<(), tracksy::Error> {
    let config = ClientConfig {
        providers: Some(vec![
            SourcePlatform::Soundcloud,
            SourcePlatform::Deezer,
            SourcePlatform::Spotify,
        ]),
        sources: Some(vec![SourcePlatform::Soundcloud, SourcePlatform::YoutubeMusic]),
        country: "HU".into(),
        download: DownloadOptions {
            directory: "./music".into(),
            format: AudioFormat::Mp3,
            quality: AudioQuality::Best,
            ..Default::default()
        },
        lyrics: LyricsConfig {
            embed: true,
            save_lrc: true,
            ..Default::default()
        },
        ..Default::default()
    };

    let client = Tracksy::from_config(config)?;

    // 1. Search across providers (auto-deduplicated)
    let results = client
        .search(
            "Daft Punk One More Time",
            tracksy::Kind::Track,
            10,
            "US",
            &client.config().effective_providers(),
        )
        .await?;

    // 2. Fetch synced lyrics
    if let Some(track) = results.items.first() {
        let lyrics = client.lyrics_for_track(track, None).await;
        println!("{:?}", lyrics.map(|l| (l.provider, l.sync)));
    }

    // 3. Query lyrics directly
    let lyrics = client
        .lyrics(
            &LyricsQuery {
                title: "Blinding Lights".into(),
                artist: "The Weeknd".into(),
                duration_ms: Some(200_000),
                ..Default::default()
            },
            None,
        )
        .await;
    println!("{:?}", lyrics.map(|l| l.plain.lines().next().map(str::to_owned)));

    Ok(())
}
```

## Spicy Lyrics

Set `config.lyrics.providers = Some(vec![LyricsProvider::SpicyLyrics])` and `config.lyrics.spicy_lyrics = Some(SpicyLyricsConfig { secret_key })` before constructing the client. Both types live in `tracksy::lyrics`. Use `client.try_lyrics(&query, None).await?` to surface provider errors. Follow the [display and attribution requirements](lyrics.md#spicy-lyrics).

## Module Overview

| Module | Responsibility |
| --- | --- |
| `tracksy::config` | `ClientConfig`, `ClientInfo`, `default_downloaders`, shared `SearchOptions`, `ResolveOptions`, `EnrichOptions`, `LyricsOptions`, `LyricsInput`, `CollectionOverrides`, `RunOptions` |
| `tracksy::lyrics` | `Lyrics`, `LyricsQuery`, `LyricsConfig`, `LyricsProvider`, `SyncLevel`, `format` (TTML/LRC/plain parsers), 6 no-auth providers + opt-in Spicy Lyrics under `providers/` |
| `tracksy::resolve` | `resolve_artist`, `resolve_artist_with_providers`, `resolve_link`, `enrich_track`, `enrich_track_with_providers` |
| `tracksy::downloaders` | `DownloadOptions`, `DownloaderConfig`, `YtDlpConfig`, `LucidaConfig`, `DownloadProvider` trait, registry & execution |
| `tracksy::pipeline` | `ResolveRequest`, `CollectionOptions`, `RunRequest`, `Naming`, `download_collection`, `save_lyrics_only` |
| `tracksy::deduplicate` | Cross-platform ISRC + normalized metadata deduplication |

## Public Methods on `Tracksy`

- **Construction / inspection**: `Tracksy::new()`, `Tracksy::with_timeout(dur)`, `Tracksy::from_config(config)`, `config()`, `info()`
- **Search / metadata**: `search(...)`, `resolve_query(&req)`, `resolve_artist(name, max)`, `resolve_artist_with_providers(name, max, providers)`, `resolve_link(url, max)`, `enrich_track(item, country)`, `enrich_track_with_providers(item, country, providers)`
- **Lyrics**: `lyrics(&query, providers)`, `lyrics_for_track(&item, providers)`
- **Downloading**: `register_downloader(cfg)`, `register_download_provider(provider)`, `downloaders()`, `download_candidates(&item, &opts)`, `download(&item, &opts)`, `download_source(&source, &opts)`, `download_collection(items, collection, &opts)`, `run(&req)`

## Running Examples & Tests

```sh
cargo run --example search -- "Daft Punk One More Time"
cargo test
```
