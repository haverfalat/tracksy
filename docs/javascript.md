# JavaScript / Node.js Guide

[README](../README.md) | [CLI](cli.md) | [Python](python.md) | **JavaScript** | [Rust](rust.md) | [Lyrics](lyrics.md)

Native Node.js addon built with `napi-rs` and full TypeScript definitions.

## Install

```sh
npm install tracksy
```

Requires Node.js 22+. For audio downloads, `yt-dlp` and `ffmpeg` must be on `PATH`.

---

## Configuration

Every field in `ClientConfig` is optional. `new Tracksy()` enables everything out of the box: all 6 metadata providers, all 6 no-auth lyrics providers, `yt-dlp` and `lucida` downloaders, cross-platform enrichment, MP3 320 kbps at best quality, fallback retries, and automatic lyrics embedding. Pass options only when you want to disable or customize something.

```js
import { Tracksy } from "tracksy";

const client = new Tracksy({
  providers: ["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"],
  sources: ["soundcloud", "youtube_music"],
  country: "US",
  searchTimeoutMs: 8000,
  searchLimit: 10,
  jobs: 4,
  enrich: true,
  naming: {
    single: "{artist} - {title}",
    collection: "{collection}/{track:02} {artist} - {title}",
  },
  download: {
    directory: "./music",
    format: "mp3",     // mp3 | m4a | flac | wav | opus | aac | vorbis | alac | original
    quality: "best",   // best | worst
    bitrateKbps: 320,  // optional (8-1536); mp3 defaults to 320 when quality is "best"
    timeoutMs: 300000,
    fallback: true,
  },
  lyrics: {
    providers: ["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz"],
    embed: true,
    saveLrc: false,
  },
});
```

---

## API Reference

### Config and Inspection

| Method | Returns |
| --- | --- |
| `client.config()` | Active `ClientConfig` snapshot (secrets omitted) |
| `client.metadataProviders()` | `["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"]` |
| `client.lyricsProviders()` | `["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz", "spicy_lyrics"]` |
| `client.downloaders()` | Registered downloader instances (`yt-dlp`, `lucida`, etc.) |

### Search and Metadata

| Method | Description |
| --- | --- |
| `await client.search(query, options?)` | Concurrent search + deduplication. `options`: `{ kind?: "track" \| "album", limit?: number, country?: string, providers?: string[] }`. Returns `{ items, failures }`. |
| `await client.resolve(input, options?)` | Resolve a query or URL into `{ title, kind, tracks, limited }`. `options`: `{ mode?, artist?, pick?, maxTracks?, country?, providers?, searchLimit? }`. |
| `await client.resolveArtist(artist, options?)` | Shortcut for `resolve` with `mode: "artist"`. Respects `providers`. |
| `await client.resolveLink(url, options?)` | Resolve any Spotify, Deezer, SoundCloud, YouTube/Music, Apple Music, or MusicBrainz link (`options`: `{ maxTracks?: number }`). |
| `await client.enrichTrack(track, options?)` | Backfill cross-platform links, ISRC, album, release date, and artwork (including direct MusicBrainz/Deezer ISRC lookups). `options`: `{ country?, providers? }`. |
| `client.deduplicate(items)` | Deduplicate an array of `Item` objects using Tracksy's matching rules. |

### Lyrics

| Method | Description |
| --- | --- |
| `await client.lyrics(trackOrQuery, options?)` | Accepts a resolved `Item` or `{ title, artist, album?, durationMs?, isrc?, spotifyId?, appleMusicId? }`. `options`: `{ providers?: LyricsProvider[] }`. Returns `null` or `LyricsResult` (see [Lyrics Guide](lyrics.md#response-schema)). |

### Streaming and Downloading

| Method | Description |
| --- | --- |
| `await client.stream(track, options?)` | Resolve a direct playable audio stream URL without downloading. Returns `{ stream: StreamInfo \| null, failures }`. |
| `await client.streamSource(source, options?)` | Resolve a direct playable audio stream URL for a single `{ provider, id, url }` source. |
| `client.downloadCandidates(track, options?)` | List compatible downloader routes without downloading. |
| `await client.download(track, options?)` | Download a single `Item`. |
| `await client.downloadSource(source, options?)` | Download a direct `{ provider, id, url }` source. |
| `await client.downloadCollection(tracks, isCollection, options?, progress?)` | Download an array of `Item`s concurrently. |
| `await client.run(input, options?, progress?)` | Full pipeline: resolve + enrich + lyrics + download + tag. `options`: `{ resolve?, collection? }`. |
| `client.registerDownloader(config)` | Register an additional `yt_dlp` or `lucida` downloader instance. |

Progress callbacks use the Node-style signature `(err, event)` where `event.type` is `"track_started"`, `"download"`, or `"track_finished"`.

---

## Examples

```js
// 1. Search and inspect cross-platform links + ISRC
const { items } = await client.search("The Weeknd Blinding Lights");
console.log(items[0].isrc, items[0].sources);

// 2. Fetch synced lyrics for a track
const lyrics = await client.lyrics(items[0]);
console.log(lyrics?.provider, lyrics?.sync, lyrics?.lrc?.slice(0, 80));

// 3. Download an album with progress updates and .lrc sidecars
await client.run(
  "Daft Punk Discovery",
  { resolve: { mode: "album" }, collection: { lyrics: { saveLrc: true } } },
  (err, event) => {
    if (err) console.error(err);
    else if (event.type === "track_finished") console.log(event.title, event.saved, event.error);
  },
);
```

## Spicy Lyrics

Configure the developer key in code (ignored from CLI settings and omitted from `client.config()` snapshots). Follow the [attribution requirements](lyrics.md#spicy-lyrics-opt-in).

```js
import { Tracksy } from "tracksy";

const secretKey = process.env.SPICY_LYRICS_SECRET_KEY;
if (!secretKey) throw new Error("Missing Spicy Lyrics key");
const client = new Tracksy({
  lyrics: { providers: ["spicy_lyrics"], spicyLyrics: { secretKey } },
});
const result = await client.lyrics({ spotifyId: "3D8NPb3UjTzQsomY6EuhOU" });
```
