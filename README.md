# Tracksy

[![CI](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml/badge.svg)](https://github.com/haverfalat/tracksy/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/haverfalat/tracksy)](https://github.com/haverfalat/tracksy/releases/latest)
[![PyPI](https://img.shields.io/pypi/v/tracksy)](https://pypi.org/project/tracksy/)
[![npm](https://img.shields.io/npm/v/tracksy)](https://www.npmjs.com/package/tracksy)
[![crates.io](https://img.shields.io/crates/v/tracksy)](https://crates.io/crates/tracksy)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**All-in-one music downloader, metadata engine, and synced lyrics toolkit for CLI, Python, Node.js, and Rust.** Powered by a single Rust core, with no API keys required.

![Tracksy CLI Demo](docs/assets/demo.gif)

- **Download and stream music:** Grab tracks, albums, playlists, or full artist discographies (MP3, FLAC, M4A, Opus, WAV, and more) with high-res cover art and pure-Rust tags, or resolve direct playable audio stream URLs (`stream` / `streamSource`) in Python, Node.js, and Rust for music player backends.
- **Search and resolve metadata:** Query Spotify, Deezer, SoundCloud, YouTube Music, Apple Music / iTunes, and MusicBrainz concurrently, deduplicate matches, and collect every platform link, release date, and ISRC in one object.
- **Fetch synced lyrics:** Pull word-timed TTML, line-synced LRC, and plain lyrics from 6 no-auth providers, saved as `.lrc` sidecars or embedded directly in audio files.

> **Building a music player?** Tracksy works out of the box as a local or self-hosted music player backend: search and deduplicate tracks, resolve Spotify/YouTube Music/SoundCloud/Deezer/Apple Music/MusicBrainz links, get playable audio stream URLs with required HTTP headers (`stream`), fetch word-timed lyrics (`lyrics`), and save tagged offline files (`download`) from one Rust, Python, or Node.js client with zero API keys.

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
tracksy update                                                            # Self-update CLI binary from GitHub Releases
```

Full flags, `tracksy config`, `tracksy update`, and naming templates: **[CLI Guide](docs/cli.md)**

---

## Python

```sh
pip install tracksy
```

```python
import tracksy

client = tracksy.Tracksy()
track = client.search("The Weeknd Blinding Lights")["items"][0]
stream = client.stream(track)["stream"]          # playable audio URL + headers
lyrics = client.lyrics(track)                    # word-timed TTML / line-synced LRC
print(stream["url"], stream["mimeType"])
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
const { items } = await client.search("The Weeknd Blinding Lights");
const { stream } = await client.stream(items[0]); // playable audio URL + headers
const lyrics = await client.lyrics(items[0]);     // word-timed TTML / line-synced LRC
console.log(stream?.url, stream?.mimeType);
console.log(lyrics?.lrc);
```

API reference and TypeScript types: **[JavaScript Guide](docs/javascript.md)**

---

## Rust

```sh
cargo add tracksy
```

```rust
let client = tracksy::Tracksy::new()?;
let results = client.search("The Weeknd Blinding Lights", tracksy::Kind::Track, 5, "US", tracksy::METADATA_PROVIDERS).await?;
let track = &results.items[0];
let stream = client.stream(track, &client.config().download).await?;
let lyrics = client.lyrics_for_track(track, None).await;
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
| Playable stream URL API (library) | Yes | CLI / Python | No | No |
| Word-timed TTML + LRC lyrics | Yes | No | Basic | LRC only |
| CLI + Python + Node.js + Rust | Yes | CLI / Python | CLI / Python | CLI / Python |
| Pure-Rust tagging & cover art | Yes | via ffmpeg | via mutagen | No |

## License

[MIT](LICENSE)
