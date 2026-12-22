# Tracksy

Search, resolve metadata, fetch synced lyrics, and download audio across Spotify, Deezer, SoundCloud, YouTube Music, and iTunes with no API keys.

Written in Rust and shipped as a CLI, Node.js, Python, and Rust library.

## Why Tracksy

- **No auth needed**: works out of the box with 5 music catalogs and 6 no-auth lyrics providers (word-timed TTML, line-synced LRC, and plain text).
- **One search, every platform**: queries run concurrently and merge matching recordings into a single item with each platform's URL and ID.
- **Configure once, reuse everywhere**: one shared `ClientConfig` drives the CLI, Node.js, Python, and Rust.
- **Best quality by default**: downloads via `yt-dlp` (or optional `lucida`) with cover art, tags, and embedded synced lyrics.

## CLI Quick Start

Requires `yt-dlp` and `ffmpeg` on `PATH` for audio downloads.

```sh
cargo install --git https://github.com/haverfalat/tracksy
```

```sh
# Download a track (MP3 320 kbps, cover art, embedded lyrics)
tracksy "The Weeknd Blinding Lights"

# Download an artist discography with specific providers and sources
tracksy "ászka" --type artist --providers soundcloud,deezer,spotify --source soundcloud,youtube_music

# Fetch synced lyrics only
tracksy "The Weeknd Blinding Lights" --lyrics-only
```

## Platform Docs

- [CLI Guide](docs/cli.md): flags, naming templates, multi-source routing, lyrics options, JSON config
- [JavaScript / Node.js](docs/javascript.md): `npm install tracksy`
- [Python](docs/python.md): `pip install tracksy`
- [Rust](docs/rust.md): Cargo crate and module overview
- [Lyrics Providers](docs/lyrics.md): no-auth backends (`better_lyrics`, `lrc_red`, `lrclib`, `bini_lyrics`, `unison`, `megalobiz`)

## License

[MIT](LICENSE)
