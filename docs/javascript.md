# JavaScript / Node.js Guide

[README](../README.md) | [CLI](cli.md) | [Python](python.md) | **JavaScript** | [Rust](rust.md) | [Lyrics](lyrics.md)

Native Node.js addon built with `napi-rs` and full TypeScript definitions. All network and I/O work runs asynchronously on Tokio worker threads without blocking the Node.js event loop.

## Install

```sh
npm install tracksy
```

Requires Node.js 22+. `yt-dlp` and `ffmpeg` are only needed on `PATH` for audio downloads and YouTube Music stream URLs (SoundCloud stream URLs, search, link resolution, and lyrics work with zero external binaries).

---

## Configuration

Every field in `ClientConfig` is optional. `new Tracksy()` enables everything out of the box: all 6 metadata providers, all 6 no-auth lyrics providers, `yt-dlp` and `lucida` downloaders, cross-platform enrichment, MP3 320 kbps at best quality, fallback retries, and automatic lyrics embedding. Pass options only when you want to disable or customize something.

```ts
import { Tracksy } from "tracksy";

// Zero-config client with everything enabled
const client = new Tracksy();

// Or override only what you need
const custom = new Tracksy({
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

## Core Workflows

### 1. Search and Inspect Metadata

```ts
const { items, failures } = await client.search("The Weeknd Blinding Lights", {
  kind: "track",
  limit: 5,
  country: "US",
});
const track = items[0];
console.log(track.title, track.artists, track.isrc, track.releaseDate);
console.log("Sources:", track.sources.map((s) => `${s.provider}: ${s.url}`));
```

### 2. Resolve Playlists, Albums, Artists, and Links

Pass any public Spotify, SoundCloud, YouTube Music, Deezer, Apple Music, or MusicBrainz URL (including short share links) to `resolveLink`:

```ts
const playlist = await client.resolveLink(
  "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M",
  { maxTracks: 25 },
);
console.log(playlist.title, playlist.kind, playlist.tracks.length);

const artist = await client.resolveArtist("Daft Punk", { maxTracks: 50 });
console.log(artist.title, artist.tracks.length);
```

### 3. Get Playable Stream URLs (Music Player Backend)

`stream(track)` returns a direct playable audio URL plus any required HTTP headers. If a track came only from Spotify, Deezer, or Apple Music, call `enrichTrack(track)` first so it has a SoundCloud or YouTube Music source:

```ts
let track = (await client.resolveLink("https://open.spotify.com/track/0VjIjW4GlUZAMYd2vXMi3b")).tracks[0];
if (!track.sources.some((s) => s.provider === "soundcloud" || s.provider === "youtube_music")) {
  track = await client.enrichTrack(track);
}

const { stream, failures } = await client.stream(track);
if (stream) {
  console.log("URL:", stream.url);
  console.log("MIME:", stream.mimeType, "Codec:", stream.codec, "Bitrate:", stream.bitrateKbps);
  console.log("Headers:", stream.headers ?? {});
}
```

### 4. Fetch Synced Lyrics

```ts
const lyrics = await client.lyrics(track);
if (lyrics) {
  console.log(lyrics.provider, lyrics.sync);
  for (const line of lyrics.lines.slice(0, 3)) {
    console.log(line.startMs, line.text, line.words?.length ?? 0);
  }
}
```

### 5. Download Albums or Playlists with Progress

Progress callbacks use the Node-style signature `(err, event)`:

```ts
const result = await client.run(
  "Daft Punk Discovery",
  {
    resolve: { mode: "album" },
    collection: {
      download: { directory: "./music", format: "flac" },
      lyrics: { saveLrc: true },
    },
  },
  (err, event) => {
    if (err) return console.error(err);
    if (event.type === "track_started") {
      console.log(`[${event.index}/${event.total}] Starting ${event.title}`);
    } else if (event.type === "track_finished") {
      console.log(`Done: saved=${event.saved} error=${event.error}`);
    }
  },
);
console.log(result.summary.completed, result.summary.failed);
```

---

## Return Shapes

| Type | Fields |
| --- | --- |
| `Item` | `kind`, `title`, `artists`, `album?`, `durationMs?`, `releaseDate?`, `isrc?`, `artworkUrl?`, `sources: Source[]` |
| `Source` | `provider`, `id`, `url` |
| `SearchResult` | `{ items: Item[], failures: { provider, message }[] }` |
| `Resolved` | `{ title: string, kind: "track" \| "album" \| "playlist" \| "artist", tracks: Item[], limited: boolean }` |
| `StreamOutcome` | `{ stream: StreamInfo \| null, failures: DownloadFailure[] }` |
| `StreamInfo` | `{ downloader, source, url, mimeType?, extension?, codec?, bitrateKbps?, durationMs?, headers? }` |
| `LyricsResult` | `{ provider, sync, plain, lrc?, lines, instrumental, attribution? }` (see [Lyrics Guide](lyrics.md#response-schema)) |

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
| `await client.search(query, options?)` | Concurrent search + deduplication. `options`: `{ kind?: "track" \| "album", limit?: number, country?: string, providers?: string[] }`. |
| `await client.resolve(input, options?)` | Resolve a query or URL. `options`: `{ mode?, artist?, pick?, maxTracks?, country?, providers?, searchLimit? }`. |
| `await client.resolveArtist(artist, options?)` | Shortcut for `resolve` with `mode: "artist"`. |
| `await client.resolveLink(url, options?)` | Resolve any Spotify, Deezer, SoundCloud, YouTube/Music, Apple Music, or MusicBrainz link (`options`: `{ maxTracks?: number }`). |
| `await client.enrichTrack(track, options?)` | Backfill cross-platform links, ISRC, album, release date, and artwork. `options`: `{ country?, providers? }`. |
| `client.deduplicate(items)` | Deduplicate an array of `Item` objects using Tracksy's matching rules. |

### Lyrics, Streaming, and Downloading

| Method | Description |
| --- | --- |
| `await client.lyrics(trackOrQuery, options?)` | Accepts a resolved `Item` or `{ title, artist, album?, durationMs?, isrc?, spotifyId?, appleMusicId? }`. `options`: `{ providers?: LyricsProvider[] }`. |
| `await client.stream(track, options?)` | Resolve a direct playable audio stream URL without downloading. |
| `await client.streamSource(source, options?)` | Resolve a direct playable audio stream URL for a single `{ provider, id, url }` source. |
| `client.downloadCandidates(track, options?)` | List compatible downloader routes without downloading. |
| `await client.download(track, options?)` | Download a single `Item`. |
| `await client.downloadSource(source, options?)` | Download a direct `{ provider, id, url }` source. |
| `await client.downloadCollection(tracks, isCollection, options?, progress?)` | Download an array of `Item`s concurrently. |
| `await client.run(input, options?, progress?)` | Full pipeline: resolve + enrich + lyrics + download + tag. `options`: `{ resolve?, collection? }`. |
| `client.registerDownloader(config)` | Register an additional `yt_dlp` or `lucida` downloader instance. |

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
