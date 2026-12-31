# Python Guide

[README](../README.md) | [CLI](cli.md) | **Python** | [JavaScript](javascript.md) | [Rust](rust.md) | [Lyrics](lyrics.md)

Native Python bindings powered by Rust (`PyO3`). All network and I/O calls release the Python GIL so you can safely use `tracksy` alongside threads or `asyncio.to_thread`.

## Install

```sh
pip install tracksy
```

Requires Python 3.9+. `yt-dlp` and `ffmpeg` are only needed on `PATH` for audio downloads and YouTube Music stream URLs (SoundCloud stream URLs, search, link resolution, and lyrics work with zero external binaries).

---

## Configuration

Every field in `ClientConfig` is optional. `tracksy.Tracksy()` enables everything out of the box: all 6 metadata providers, all 6 no-auth lyrics providers, `yt-dlp` and `lucida` downloaders, cross-platform enrichment, MP3 320 kbps at best quality, fallback retries, and automatic lyrics embedding. Pass options only when you want to disable or customize something.

```python
import tracksy

# Zero-config client with everything enabled
client = tracksy.Tracksy()

# Or override only what you need
custom = tracksy.Tracksy({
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

## Core Workflows

### 1. Search and Inspect Metadata

```python
res = client.search("The Weeknd Blinding Lights", {"kind": "track", "limit": 5, "country": "US"})
track = res["items"][0]
print(track["title"], track["artists"], track["isrc"], track["releaseDate"])
for src in track["sources"]:
    print(" ", src["provider"], src["url"])
```

### 2. Resolve Playlists, Albums, Artists, and Links

Pass any public Spotify, SoundCloud, YouTube Music, Deezer, Apple Music, or MusicBrainz URL (including short share links) to `resolve_link`:

```python
playlist = client.resolve_link(
    "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M",
    max_tracks=25,
)
print(playlist["title"], playlist["kind"], len(playlist["tracks"]))

artist = client.resolve_artist("Daft Punk", {"maxTracks": 50})
print(artist["title"], len(artist["tracks"]))
```

### 3. Get Playable Stream URLs (Music Player Backend)

`stream(track)` returns a direct playable audio URL plus any required HTTP headers. If a track came only from Spotify, Deezer, or Apple Music, call `enrich_track(track)` first so it has a SoundCloud or YouTube Music source:

```python
track = client.resolve_link("https://open.spotify.com/track/0VjIjW4GlUZAMYd2vXMi3b")["tracks"][0]
if not any(s["provider"] in ("soundcloud", "youtube_music") for s in track["sources"]):
    track = client.enrich_track(track)

outcome = client.stream(track)
stream = outcome["stream"]
if stream:
    print("URL:", stream["url"])
    print("MIME:", stream["mimeType"], "Codec:", stream["codec"], "Bitrate:", stream["bitrateKbps"])
    print("Headers:", stream.get("headers", {}))
```

### 4. Fetch Synced Lyrics

```python
lyrics = client.lyrics(track)
if lyrics:
    print(lyrics["provider"], lyrics["sync"])
    for line in lyrics["lines"][:3]:
        print(line.get("startMs"), line["text"], len(line.get("words", [])))
```

### 5. Download Albums or Playlists with Progress

```python
def on_progress(event):
    kind = event["type"]
    if kind == "track_started":
        print(f"[{event['index']}/{event['total']}] Starting {event['title']}")
    elif kind == "download":
        dl = event["progress"]
        if dl.get("percent") is not None:
            print(f"  {dl['percent']:.1f}% ({dl.get('stage')})")
    elif kind == "track_finished":
        print(f"  Done: saved={event.get('saved')} error={event.get('error')}")

summary = client.run(
    "Daft Punk Discovery",
    {
        "resolve": {"mode": "album"},
        "collection": {
            "download": {"directory": "./music", "format": "flac"},
            "lyrics": {"saveLrc": True},
        },
    },
    on_progress,
)
print(summary["summary"]["completed"], summary["summary"]["failed"])
```

---

## Return Shapes

| Object | Fields |
| --- | --- |
| `Item` (track/album) | `kind`, `title`, `artists`, `album`, `durationMs`, `releaseDate`, `isrc`, `artworkUrl`, `sources` (`list[{"provider", "id", "url"}]`) |
| `SearchResult` | `{"items": list[Item], "failures": list[{"provider", "message"}]}` |
| `Resolved` | `{"title": str, "kind": "track" \| "album" \| "playlist" \| "artist", "tracks": list[Item], "limited": bool}` |
| `StreamOutcome` | `{"stream": {"downloader", "source", "url", "mimeType", "extension", "codec", "bitrateKbps", "durationMs", "headers"} \| None, "failures": list[...]}` |
| `DownloadOutcome` | `{"download": {"downloader", "source", "files": list[{"path", "extension", "bytes"}]} \| None, "failures": list[...]}` |
| `Lyrics` | `{"provider", "sync", "plain", "lrc", "lines", "instrumental", "attribution"?}` (see [Lyrics Guide](lyrics.md#response-schema)) |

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
| `client.search(query, options=None)` | Concurrent search + deduplication. `options`: `{"kind": "track" \| "album", "limit": int, "country": str, "providers": list[str]}`. |
| `client.resolve(input, options=None)` | Resolve a query or URL. `options`: `{"mode", "artist", "pick", "maxTracks", "country", "providers", "searchLimit"}`. |
| `client.resolve_artist(artist, options=None)` | Shortcut for `resolve` with `mode="artist"`. |
| `client.resolve_link(url, max_tracks=None)` | Resolve any Spotify, Deezer, SoundCloud, YouTube/Music, Apple Music, or MusicBrainz link. |
| `client.enrich_track(track, options=None)` | Backfill cross-platform links, ISRC, album, release date, and artwork. `options`: `{"country", "providers"}`. |
| `client.deduplicate(items)` | Deduplicate a list of track dicts using Tracksy's matching rules. |

### Lyrics, Streaming, and Downloading

| Method | Description |
| --- | --- |
| `client.lyrics(track_or_query, options=None)` | Accepts a resolved track dict or `{"title", "artist", "album"?, "durationMs"?, "isrc"?, "spotifyId"?, "appleMusicId"?}`. `options`: `{"providers": list[str]}`. |
| `client.stream(track, options=None)` | Resolve a direct playable audio stream URL without downloading. |
| `client.stream_source(source, options=None)` | Resolve a direct playable audio stream URL for a single `{"provider", "id", "url"}` source. |
| `client.download_candidates(track, options=None)` | List compatible downloader routes without downloading. |
| `client.download(track, options=None)` | Download a single track dict. |
| `client.download_source(source, options=None)` | Download a direct `{"provider", "id", "url"}` source. |
| `client.download_collection(tracks, collection, options=None, progress=None)` | Download a list of tracks concurrently. |
| `client.run(input, options=None, progress=None)` | Full pipeline: resolve + enrich + lyrics + download + tag. `options`: `{"resolve": {...}, "collection": {...}}`. |
| `client.register_downloader(config)` | Register an additional `yt_dlp` or `lucida` downloader instance. |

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
