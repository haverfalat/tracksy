# Python Guide

[README](../README.md) | [CLI](cli.md) | **Python** | [JavaScript](javascript.md) | [Rust](rust.md) | [Lyrics](lyrics.md)

Native Python bindings powered by Rust (`PyO3`). All network and I/O calls release the Python GIL.

## Install

```sh
pip install tracksy
```

Requires Python 3.9+. For audio downloads, `yt-dlp` and `ffmpeg` must be on `PATH`.

---

## Configuration

Every field in `ClientConfig` is optional. `tracksy.Tracksy()` enables everything out of the box: all 6 metadata providers, all 6 no-auth lyrics providers, `yt-dlp` and `lucida` downloaders, cross-platform enrichment, MP3 320 kbps at best quality, fallback retries, and automatic lyrics embedding. Pass options only when you want to disable or customize something.

```python
import tracksy

client = tracksy.Tracksy({
    "providers": ["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"],
    "sources": ["soundcloud", "youtube_music"],
    "country": "US",
    "searchTimeoutMs": 8000,
    "searchLimit": 10,
    "jobs": 4,
    "enrich": True,
    "naming": {
        "single": "{artist} - {title}",
        "collection": "{collection}/{track:02} {artist} - {title}",
    },
    "download": {
        "directory": "./music",
        "format": "mp3",     # mp3 | m4a | flac | wav | opus | aac | vorbis | alac | original
        "quality": "best",   # best | worst
        "bitrateKbps": 320,  # optional (8-1536); mp3 defaults to 320 when quality is "best"
        "timeoutMs": 300000,
        "fallback": True,
    },
    "lyrics": {
        "providers": ["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz"],
        "embed": True,
        "saveLrc": False,
    },
})
```

---

## API Reference

### Config and Inspection

| Method | Returns |
| --- | --- |
| `client.config()` | Active `ClientConfig` dict snapshot (secrets omitted) |
| `client.metadata_providers()` | `["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"]` |
| `client.lyrics_providers()` | `["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz", "spicy_lyrics"]` |
| `client.downloaders()` | Registered downloader instances (`yt-dlp`, `lucida`, etc.) |

### Search and Metadata

| Method | Description |
| --- | --- |
| `client.search(query, options=None)` | Concurrent search + deduplication. `options`: `{"kind": "track" \| "album", "limit": int, "country": str, "providers": list[str]}`. Returns `{"items", "failures"}`. |
| `client.resolve(input, options=None)` | Resolve a query or URL into `{"title", "kind", "tracks", "limited"}`. `options`: `{"mode", "artist", "pick", "maxTracks", "country", "providers", "searchLimit"}`. |
| `client.resolve_artist(artist, options=None)` | Shortcut for `resolve` with `mode="artist"`. Respects `providers`. |
| `client.resolve_link(url, max_tracks=None)` | Resolve any Spotify, Deezer, SoundCloud, YouTube/Music, Apple Music, or MusicBrainz link. |
| `client.enrich_track(track, options=None)` | Backfill cross-platform links, ISRC, album, release date, and artwork (including direct MusicBrainz/Deezer ISRC lookups). `options`: `{"country", "providers"}`. |
| `client.deduplicate(items)` | Deduplicate a list of track dicts using Tracksy's matching rules. |

### Lyrics

| Method | Description |
| --- | --- |
| `client.lyrics(track_or_query, options=None)` | Accepts a resolved track dict or `{"title", "artist", "album"?, "durationMs"?, "isrc"?, "spotifyId"?, "appleMusicId"?}`. `options`: `{"providers": list[str]}`. Returns `None` or a lyrics dict (see [Lyrics Guide](lyrics.md#response-schema)). |

### Streaming and Downloading

| Method | Description |
| --- | --- |
| `client.stream(track, options=None)` | Resolve a direct playable audio stream URL without downloading. Returns `{"stream": {"downloader", "source", "url", "mimeType", "extension", "codec", "bitrateKbps", "durationMs", "headers"} \| None, "failures": [...]}`. |
| `client.stream_source(source, options=None)` | Resolve a direct playable audio stream URL for a single `{"provider", "id", "url"}` source. |
| `client.download_candidates(track, options=None)` | List compatible downloader routes without downloading. |
| `client.download(track, options=None)` | Download a single track dict. |
| `client.download_source(source, options=None)` | Download a direct `{"provider", "id", "url"}` source. |
| `client.download_collection(tracks, collection, options=None, progress=None)` | Download a list of tracks concurrently. |
| `client.run(input, options=None, progress=None)` | Full pipeline: resolve + enrich + lyrics + download + tag. `options`: `{"resolve": {...}, "collection": {...}}`. |
| `client.register_downloader(config)` | Register an additional `yt_dlp` or `lucida` downloader instance. |

Progress callbacks receive `event: dict` where `event["type"]` is `"track_started"`, `"download"`, or `"track_finished"`.

---

## Examples

```python
# 1. Search and inspect cross-platform links + ISRC
results = client.search("The Weeknd Blinding Lights")
track = results["items"][0]
print(track["isrc"], track["sources"])

# 2. Fetch synced lyrics for a track
lyrics = client.lyrics(track)
print(lyrics["provider"], lyrics["sync"], lyrics["lrc"][:80])

# 3. Download an album with progress updates and .lrc sidecars
def on_progress(event):
    if event["type"] == "track_finished":
        print(event["title"], event.get("saved"), event.get("error"))

summary = client.run(
    "Daft Punk Discovery",
    {"resolve": {"mode": "album"}, "collection": {"lyrics": {"saveLrc": True}}},
    on_progress,
)
print(summary["summary"]["completed"], summary["summary"]["failed"])
```

## Spicy Lyrics

Configure the developer key in code (ignored from CLI settings and omitted from `client.config()` snapshots). Follow the [attribution requirements](lyrics.md#spicy-lyrics-opt-in).

```python
import os
import tracksy

client = tracksy.Tracksy({
    "lyrics": {
        "providers": ["spicy_lyrics"],
        "spicyLyrics": {"secretKey": os.environ["SPICY_LYRICS_SECRET_KEY"]},
    },
})
result = client.lyrics({"spotifyId": "3D8NPb3UjTzQsomY6EuhOU"})
```
