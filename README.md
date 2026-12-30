# Tracksy

[![CI](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml/badge.svg)](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/haverfalat/tracksy)](https://github.com/haverfalat/tracksy/releases/latest)
[![PyPI](https://img.shields.io/pypi/v/tracksy)](https://pypi.org/project/tracksy/)
[![npm](https://img.shields.io/npm/v/tracksy)](https://www.npmjs.com/package/tracksy)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**All-in-one music downloader, metadata engine, and synced lyrics toolkit for CLI, Python, Node.js, and Rust.** Powered by a single Rust core, with no API keys required.

![Tracksy CLI Demo](docs/assets/demo.svg)

- **Download music:** Grab tracks, albums, playlists, or full artist discographies (MP3, FLAC, M4A, Opus, WAV, and more) with high-res cover art, pure-Rust tags, and embedded synced lyrics.
- **Search and resolve metadata:** Query Spotify, Deezer, SoundCloud, YouTube Music, Apple Music / iTunes, and MusicBrainz concurrently, deduplicate matches, and collect every platform link and ISRC in one object.
- **Fetch synced lyrics:** Pull word-timed TTML, line-synced LRC, and plain lyrics from 6 no-auth providers, saved as `.lrc` sidecars or embedded directly in audio files.

---

## CLI

Requires `yt-dlp` and `ffmpeg` on `PATH` for audio downloads (not needed for search, link resolution, or `--lyrics-only`).

```sh
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/haverfalat/tracksy/main/install.sh | sh
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/haverfalat/tracksy/main/install.ps1 | iex
```

**Prebuilt binaries:** [macOS arm64](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-arm64.tar.gz) | [macOS x86_64](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-x86_64.tar.gz) | [Windows x86_64](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-windows-x86_64.zip) | [Linux x86_64](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-linux-x86_64.tar.gz) | Source: `cargo install --git https://github.com/haverfalat/tracksy`

```sh
tracksy "The Weeknd Blinding Lights"                                      # Download MP3 320 kbps + cover + synced lyrics
tracksy "The Weeknd Blinding Lights" --lyrics-only                        # Print synced LRC lyrics only
tracksy "https://open.spotify.com/album/3dzwayfKJFk9mNM63fA3HO" --dry-run # Preview album paths and sources
tracksy "Daft Punk" --type artist --format flac --lrc                     # Download discography + .lrc sidecars
```

Full flags, `tracksy config`, and naming templates: **[CLI Guide](docs/cli.md)**

---

## Python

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

API reference, options, and download callbacks: **[Python Guide](docs/python.md)**

---

## Node.js / TypeScript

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

API reference and TypeScript types: **[JavaScript Guide](docs/javascript.md)**

---

## Rust

```sh
cargo add --git https://github.com/haverfalat/tracksy tracksy
```

```rust
let client = tracksy::Tracksy::new()?;
let results = client.search("The Weeknd Blinding Lights", tracksy::Kind::Track, 5, "US", tracksy::METADATA_PROVIDERS).await?;
let lyrics = client.lyrics_for_track(&results.items[0], None).await;
```

Modules, `Tracksy` methods, and config structs: **[Rust Guide](docs/rust.md)**

---

## Supported Platforms

| Platform | Search | Direct Links |
| --- | --- | --- |
| **Spotify** | Tracks | Tracks, albums, artists, public playlists, URIs, localized and embed links |
| **Deezer** | Tracks, albums | Tracks, albums, artists, playlists, direct ISRC lookup |
| **SoundCloud** | Tracks, albums | Tracks, sets/albums, playlists, user profiles |
| **YouTube Music / YouTube** | Tracks, albums | Watch, Shorts, live, embed, albums, playlists, channels, handles |
| **Apple Music / iTunes** | Tracks, albums | Songs, albums, artists, album links with selected song, 1200x1200 artwork |
| **MusicBrainz** | Recordings, releases | Recordings, releases, artists, ISRC lookup, Cover Art Archive, URL relations |

**Lyrics providers (fastest first, no auth):** `better_lyrics`, `lrc_red`, `lrclib`, `bini_lyrics`, `unison`, `megalobiz`, plus opt-in `spicy_lyrics` (`SPICY_LYRICS_SECRET_KEY`). See **[Lyrics Guide](docs/lyrics.md)** for schema, embedding, and sidecars.

## Comparison

| Capability | Tracksy | yt-dlp | spotDL | syncedlyrics |
| --- | --- | --- | --- | --- |
| No API keys required | Yes | Yes | Spotify app creds | Yes |
| Multi-catalog search & dedup | Yes | No | Spotify only | No |
| Word-timed TTML + LRC lyrics | Yes | No | Basic | LRC only |
| CLI + Python + Node.js + Rust | Yes | CLI / Python | CLI / Python | CLI / Python |
| Pure-Rust tagging & cover art | Yes | via ffmpeg | via mutagen | No |

## License

[MIT](LICENSE)
