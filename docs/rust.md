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

```rust
use tracksy::config::ClientConfig;
use tracksy::downloaders::{AudioFormat, AudioQuality, DownloadOptions};
use tracksy::lyrics::{LyricsConfig, LyricsQuery};
use tracksy::{SourcePlatform, Tracksy};

#[tokio::main]
async fn main() -> Result<(), tracksy::Error> {
    let config = ClientConfig {
        providers: Some(vec![
            SourcePlatform::Deezer,
            SourcePlatform::Spotify,
            SourcePlatform::Musicbrainz,
            SourcePlatform::Soundcloud,
        ]),
        sources: Some(vec![SourcePlatform::Soundcloud, SourcePlatform::YoutubeMusic]),
        country: "US".into(),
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

    // 2. Fetch synced lyrics from a resolved track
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
    println!("{:?}", lyrics.map(|l| l.lrc));

    Ok(())
}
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
| **Construction** | `Tracksy::new()`, `Tracksy::with_timeout(dur)`, `Tracksy::from_config(config)`, `config()`, `info()` |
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
