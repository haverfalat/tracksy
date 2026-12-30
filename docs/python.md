# Python Guide

## Install

```sh
pip install tracksy
```

Requires Python 3.9+. To download audio, `yt-dlp` and `ffmpeg` must be on `PATH`.

## Configure Once, Reuse Everywhere

```python
import tracksy

client = tracksy.Tracksy({
    "providers": ["soundcloud", "deezer", "spotify", "itunes", "youtube_music"],
    "sources": ["soundcloud", "youtube_music"],
    "country": "HU",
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
        "bitrateKbps": 320,  # optional; mp3 defaults to 320 when quality is "best"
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

All fields are optional. `tracksy.Tracksy()` works with sensible defaults (`yt-dlp` registered automatically, `mp3` 320 kbps, best quality, all metadata providers, all 6 no-auth lyrics providers, lyrics auto-embedding enabled).

## Spicy Lyrics

Configure the client in code. The package ignores CLI settings and omits the secret from configuration snapshots. Use a server key only in a trusted process. Display results with [the required attribution](lyrics.md#spicy-lyrics).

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

## API Reference

All methods release the Python GIL while Rust performs async network/IO work.

### Config & Inspection
- **`client.config()`** → active `ClientConfig` dict snapshot
- **`client.metadata_providers()`** → `["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"]`
- **`client.lyrics_providers()`** → `["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz", "spicy_lyrics"]`
- **`client.downloaders()`** → registered downloader instances

### Search & Metadata
- **`client.search(query, options=None)`**
  Searches all configured providers concurrently and automatically deduplicates matching recordings (merging their `sources`).
  - `options`: `{"kind": "track" | "album", "limit": int, "country": str, "providers": list[str]}`
  - Returns: `{"items": list[dict], "failures": list[dict]}`
- **`client.resolve(input, options=None)`**
  Resolves a search query or URL into `{"title", "kind", "tracks", "limited"}`.
  - `options`: `{"mode": "track" | "album" | "ep" | "artist", "artist": str, "pick": int, "maxTracks": int, "country": str, "providers": list[str], "searchLimit": int}`
- **`client.resolve_artist(artist, options=None)`**
  Shortcut for `resolve` with `mode="artist"`. Respects `providers`.
- **`client.resolve_link(url, max_tracks=None)`**
  Resolves any Spotify, Deezer, SoundCloud, or YouTube/Music URL.
- **`client.enrich_track(track, options=None)`**
  Adds cross-platform source links and missing album/ISRC/release date/artwork metadata to a track.
  - `options`: `{"country": str, "providers": list[str]}`
- **`client.deduplicate(items)`**
  Deduplicates a list of track dicts using Tracksy's matching rules.

### Lyrics
- **`client.lyrics(track_or_query, options=None)`**
  Accepts **either** a resolved track dict **or** `{"title", "artist", "album"?, "durationMs"?, "isrc"?}`.
  - `options`: `{"providers": list[str]}`
  - Returns `None` if not found, or `{"provider", "sync", "plain", "lrc", "lines", "instrumental"}`.

```python
lyrics = client.lyrics(
    {"title": "Blinding Lights", "artist": "The Weeknd", "durationMs": 200000},
    {"providers": ["better_lyrics", "lrc_red", "lrclib"]},
)
print(lyrics["provider"], lyrics["sync"])
```

### Downloading
- **`client.download_candidates(track, options=None)`** → lists compatible downloader routes
- **`client.download(track, options=None)`** → downloads a single track dict
- **`client.download_source(source, options=None)`** → downloads a direct `{"provider", "id", "url"}`
- **`client.download_collection(tracks, collection, options=None, progress=None)`** → downloads a list of tracks concurrently
- **`client.run(input, options=None, progress=None)`** → full pipeline: resolve + enrich + lyrics + download
  - `options`: `{"resolve": {...}, "collection": {...}}`
  - `progress`: callback `fn(event: dict)` where `event["type"]` is `"track_started"`, `"download"`, or `"track_finished"`.
- **`client.register_downloader(config)`** → register an additional `yt_dlp` or `lucida` downloader instance.

## Common Examples

```python
# Search across all providers at once
results = client.search("aszka szet vagyok")
print(results["items"][0]["sources"])

# Get artist discography from Spotify only (no download)
artist = client.resolve_artist("ászka", {"providers": ["spotify"]})
print(len(artist["tracks"]))

# Download an album with progress callback and .lrc sidecars
def on_progress(event):
    if event["type"] == "track_finished":
        print(event["title"], event.get("saved"), event.get("error"))

summary = client.run(
    "lovecity",
    {"resolve": {"mode": "album"}, "collection": {"lyrics": {"saveLrc": True}}},
    on_progress,
)
print(summary["summary"]["completed"], summary["summary"]["failed"])
```
