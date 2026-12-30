# Tracksy

Search, resolve metadata, fetch synced lyrics, and download audio across Spotify, Deezer, SoundCloud, YouTube Music, iTunes, and MusicBrainz with no API keys.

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

## Personal settings

Run `tracksy config setup` once, then use `tracksy config set jobs 4` or `tracksy config set download.format flac`. See [CLI settings](docs/cli.md#settings) for file locations and overrides.

The six default lyrics providers require no credentials. [Spicy Lyrics](docs/lyrics.md#spicy-lyrics) is opt-in and uses a developer key (`SPICY_LYRICS_SECRET_KEY`).

## Music links

Pass an HTTPS link directly to the CLI or to the Rust, Node.js or Python resolver. The link determines the type. Albums, EPs and singles use the service's album links.

| Service | Supported music links |
| --- | --- |
| Spotify | Tracks, albums, artists and public playlists, including Spotify URIs and localized or embedded links |
| YouTube Music and YouTube | Watch, short, Shorts, live and embed links, albums, playlists, artist channels and handles |
| Deezer | Tracks, albums, artists and playlists |
| SoundCloud | Tracks, sets and profile uploads |
| Apple Music and iTunes | Songs, albums, artists and album links with a selected song |
| MusicBrainz | Recordings, releases, and artists (including Cover Art Archive art, ISRCs, and cross-platform URL relations) |

Spotify playlists include the music tracks exposed by the public embed. Large playlists may be incomplete. YouTube Music artist links return the artist's songs list. Apple Music lookups return up to 200 songs in the linked storefront. Private libraries and personalized radio mixes are unsupported.

    tracksy "https://open.spotify.com/album/3dzwayfKJFk9mNM63fA3HO" --dry-run
    tracksy "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M" --max-tracks 5 --dry-run
    tracksy "https://music.youtube.com/browse/MPREb_K8qWMWVqXGi" --dry-run

## Use as a Package

| Platform | Install | Docs |
| --- | --- | --- |
| **CLI** | `install.sh` / `install.ps1` | [CLI Guide](docs/cli.md) |
| **JavaScript / Node.js** | `npm install tracksy` | [JavaScript Guide](docs/javascript.md) |
| **Python** | `pip install tracksy` | [Python Guide](docs/python.md) |
| **Rust** | `tracksy` crate | [Rust Guide](docs/rust.md) |

See also: [Lyrics Providers](docs/lyrics.md) (`better_lyrics`, `lrc_red`, `lrclib`, `bini_lyrics`, `unison`, `megalobiz`).

## Why Tracksy

- **No auth needed**: works out of the box with 6 music catalogs and 6 fast no-auth lyrics providers (word-timed TTML, line-synced LRC, and plain text).
- **One search, every platform**: queries run concurrently and merge matching recordings into one item with every platform's URL and ID.
- **Configure once, reuse everywhere**: one shared `ClientConfig` drives the CLI, Node.js, Python, and Rust.
- **Best quality by default**: downloads via `yt-dlp` (or optional `lucida`) with cover art, tags, and embedded synced lyrics.

## License

[MIT](LICENSE)
