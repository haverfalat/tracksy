# Rust Guide

[README](../README.md) | [CLI](cli.md) | [Python](python.md) | [JavaScript](javascript.md) | **Rust** | [Lyrics](lyrics.md)

## Add Dependency

```toml
[dependencies]
tracksy = { version = "0.1", default-features = false }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

> [!NOTE]
> Disable default features when embedding `tracksy` as a library so CLI-only dependencies (`clap`, `indicatif`, `console`, `dirs`) are not compiled.

---

## Quick Example

`Tracksy::new()` enables everything by default (the same as `Tracksy::from_config(ClientConfig::default())`): all 6 metadata providers, all 6 no-auth lyrics providers, `yt-dlp` and `lucida` downloaders, cross-platform enrichment, MP3 320 kbps at best quality, fallback retries, and automatic lyrics embedding. Override `ClientConfig` only when you want to disable or customize something.

```rust
use tracksy::lyrics::LyricsQuery;
use tracksy::Tracksy;

#[tokio::main]
async fn main() -> Result<(), tracksy::Error> {
    let client = Tracksy::new()?;

    // 1. Search across all providers (auto-deduplicated)
    let results = client
        .search(
            "Daft Punk One More Time",
            tracksy::Kind::Track,
            10,
            "US",
            &client.config().effective_providers(),
        )
        .await?;

    // 2. Get a playable stream URL or fetch synced lyrics from a resolved track
    if let Some(track) = results.items.first() {
        let stream = client.stream(track, &client.config().download).await?;
        let lyrics = client.lyrics_for_track(track, None).await;
        println!("{:?}", stream.stream.map(|s| (s.url, s.mime_type)));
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
    println!("{:?}", lyrics.map(|l| l.lrc));

    Ok(())
}
```

### Custom Configuration

Only pass the fields you want to override; `..Default::default()` keeps everything else enabled.

```rust
use tracksy::config::ClientConfig;
use tracksy::downloaders::{AudioFormat, AudioQuality, DownloadOptions};
use tracksy::lyrics::LyricsConfig;
use tracksy::{SourcePlatform, Tracksy};

let config = ClientConfig {
    providers: Some(vec![
        SourcePlatform::Deezer,
        SourcePlatform::Spotify,
        SourcePlatform::Musicbrainz,
        SourcePlatform::Soundcloud,
    ]),
    sources: Some(vec![SourcePlatform::Soundcloud, SourcePlatform::YoutubeMusic]),
    download: DownloadOptions {
        directory: "./music".into(),
        format: AudioFormat::Flac,
        quality: AudioQuality::Best,
        ..Default::default()
    },
    lyrics: LyricsConfig {
        save_lrc: true,
        ..Default::default()
    },
    ..Default::default()
};

let client = Tracksy::from_config(config)?;
```

---

## Module Overview

| Module | Responsibility |
| --- | --- |
| `tracksy::config` | `ClientConfig`, `ClientInfo`, `default_downloaders`, shared option structs (`SearchOptions`, `ResolveOptions`, `EnrichOptions`, `LyricsOptions`, `LyricsInput`, `CollectionOverrides`, `RunOptions`) |
| `tracksy::lyrics` | `Lyrics`, `LyricsQuery`, `LyricsConfig`, `LyricsProvider`, `SyncLevel`, `SpicyLyricsConfig`, `format` (TTML via `roxmltree`, LRC via `lrc`, plain), 6 no-auth providers + opt-in Spicy Lyrics |
| `tracksy::resolve` | `resolve_artist`, `resolve_artist_with_providers`, `resolve_link`, `enrich_track`, `enrich_track_with_providers` (including MusicBrainz and Deezer ISRC lookups) |
| `tracksy::downloaders` | `DownloadOptions`, `DownloaderConfig`, `YtDlpConfig`, `LucidaConfig`, `DownloadProvider` trait, registry, quality probing, and retries |
| `tracksy::pipeline` | `ResolveRequest`, `CollectionOptions`, `RunRequest`, `Naming`, `download_collection`, `save_lyrics_only`, pure-Rust `lofty` tagging |
| `tracksy::deduplicate` | Cross-platform ISRC + normalized metadata deduplication |

## Public Methods on `Tracksy`

| Group | Methods |
| --- | --- |
| **Construction** | `Tracksy::new()` (all defaults enabled), `Tracksy::from_config(config)`, `Tracksy::with_timeout(dur)` (low-level, no default downloaders), `config()`, `info()` |
| **Search and Metadata** | `search(...)`, `resolve_query(&req)`, `resolve_artist(name, max)`, `resolve_artist_with_providers(name, max, providers)`, `resolve_link(url, max)`, `enrich_track(item, country)`, `enrich_track_with_providers(item, country, providers)` |
| **Lyrics** | `lyrics(&query, providers)`, `try_lyrics(&query, providers)`, `lyrics_for_track(&item, providers)` |
| **Streaming and Downloading** | `stream(&item, &opts)`, `stream_source(&source, &opts)`, `register_downloader(cfg)`, `register_download_provider(provider)`, `downloaders()`, `download_candidates(&item, &opts)`, `download(&item, &opts)`, `download_source(&source, &opts)`, `download_collection(items, collection, &opts)`, `download_resolved(&resolved, &opts)`, `run(&req)` |

---

## Spicy Lyrics

Set `config.lyrics.providers = Some(vec![LyricsProvider::SpicyLyrics])` and `config.lyrics.spicy_lyrics = Some(SpicyLyricsConfig { secret_key })` before calling `Tracksy::from_config(config)`. Use `client.try_lyrics(&query, None).await?` to surface provider errors. Follow the [display and attribution requirements](lyrics.md#spicy-lyrics-opt-in).

## Running Examples and Tests

```sh
cargo run --example search -- "Daft Punk One More Time"
cargo test
```
