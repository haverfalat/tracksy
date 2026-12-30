# CLI Guide

`tracksy` uses the exact same `ClientConfig` and Rust core as the Node.js and Python packages.

## Basic Usage

```sh
tracksy "ászka szét vagyok"                        # single track
tracksy "lovecity" --type album                    # album / EP
tracksy "ászka" --type artist                      # full artist discography
tracksy https://open.spotify.com/album/ID          # direct music link, type detected automatically
```

## Settings

```sh
tracksy config setup
tracksy config path
tracksy config set jobs 4
tracksy config set download.format flac
tracksy config set lyrics.providers spicy_lyrics,lrclib
tracksy config show
tracksy config check
tracksy config unset lyrics.providers
```

`setup` (alias `init`) creates a per-user JSON file and refuses to overwrite an existing one. On Windows the default is `%APPDATA%\tracksy\config.json`. Use `config path` for the exact location on your system. You can also use `set` without running setup. It accepts dotted field names and JSON values or plain strings. Provider and source lists also accept comma-separated names.

`--config PATH` selects a file for one command, then `TRACKSY_CONFIG` takes precedence over the default path. Only one file is read. Command flags override saved settings. Node.js and Python take their settings directly in code.

For a new file, `tracksy config setup --spicy-lyrics` puts [Spicy Lyrics](lyrics.md#spicy-lyrics) first and keeps all six defaults. Supply `SPICY_LYRICS_SECRET_KEY` through the environment. `config check` reports whether the key is present without displaying it or contacting the service.

## Key Flags

### Search & Metadata
| Flag | Description |
| --- | --- |
| `--type track\|album\|ep\|artist` | Query mode (default: `track`) |
| `--artist <name>` | Add artist name to a song or album query |
| `--providers <list>` | Comma-separated catalog providers (`deezer,itunes,soundcloud,youtube_music,spotify,musicbrainz`). Works in **all** modes including `--type artist` and enrichment. |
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
| `--bitrate <kbps>` | Explicit lossy bitrate (8-1536) |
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
| `--lyrics-providers <list>` | Comma-separated priority list (`better_lyrics,lrc_red,lrclib,bini_lyrics,unison,megalobiz` by default, `spicy_lyrics` optional) |

### Source selection and retries

With the default `--quality best`, Tracksy compares matching sources using metadata before conversion. It prefers reported lossless audio, then higher reported audio bitrates. Bitrate is an estimate across different codecs. Sources with unknown quality remain eligible. An explicit `--source` list takes priority. Equal estimates keep the configured order.

A comparison uses at most eight seconds or one fifth of the track timeout, whichever is shorter. Remaining attempts share the time left. A failed or stalled attempt moves to the next compatible source. If all fail, Tracksy waits two seconds and retries one eligible media transfer error once within the same budget. This includes a 403 during media transfer. A persistent refusal still fails. `--no-fallback` allows one transfer attempt. `--no-enrich` limits the candidates to sources already on the track. Use `--json` to see the individual failures and the successful source.

### Naming Templates
- `--single-template` (default: `{artist} - {title}`)
- `--collection-template` defaults to `{collection}/{track:02} {artist} - {title}`.
- `{collection}` selects the folders below. Templates without it control the full relative path.
- Placeholders: `{artist}`, `{album_artist}`, `{album}`, `{title}`, `{track}` / `{track:02}`, `{year}`, `{ext}`

| Input | Default path below the output directory |
| --- | --- |
| Song | `Artist, Guest - Song.mp3` |
| Album or EP | `Artist - Release/01 Artist - Song.mp3` |
| Artist, multi-track release | `Artist/Release/01 Artist, Guest - Song.mp3` |
| Artist, one-off or missing album | `Artist/Artist - Song.mp3` |
| Playlist | `Playlist/01 Artist - Song.mp3` |

Artist downloads group tracks by release title and restart numbering for each release. When the queue is limited, a lone track with a distinct album title keeps its album folder. Playlists use queue order across all artists. Lyrics use the same paths. An explicit album link keeps its folder even for a one-track release.

### Display
- `--dry-run` previews numbered output paths. Add `--verbose` for source URLs.
- `--no-progress` keeps one line per result without animation. Redirected output also uses this mode.
- `--json`: machine-readable JSON output
- `-q, --quiet`: suppress progress and normal output
- `-v, --verbose`: show full track/source list, full paths, and untruncated errors
- `--color auto\|always\|never`
