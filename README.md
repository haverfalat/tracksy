# Tracksy

**All-in-one, credential-free music toolkit** — search, resolve metadata, fetch synced lyrics, and download audio at the highest available quality. Written **once in Rust**, exposed identically as a **CLI**, **Node.js/JS** package, and **Python** package.

---

## Why Tracksy?

Most music tools either only work with one platform, require API keys/OAuth setup, duplicate logic across languages, or only handle downloading without metadata/lyrics.

Tracksy solves that with one clean Rust core:

- **Zero credentials required** — search Deezer, iTunes, SoundCloud, YouTube Music, and Spotify; fetch word- and line-synced lyrics from 6 no-auth backends.
- **Cross-platform deduplication** — searching `"Daft Punk One More Time"` queries all providers concurrently and merges matching recordings by ISRC or normalized metadata into **one item with every platform's URL and ID**.
- **One shared `ClientConfig`** — configure `providers`, `sources`, `format`, `quality`, `lyrics`, `naming`, and `country` once, then reuse the client across any number of searches, resolves, lyrics lookups, and downloads.
- **Every step composable** — use only metadata/search, only lyrics, only downloading, or run the full pipeline in one call.
- **Clean, modular architecture** — Rust owns all logic; Node.js (`napi-rs`) and Python (`pyo3` + `maturin`) are thin, zero-duplication wrappers.

---

## What It's Good For

- Building music players, bots, library managers, or archival tools
- Fetching **word-timed / line-synced lyrics** (`.lrc`, TTML, or plain text) and auto-embedding them into audio files
- Resolving Spotify, Deezer, SoundCloud, and YouTube links into structured metadata + download routes
- Downloading full albums, EPs, or artist discographies with cover art, ID3/MP4/Vorbis tags, and custom folder templates

---

## Quick Start

### CLI

Install from source (requires Rust, plus `yt-dlp` and `ffmpeg` on `PATH` for downloading):

```sh
cargo install --git https://github.com/haverfalat/tracksy
```

```sh
# Download a single track (MP3 320 kbps + cover art + embedded lyrics)
tracksy "ászka szét vagyok"

# Download an entire artist discography using specific providers & download sources
tracksy "ászka" --type artist \
  --providers soundcloud,deezer,spotify \
  --source soundcloud,youtube_music \
  --format mp3 --quality best

# Fetch lyrics only (print LRC to stdout, or save .lrc files)
tracksy "The Weeknd Blinding Lights" --lyrics-only
tracksy "ászka" --type artist --lyrics-only --output ./lrcs

# Metadata/JSON only (no download)
tracksy "ászka" --type artist --providers spotify --dry-run --json
```

See the full [CLI guide](docs/cli.md) for all flags, naming templates, and JSON config files.

---

### JavaScript / Node.js

```sh
npm install tracksy
```

```js
import { Tracksy } from "tracksy";

// Configure once, reuse everywhere
const client = new Tracksy({
  providers: ["soundcloud", "deezer", "spotify", "itunes", "youtube_music"],
  sources: ["soundcloud", "youtube_music"],
  download: { directory: "./music", format: "mp3", quality: "best" },
  lyrics: { embed: true, saveLrc: true },
});

// 1. Search across all providers (automatically deduplicated)
const results = await client.search("Daft Punk One More Time");
console.log(results.items[0].sources);

// 2. Fetch synced lyrics (accepts a query object OR any resolved track)
const lyrics = await client.lyrics(results.items[0]);
console.log(lyrics?.provider, lyrics?.sync, lyrics?.lrc);

// 3. Resolve an artist / album / URL without downloading
const artist = await client.resolveArtist("ászka", { providers: ["spotify"] });

// 4. Full pipeline (resolve + enrich + lyrics + download)
await client.run("lovecity", { resolve: { mode: "album" } }, (err, event) => {
  if (!err) console.log(event.type, event.title ?? "");
});
```

---

### Python

```sh
pip install tracksy
```

```python
import tracksy

# Configure once, reuse everywhere
client = tracksy.Tracksy({
    "providers": ["soundcloud", "deezer", "spotify", "itunes", "youtube_music"],
    "sources": ["soundcloud", "youtube_music"],
    "download": {"directory": "./music", "format": "mp3", "quality": "best"},
    "lyrics": {"embed": True, "saveLrc": True},
})

# 1. Search across all providers (automatically deduplicated)
results = client.search("Daft Punk One More Time")
print(results["items"][0]["sources"])

# 2. Fetch synced lyrics (accepts a dict query OR any resolved track)
lyrics = client.lyrics(results["items"][0])
print(lyrics["provider"], lyrics["sync"])

# 3. Resolve an artist / album / URL without downloading
artist = client.resolve_artist("ászka", {"providers": ["spotify"]})

# 4. Full pipeline (resolve + enrich + lyrics + download)
summary = client.run(
    "lovecity",
    {"resolve": {"mode": "album"}},
    lambda event: print(event["type"], event.get("title", "")),
)
```

---

### Rust

```rust
use tracksy::{ClientConfig, Tracksy};
use tracksy::lyrics::LyricsQuery;

#[tokio::main]
async fn main() -> Result<(), tracksy::Error> {
    let client = Tracksy::from_config(ClientConfig::default())?;
    let lyrics = client
        .lyrics(&LyricsQuery {
            title: "Blinding Lights".into(),
            artist: "The Weeknd".into(),
            duration_ms: Some(200_000),
            ..Default::default()
        }, None)
        .await;
    println!("{:?}", lyrics.map(|l| (l.provider, l.sync)));
    Ok(())
}
```

---

## Feature Matrix

| Capability | CLI | Node.js | Python | Rust |
| --- | :---: | :---: | :---: | :---: |
| Multi-provider search + dedup | Yes | `search()` | `search()` | `search()` |
| Resolve track / album / EP / artist / URL | Yes | `resolve()`, `resolveArtist()`, `resolveLink()` | `resolve()`, `resolve_artist()`, `resolve_link()` | `resolve_*()` |
| Cross-platform track enrichment | Auto | `enrichTrack()` | `enrich_track()` | `enrich_track*()` |
| Synced & word-timed lyrics (6 no-auth providers) | Auto-embed / `--lrc` / `--lyrics-only` | `lyrics()` | `lyrics()` | `lyrics()` |
| Downloads (`yt-dlp` + optional `lucida`) | Yes | `download*()`, `run()` | `download*()`, `run()` | `download*()`, `run()` |
| Shared `ClientConfig` | `--config` + flags | `new Tracksy(config)` | `Tracksy(config)` | `Tracksy::from_config()` |

---

## Documentation

- [CLI Reference](docs/cli.md) — flags, templates, progress output, config JSON
- [JavaScript / Node.js Guide](docs/javascript.md) — complete JS/TS API reference & examples
- [Python Guide](docs/python.md) — complete Python API reference & examples
- [Rust Guide](docs/rust.md) — crate usage, modules, and complete `Tracksy` API reference
- [Lyrics Providers & API](docs/lyrics.md) — speed-ranked no-auth backends, sync levels, TTML/LRC, embedding
- [Downloaders](docs/downloaders.md) — `yt-dlp` and `lucida` setup, formats, fallback, routing
- [Metadata Providers](docs/providers.md) — Deezer, iTunes, SoundCloud, YouTube Music, Spotify details
- [Publishing & Releases](docs/publishing.md) — automated GitHub Releases, PyPI, and npm CI/CD

---

## Development

```sh
cargo test
cargo check --manifest-path bindings/python/Cargo.toml
cargo check --manifest-path bindings/node/Cargo.toml
npm run build && npm test
```

## License

MIT
