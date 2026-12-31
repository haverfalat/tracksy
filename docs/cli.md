# CLI Guide

[README](../README.md) | **CLI** | [Python](python.md) | [JavaScript](javascript.md) | [Rust](rust.md) | [Lyrics](lyrics.md)

The `tracksy` CLI runs on the same `ClientConfig` and Rust core as the Python, Node.js, and Rust libraries.

> [!NOTE]
> `yt-dlp` and `ffmpeg` are required on `PATH` only for audio downloads. Search, `--dry-run`, link resolution, and `--lyrics-only` need no external binaries. Tagging and cover art embedding run in pure Rust via `lofty`.

---

## Quick Examples

```sh
tracksy "The Weeknd Blinding Lights"                                # single track (MP3 320 kbps + cover + synced lyrics)
tracksy "Daft Punk Discovery" --type album                          # album or EP
tracksy "Daft Punk" --type artist --format flac --lrc               # full artist discography + .lrc sidecars
tracksy "https://open.spotify.com/album/3dzwayfKJFk9mNM63fA3HO"     # direct link (type detected automatically)
tracksy "The Weeknd Blinding Lights" --lyrics-only                  # print synced LRC lyrics to stdout
tracksy "https://musicbrainz.org/release/MBID" --dry-run --verbose  # preview output paths and source URLs
```

---

## Self-Update (`tracksy update`)

```sh
tracksy update          # download and install the latest GitHub Release binary
tracksy update --check  # check whether a newer release is available without installing
tracksy update --force  # reinstall the latest release even if already up to date
```

---

## Persistent Settings (`tracksy config`)

```sh
tracksy config setup                                 # create starter config file (alias: init)
tracksy config setup --spicy-lyrics                  # create starter config with Spicy Lyrics first
tracksy config path                                  # print active config file path
tracksy config set jobs 4                            # set any dotted ClientConfig key
tracksy config set download.format flac              # set nested fields
tracksy config set lyrics.providers spicy_lyrics,lrclib
tracksy config show                                  # print saved JSON
tracksy config check                                 # validate config and report SPICY_LYRICS_SECRET_KEY status
tracksy config unset lyrics.providers                # restore a setting to its default
```

- **Precedence:** CLI flags > `--config PATH` > `TRACKSY_CONFIG` env var > default user config (`%APPDATA%\tracksy\config.json` on Windows, `~/.config/tracksy/config.json` on Linux, `~/Library/Application Support/tracksy/config.json` on macOS).
- `config set` accepts JSON values, plain strings, and comma-separated lists for `providers` and `sources`.
- `config setup` refuses to overwrite an existing file.
- Developer keys are never stored in CLI config files; pass `SPICY_LYRICS_SECRET_KEY` through the environment.

---

## Flags Reference

### Search and Metadata

| Flag | Description |
| --- | --- |
| `--type track\|album\|ep\|artist` | Query mode (default: `track`) |
| `--artist <name>` | Add artist name to a track or album query |
| `--providers <list>` | Comma-separated catalogs (`deezer,itunes,soundcloud,youtube_music,spotify,musicbrainz`). Applies to search, `--type artist`, and enrichment. |
| `--country <code>` | Two-letter storefront code, e.g. `US`, `HU`, `GB` (default: `US`) |
| `--limit <1-50>` | Results per provider (default: `10`) |
| `--search-timeout <secs>` | Per-provider search timeout (default: `8`) |
| `--pick <n>` | Select ranked result `#n` (1-indexed, default: `1`) |
| `--max-tracks <n>` | Cap album, playlist, or artist expansion |

### Downloading and Quality

| Flag | Description |
| --- | --- |
| `-o, --output <dir>` | Output directory (default: `.`) |
| `-f, --format <fmt>` | `mp3` (default, 320 kbps), `m4a`, `flac`, `wav`, `opus`, `aac`, `vorbis`, `alac`, `original` |
| `--quality best\|worst` | Source quality preference (default: `best`; uses max encoder quality for lossy formats) |
| `--bitrate <kbps>` | Explicit lossy bitrate (`8` to `1536`) |
| `--source <list>` | Comma-separated download platforms in priority order (e.g. `soundcloud,youtube_music`) |
| `--downloader <id>` | Restrict to one downloader (`yt-dlp` or `lucida`) |
| `-j, --jobs <1-16>` | Concurrent downloads (default: CPU count, capped at `8`) |
| `--no-enrich` | Skip cross-platform source and ISRC enrichment |
| `--no-fallback` | Stop after the first failed download attempt |
| `--timeout <secs>` | Per-track download timeout (default: `300`) |
| `--config <path>` | Load a `ClientConfig` JSON file for this run |

### Lyrics

| Flag | Description |
| --- | --- |
| `--lyrics-only` | Fetch lyrics without downloading audio (prints LRC for singles, saves files with `--lrc`, `--output`, or collections) |
| `--lrc` | Write a sidecar `.lrc` (or `.txt`) file next to each downloaded audio file |
| `--no-lyrics` | Disable automatic lyrics embedding |
| `--lyrics-providers <list>` | Comma-separated priority list (`better_lyrics,lrc_red,lrclib,bini_lyrics,unison,megalobiz` by default; `spicy_lyrics` opt-in) |

### Display

| Flag | Description |
| --- | --- |
| `--dry-run` | Preview resolved output paths without downloading (combine with `--verbose` to list source URLs) |
| `--no-progress` | Plain one-line-per-result output with no animation (automatic when stdout/stderr is redirected) |
| `--json` | Machine-readable JSON output |
| `-q, --quiet` | Suppress progress and normal output |
| `-v, --verbose` | Print full track/source lists, full paths, and untruncated errors |
| `--color auto\|always\|never` | Control ANSI color output |

---

## Source Selection and Retries

With `--quality best` (default), Tracksy probes compatible sources before downloading and prefers reported lossless audio, then higher reported audio bitrates. Sources with unknown bitrate remain eligible, and an explicit `--source` order always takes priority.

- Metadata probes use at most `8s` or 1/5 of the track timeout (whichever is shorter).
- A failed or stalled attempt falls back to the next compatible source within the remaining budget.
- If all routes fail, Tracksy waits `2s` and retries one eligible transient media transfer error (such as HTTP 403/5xx or connection reset) once within the same budget.
- Pass `--no-fallback` to allow only a single attempt, or `--json` to inspect every attempt and failure.

---

## Naming Templates

| Option | Default |
| --- | --- |
| `--single-template` | `{artist} - {title}` |
| `--collection-template` | `{collection}/{track:02} {artist} - {title}` |

**Available placeholders:** `{collection}`, `{artist}`, `{album_artist}`, `{album}`, `{title}`, `{track}` / `{track:02}` (zero-padded width `1` to `12`), `{year}`, `{ext}`.

| Input Type | Default Relative Path |
| --- | --- |
| Single track | `Artist, Guest - Song.mp3` |
| Album or EP | `Artist - Release/01 Artist - Song.mp3` |
| Artist (multi-track release) | `Artist/Release/01 Artist, Guest - Song.mp3` |
| Artist (single / missing album) | `Artist/Artist - Song.mp3` |
| Playlist | `Playlist/01 Artist - Song.mp3` |

> [!TIP]
> Artist downloads automatically group tracks by release title and restart track numbering per release. Playlists keep queue order across artists. Sidecar lyrics use the exact same paths.
