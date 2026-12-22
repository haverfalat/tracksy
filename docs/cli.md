# CLI Guide

`tracksy` uses the exact same `ClientConfig` and Rust core as the Node.js and Python packages.

## Basic Usage

```sh
tracksy "ászka szét vagyok"                        # single track
tracksy "lovecity" --type album                    # album / EP
tracksy "ászka" --type artist                      # full artist discography
tracksy https://open.spotify.com/album/ID          # direct Spotify/Deezer/SoundCloud/YouTube link
```

## Key Flags

### Search & Metadata
| Flag | Description |
| --- | --- |
| `--type track\|album\|ep\|artist` | Query mode (default: `track`) |
| `--artist <name>` | Add artist name to a song or album query |
| `--providers <list>` | Comma-separated catalog providers (`deezer,itunes,soundcloud,youtube_music,spotify`). Works in **all** modes including `--type artist` and enrichment. |
| `--country <code>` | Two-letter storefront code (e.g. `US`, `HU`) |
| `--limit <1-50>` | Results per provider (default: `10`) |
| `--search-timeout <secs>` | Search timeout per provider |
| `--pick <n>` | Select ranked result `#n` (1-indexed) |
| `--max-tracks <n>` | Limit album/artist expansion |

### Downloading & Quality
| Flag | Description |
| --- | --- |
| `-o, --output <dir>` | Parent download directory (default: `.`) |
| `-f, --format <fmt>` | `mp3` (default, 320 kbps), `m4a`, `flac`, `wav`, `opus`, `aac`, `vorbis`, `alac`, `original` |
| `--quality best\|worst` | Source selection (default: `best`; forces max encoder quality for lossy formats) |
| `--bitrate <kbps>` | Explicit lossy bitrate (8–1536) |
| `--source <list>` | Comma-separated download platforms in priority order (e.g. `--source soundcloud,youtube_music`) |
| `--downloader <id>` | Restrict to one downloader (`yt-dlp` or `lucida`) |
| `-j, --jobs <1-16>` | Concurrent downloads (defaults to CPU count, capped at 8) |
| `--no-enrich` | Skip cross-platform source/metadata enrichment |
| `--no-fallback` | Stop on first downloader failure |
| `--timeout <secs>` | Per-track download timeout |
| `--config <path>` | Load full `ClientConfig` from a JSON file |

### Lyrics
| Flag | Description |
| --- | --- |
| `--lyrics-only` | Fetch lyrics without downloading audio (prints LRC to stdout for singles, or saves files with `--lrc` / `--output` / collections) |
| `--lrc` | Save sidecar `.lrc` (or `.txt`) file next to each downloaded audio file |
| `--no-lyrics` | Disable automatic lyrics embedding |
| `--lyrics-providers <list>` | Comma-separated priority list (`better_lyrics,lrc_red,lrclib,bini_lyrics,unison,megalobiz`) |

### Naming Templates
- `--single-template` (default: `{artist} - {title}`)
- `--collection-template` (default: `{album_artist} - {album}/{track:02} {artist} - {title}`)
- Placeholders: `{artist}`, `{album_artist}`, `{album}`, `{title}`, `{track}` / `{track:02}`, `{year}`, `{ext}`

### Display
- `--dry-run` — show resolved track list without downloading
- `--json` — machine-readable JSON output
- `-q, --quiet` — suppress progress and normal output
- `-v, --verbose` — show full track/source list, full paths, and untruncated errors
- `--color auto\|always\|never`
