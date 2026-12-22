# Tracksy

Search, resolve metadata, fetch synced lyrics, and download audio across Spotify, Deezer, SoundCloud, YouTube Music, and iTunes with no API keys.

Available as a **CLI**, **Node.js** (`npm install tracksy`), **Python** (`pip install tracksy`), and **Rust** library, all powered by the same Rust core.

## Install CLI

Requires `yt-dlp` and `ffmpeg` on `PATH` for audio downloads.

**macOS & Linux (auto-adds to `PATH`):**
```sh
curl -fsSL https://raw.githubusercontent.com/haverfalat/tracksy/main/install.sh | sh
```

**Windows PowerShell (auto-adds to `PATH`):**
```powershell
irm https://raw.githubusercontent.com/haverfalat/tracksy/main/install.ps1 | iex
```

**Direct Downloads (latest release):**
- [macOS Apple Silicon (arm64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-arm64.tar.gz)
- [macOS Intel (x86_64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-macos-x86_64.tar.gz)
- [Windows (x86_64 .exe)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-windows-x86_64.zip)
- [Linux (x86_64)](https://github.com/haverfalat/tracksy/releases/latest/download/tracksy-linux-x86_64.tar.gz)

Or build from source with Cargo:
```sh
cargo install --git https://github.com/haverfalat/tracksy
```

## CLI Quick Start

```sh
# Download a track (MP3 320 kbps, cover art, embedded lyrics)
tracksy "The Weeknd Blinding Lights"

# Download an artist discography with specific providers and sources
tracksy "ászka" --type artist --providers soundcloud,deezer,spotify --source soundcloud,youtube_music

# Fetch synced lyrics only
tracksy "The Weeknd Blinding Lights" --lyrics-only
```

## Use as a Package

| Platform | Install | Docs |
| --- | --- | --- |
| **CLI** | `install.sh` / `install.ps1` | [CLI Guide](docs/cli.md) |
| **JavaScript / Node.js** | `npm install tracksy` | [JavaScript Guide](docs/javascript.md) |
| **Python** | `pip install tracksy` | [Python Guide](docs/python.md) |
| **Rust** | `tracksy` crate | [Rust Guide](docs/rust.md) |

See also: [Lyrics Providers](docs/lyrics.md) (`better_lyrics`, `lrc_red`, `lrclib`, `bini_lyrics`, `unison`, `megalobiz`).

## Why Tracksy

- **No auth needed**: works out of the box with 5 music catalogs and 6 fast no-auth lyrics providers (word-timed TTML, line-synced LRC, and plain text).
- **One search, every platform**: queries run concurrently and merge matching recordings into one item with every platform's URL and ID.
- **Configure once, reuse everywhere**: one shared `ClientConfig` drives the CLI, Node.js, Python, and Rust.
- **Best quality by default**: downloads via `yt-dlp` (or optional `lucida`) with cover art, tags, and embedded synced lyrics.

## License

[MIT](LICENSE)
