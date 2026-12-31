# Rust Guide

[README](../README.md) | [CLI](cli.md) | [Python](python.md) | [JavaScript](javascript.md) | **Rust** | [Lyrics](lyrics.md)

## Installation

```sh
cargo add tracksy --no-default-features
```

Or in `Cargo.toml`:

```toml
[dependencies]
tracksy = { version = "0.1", default-features = false }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

> [!NOTE]
> Disable default features when embedding `tracksy` as a library so CLI-only dependencies (`clap`, `indicatif`, `console`, `dirs`) are not compiled. `yt-dlp` and `ffmpeg` are only needed on `PATH` for audio downloads and YouTube Music stream URLs (SoundCloud stream URLs resolve natively over HTTP).

---

## Defaults and Configuration

`Tracksy::new()` enables everything out of the box (equivalent to `Tracksy::from_config(ClientConfig::default())`):

| Setting | Default |
| --- | --- |
| `providers` | All 6 catalogs: `Deezer`, `Itunes`, `Soundcloud`, `YoutubeMusic`, `Spotify`, `Musicbrainz` |
| `downloaders` | `yt-dlp` and `lucida` |
| `sources` | All supported downloader platforms (`Soundcloud`, `YoutubeMusic`, plus `lucida` platforms) |
| `country` | `"US"` |
| `search_timeout_ms` | `8000` |
| `search_limit` | `10` per provider |
| `jobs` | Available CPU count, clamped to `1..=8` |
| `enrich` | `true` |
| `download.directory` | `"downloads"` |
| `download.format` | `AudioFormat::Mp3` (320 kbps at `AudioQuality::Best`) |
| `download.fallback` | `true` |
| `lyrics.providers` | All 6 no-auth providers (`BetterLyrics`, `LrcRed`, `Lrclib`, `BiniLyrics`, `Unison`, `Megalobiz`) |
| `lyrics.embed` | `true` |
| `lyrics.save_lrc` | `false` |

Override only the fields you want to change using struct update syntax (`..Default::default()`):

```rust
use tracksy::config::ClientConfig;
use tracksy::downloaders::{AudioFormat, AudioQuality, DownloadOptions};
use tracksy::lyrics::LyricsConfig;
use tracksy::{SourcePlatform, Tracksy};

let client = Tracksy::from_config(ClientConfig {
    providers: Some(vec![
        SourcePlatform::Deezer,
        SourcePlatform::Spotify,
        SourcePlatform::Soundcloud,
        SourcePlatform::YoutubeMusic,
    ]),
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
})?;
```

---

## Core Workflows

### 1. Search and Deduplicate

```rust
use tracksy::{Kind, METADATA_PROVIDERS, Tracksy};

let client = Tracksy::new()?;
let res = client
    .search("Daft Punk One More Time", Kind::Track, 10, "US", METADATA_PROVIDERS)
    .await?;

for item in &res.items {
    println!(
        "{} - {} | ISRC: {:?} | Date: {:?} | Sources: {}",
        item.artists.join(", "),
        item.title,
        item.isrc,
        item.release_date,
        item.sources.len(),
    );
}
for failure in &res.failures {
    eprintln!("Provider {:?} failed: {}", failure.provider, failure.message);
}
```

### 2. Resolve Playlists, Albums, Artists, and Direct Links

`resolve_link` accepts any public track, album, artist, or playlist URL from Spotify, SoundCloud, YouTube Music, Deezer, Apple Music, or MusicBrainz (including short share links):

```rust
let playlist = client
    .resolve_link("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M", Some(25))
    .await?;
println!("{} ({:?}, {} tracks)", playlist.title, playlist.kind, playlist.tracks.len());

let discography = client.resolve_artist("Daft Punk", Some(50)).await?;
println!("{} ({} tracks)", discography.title, discography.tracks.len());
```

### 3. Get Playable Audio Stream URLs (Music Player Backend)

`stream` resolves a direct audio URL without downloading files to disk. SoundCloud tracks resolve natively over HTTP; YouTube Music falls back to `yt-dlp`. If a track only came from Spotify, Deezer, or Apple Music, call `enrich_track` first so it has a SoundCloud or YouTube Music source:

```rust
let mut track = res.items[0].clone();
let outcome = match client.stream(&track, &client.config().download).await {
    Ok(out) => out,
    Err(_) => {
        track = client.enrich_track(track, "US").await?;
        client.stream(&track, &client.config().download).await?
    }
};

if let Some(info) = outcome.stream {
    println!("URL: {}", info.url);
    println!("MIME: {:?} | Codec: {:?} | Bitrate: {:?} kbps", info.mime_type, info.codec, info.bitrate_kbps);
    // Forward info.headers when fetching or proxying info.url
    for (k, v) in &info.headers {
        println!("Header: {k}: {v}");
    }
}
```

### 4. Fetch Word-Timed and Line-Synced Lyrics

```rust
use tracksy::lyrics::LyricsQuery;

// From a resolved track (uses title, artist, album, duration, ISRC, Spotify/Apple IDs)
if let Some(lyrics) = client.lyrics_for_track(&track, None).await {
    println!("Provider: {:?} | Sync: {:?}", lyrics.provider, lyrics.sync);
    for line in &lyrics.lines {
        println!("[{:?}ms] {} ({} words)", line.start_ms, line.text, line.words.len());
    }
}

// Or from a manual query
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
```

### 5. Download Tracks or Collections with Progress

```rust
use tracksy::pipeline::{CollectionProgress, RunRequest};

let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
let mut collection = client.config().collection_options();
collection.progress = Some(tx);

let logger = tokio::spawn(async move {
    while let Some(event) = rx.recv().await {
        if let CollectionProgress::TrackFinished { index, total, title, saved, error } = event {
            println!("[{index}/{total}] {title}: saved={saved:?} error={error:?}");
        }
    }
});

let summary = client
    .run(&RunRequest {
        resolve: client.config().resolve_request("Daft Punk Discovery"),
        collection,
    })
    .await?;
logger.await?;
println!("Completed: {}, Failed: {}", summary.summary.completed, summary.summary.failed);
```

---

## Core Data Types

| Type | Key Fields |
| --- | --- |
| `Item` | `kind: Kind`, `title: String`, `artists: Vec<String>`, `album: Option<String>`, `duration_ms: Option<u64>`, `release_date: Option<String>`, `isrc: Option<String>`, `artwork_url: Option<String>`, `sources: Vec<Source>` |
| `Source` | `provider: SourcePlatform`, `id: String`, `url: String` |
| `SearchResult` | `items: Vec<Item>`, `failures: Vec<ProviderFailure>` |
| `Resolved` | `title: String`, `kind: ResourceKind`, `tracks: Vec<Item>`, `limited: bool` |
| `StreamOutcome` | `stream: Option<StreamInfo>`, `failures: Vec<DownloadFailure>` |
| `StreamInfo` | `downloader: String`, `source: Source`, `url: String`, `mime_type: Option<String>`, `extension: Option<String>`, `codec: Option<String>`, `bitrate_kbps: Option<u32>`, `duration_ms: Option<u64>`, `headers: BTreeMap<String, String>` |
| `Lyrics` | `provider: LyricsProvider`, `sync: SyncLevel`, `plain: String`, `lrc: Option<String>`, `lines: Vec<LyricsLine>`, `instrumental: bool`, `attribution: Option<Attribution>` |
| `CollectionSummary` | `completed: usize`, `failed: usize`, `results: Vec<CollectionJob>` |

## Public Methods on `Tracksy`

| Group | Methods |
| --- | --- |
| **Construction** | `Tracksy::new()` (all defaults enabled), `Tracksy::from_config(config)`, `Tracksy::with_timeout(dur)` (low-level, no default downloaders), `config()`, `info()` |
| **Search and Metadata** | `search(...)`, `resolve_query(&req)`, `resolve_artist(name, max)`, `resolve_artist_with_providers(name, max, providers)`, `resolve_link(url, max)`, `enrich_track(item, country)`, `enrich_track_with_providers(item, country, providers)` |
| **Lyrics** | `lyrics(&query, providers)`, `try_lyrics(&query, providers)`, `lyrics_for_track(&item, providers)` |
| **Streaming and Downloading** | `stream(&item, &opts)`, `stream_source(&source, &opts)`, `register_downloader(cfg)`, `register_download_provider(provider)`, `downloaders()`, `download_candidates(&item, &opts)`, `download(&item, &opts)`, `download_source(&source, &opts)`, `download_collection(items, collection, &opts)`, `download_resolved(&resolved, &opts)`, `run(&req)` |

## Spicy Lyrics

Set `config.lyrics.providers = Some(vec![LyricsProvider::SpicyLyrics])` and `config.lyrics.spicy_lyrics = Some(SpicyLyricsConfig { secret_key })` before calling `Tracksy::from_config(config)`. Use `client.try_lyrics(&query, None).await?` to surface provider errors. Follow the [display and attribution requirements](lyrics.md#spicy-lyrics-opt-in).
