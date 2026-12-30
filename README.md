# Tracksy

[![CI](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml/badge.svg)](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/haverfalat/tracksy)](https://github.com/haverfalat/tracksy/releases/latest)
[![PyPI](https://img.shields.io/pypi/v/tracksy)](https://pypi.org/project/tracksy/)
[![npm](https://img.shields.io/npm/v/tracksy)](https://www.npmjs.com/package/tracksy)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**All-in-one music downloader, metadata search engine, and synced lyrics toolkit** powered by a single Rust core. Use it as a **CLI downloader** or as a **Python**, **Node.js**, or **Rust** package, with **no API keys required**.

- **Download music:** Grab single tracks, albums, playlists, or full artist discographies (MP3, FLAC, M4A, Opus, WAV, and more) with high-res cover art, pure-Rust tags, and embedded synced lyrics.
- **Search and resolve metadata:** Query Spotify, Deezer, SoundCloud, YouTube Music, Apple Music / iTunes, and MusicBrainz concurrently, deduplicate matching recordings, and collect every platform link and ISRC in one object.
- **Fetch synced lyrics:** Get word-timed TTML, line-synced LRC, and plain lyrics from 6 built-in providers, saved as sidecar `.lrc` files or embedded directly into audio files.
- **Use it anywhere:** Same config and schema across the standalone CLI, `pip install tracksy`, `npm install tracksy`, and the Rust crate.

## Quick Start

### CLI

Requires `yt-dlp` and `ffmpeg` on `PATH` for audio downloads (not needed for search, link resolution, or `--lyrics-only`).

```sh
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/haverfalat/tracksy/main/install.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/haverfalat/tracksy/main/install.ps1 | iex
```

```sh
# Download a track (MP3 320 kbps, high-res cover art, embedded synced lyrics)
tracksy "The Weeknd Blinding Lights"

# Fetch synced LRC lyrics only (no audio download)
tracksy "The Weeknd Blinding Lights" --lyrics-only

# Resolve a Spotify, Deezer, YouTube Music, SoundCloud, Apple Music, or MusicBrainz link
tracksy "https://open.spotify.com/album/3dzwayfKJFk9mNM63fA3HO" --dry-run

# Download an artist discography across specific catalogs and download sources
tracksy "Daft Punk" --type artist --providers deezer,spotify,musicbrainz --source soundcloud,youtube_music
```

### Python

```sh
pip install tracksy
```

```python
import tracksy

client = tracksy.Tracksy()
results = client.search("The Weeknd Blinding Lights")
lyrics = client.lyrics({"title": "Blinding Lights", "artist": "The Weeknd", "durationMs": 200000})
print(lyrics["lrc"])
```

### Node.js / TypeScript

```sh
npm install tracksy
```

```js
import { Tracksy } from "tracksy";

const client = new Tracksy();
const results = await client.search("The Weeknd Blinding Lights");
const lyrics = await client.lyrics({ title: "Blinding Lights", artist: "The Weeknd", durationMs: 200000 });
console.log(lyrics?.lrc);
```

### Rust

```sh
cargo add --git https://github.com/haverfalat/tracksy tracksy
```

```rust
let client = tracksy::Tracksy::new()?;
let results = client.search("The Weeknd Blinding Lights", tracksy::Kind::Track, 5, "US", tracksy::METADATA_PROVIDERS).await?;
let lyrics = client.lyrics_for_track(&results.items[0], None).await;
```

## Features

- **Zero API keys by default:** Searches 6 music catalogs and 6 synced lyrics providers out of the box with no accounts, OAuth flows, or client secrets.
- **Cross-platform deduplication:** Queries all catalogs concurrently, normalizes artist/feature credits and versions, and merges matching recordings into one unified `Item` with all source URLs and ISRCs.
- **Word-timed and line-synced lyrics:** Fetches word-level TTML, line-synced LRC, and plain text in parallel, returning the highest-priority hit immediately.
- **Direct ISRC enrichment:** Resolves missing metadata, artwork, and cross-platform links directly via MusicBrainz and Deezer ISRC endpoints.
- **Pure-Rust tagging:** Embeds tags, cover art, and synced lyrics in place across MP3, FLAC, M4A, Opus, Ogg, WAV, and AAC using `lofty`.
- **One schema everywhere:** The CLI, Python, Node.js, and Rust APIs share the exact same `ClientConfig` and response models.

## Comparison

| Capability | Tracksy | yt-dlp | spotDL | syncedlyrics |
| --- | --- | --- | --- | --- |
| No API keys required | Yes | Yes | Spotify app creds | Yes |
| Multi-catalog search & dedup (6 platforms) | Yes | No | Spotify only | No |
| Word-timed TTML + LRC lyrics (6+ providers) | Yes | No | Basic | LRC only |
| CLI + Python + Node.js + Rust library | Yes | CLI / Python | CLI / Python | CLI / Python |
| Pure-Rust in-place audio tagging & cover art | Yes | via ffmpeg | via mutagen | No |

## Supported Platforms

### Music Catalogs & Link Resolution

| Platform | Search | Direct Links Supported |
| --- | --- | --- |
| **Spotify** | Tracks | Tracks, albums, artists, public playlists, URIs, localized and embed links |
| **Deezer** | Tracks, albums | Tracks, albums, artists, playlists, direct ISRC lookup |
| **SoundCloud** | Tracks, albums | Tracks, sets/albums, playlists, user profiles |
| **YouTube Music / YouTube** | Tracks, albums | Watch, Shorts, live, embed, albums, playlists, channels, handles |
| **Apple Music / iTunes** | Tracks, albums | Songs, albums, artists, album links with selected song, 1200x1200 artwork |
| **MusicBrainz** | Recordings, releases | Recordings, releases, artists, ISRC lookup, Cover Art Archive, URL relations |

### Lyrics Providers

| Priority | Provider ID | Sync Levels | Auth |
| --- | --- | --- | --- |
| 1 | `better_lyrics` | Word-timed TTML | None |
| 2 | `lrc_red` | Word / line JSON (ISRC + search) | None |
| 3 | `lrclib` | Line-synced LRC + plain | None |
| 4 | `bini_lyrics` | Word-timed TTML | None |
| 5 | `unison` | Word-timed TTML / LRC | None |
| 6 | `megalobiz` | Line-synced LRC | None |
| Opt-in | `spicy_lyrics` | Word / line / plain | `SPICY_LYRICS_SECRET_KEY` |

## Direct CLI Downloads

Prebuilt binaries are attached to every [GitHub Release](https://github.com/haverfalat/tracksy/releases/latest):

- [macOS Apple Silicon (arm64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-arm64.tar.gz)
- [macOS Intel (x86_64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-x86_64.tar.gz)
- [Windows (x86_64 .exe)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-windows-x86_64.zip)
- [Linux (x86_64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-linux-x86_64.tar.gz)

Or build from source with Cargo:

```sh
cargo install --git https://github.com/haverfalat/tracksy
```

## Documentation

| Guide | Contents |
| --- | --- |
| [CLI Guide](docs/cli.md) | Flags, persistent settings (`tracksy config`), naming templates, quality and retries |
| [Lyrics Guide](docs/lyrics.md) | Provider order, response schema, embedding, sidecar `.lrc` files, Spicy Lyrics setup |
| [Python Guide](docs/python.md) | Full Python API reference, options, and progress callbacks |
| [JavaScript / Node.js Guide](docs/javascript.md) | Full Node.js / TypeScript API reference and types |
| [Rust Guide](docs/rust.md) | Crate modules, `Tracksy` methods, and configuration structs |

## License

[MIT](LICENSE)
