# JavaScript / Node.js Guide

## Install

```sh
npm install tracksy
```

Requires Node.js 22+ (native addon built via `napi-rs`). To download audio, `yt-dlp` and `ffmpeg` must be on `PATH`.

## Configure Once, Reuse Everywhere

```js
import { Tracksy } from "tracksy";

const client = new Tracksy({
  providers: ["soundcloud", "deezer", "spotify", "itunes", "youtube_music"],
  sources: ["soundcloud", "youtube_music"],
  country: "HU",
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
    bitrateKbps: 320,  // optional; mp3 defaults to 320 when quality is "best"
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

All fields are optional. `new Tracksy()` works with sensible defaults (`yt-dlp` registered automatically, `mp3` 320 kbps, best quality, all metadata providers, all 6 no-auth lyrics providers, lyrics auto-embedding enabled).

## Spicy Lyrics

Configure the client in code. The package ignores CLI settings and omits the secret from configuration snapshots. Use a server key only in a trusted process. Display results with [the required attribution](lyrics.md#spicy-lyrics).

```js
import { Tracksy } from "tracksy";

const secretKey = process.env.SPICY_LYRICS_SECRET_KEY;
if (!secretKey) throw new Error("Missing Spicy Lyrics key");
const client = new Tracksy({
  lyrics: { providers: ["spicy_lyrics"], spicyLyrics: { secretKey } },
});
const result = await client.lyrics({ spotifyId: "3D8NPb3UjTzQsomY6EuhOU" });
```

## API Reference

### Config & Inspection
- **`client.config()`** → returns active `ClientConfig` snapshot
- **`client.metadataProviders()`** → returns `["deezer", "itunes", "soundcloud", "youtube_music", "spotify", "musicbrainz"]`
- **`client.lyricsProviders()`** → returns `["better_lyrics", "lrc_red", "lrclib", "bini_lyrics", "unison", "megalobiz", "spicy_lyrics"]`
- **`client.downloaders()`** → returns registered downloader instances

### Search & Metadata
- **`await client.search(query, options?)`**
  Searches all configured providers concurrently and automatically deduplicates matching recordings (merging their `sources`).
  - `options`: `{ kind?: "track" | "album", limit?: number, country?: string, providers?: string[] }`
  - Returns: `{ items: Item[], failures: ProviderFailure[] }`
- **`await client.resolve(input, options?)`**
  Resolves a search query or URL into `{ title, kind, tracks, limited }`.
  - `options`: `{ mode?: "track" | "album" | "ep" | "artist", artist?: string, pick?: number, maxTracks?: number, country?: string, providers?: string[], searchLimit?: number }`
- **`await client.resolveArtist(artist, options?)`**
  Shortcut for `resolve` with `mode: "artist"`. Respects `providers`.
- **`await client.resolveLink(url, options?)`**
  Resolves any Spotify, Deezer, SoundCloud, or YouTube/Music URL (`options`: `{ maxTracks?: number }`).
- **`await client.enrichTrack(track, options?)`**
  Adds cross-platform source links and missing album/ISRC/release date/artwork metadata to a track.
  - `options`: `{ country?: string, providers?: string[] }`
- **`client.deduplicate(items)`**
  Deduplicates an array of `Item` objects using Tracksy's matching rules.

### Lyrics
- **`await client.lyrics(trackOrQuery, options?)`**
  Accepts **either** a resolved track (`Item`) **or** `{ title, artist, album?, durationMs?, isrc? }`.
  - `options`: `{ providers?: string[] }`
  - Returns `null` if not found, or `{ provider, sync: "word" | "line" | "plain", plain, lrc, lines, instrumental }`.

```js
const lyrics = await client.lyrics(
  { title: "Blinding Lights", artist: "The Weeknd", durationMs: 200000 },
  { providers: ["better_lyrics", "lrc_red", "lrclib"] },
);
console.log(lyrics?.provider, lyrics?.sync, lyrics?.lrc);
```

### Downloading
- **`client.downloadCandidates(track, options?)`** → lists compatible downloader routes without downloading
- **`await client.download(track, options?)`** → downloads a single `Item`
- **`await client.downloadSource(source, options?)`** → downloads a direct `{ provider, id, url }`
- **`await client.downloadCollection(tracks, isCollection, options?, progress?)`** → downloads a list of `Item`s concurrently
- **`await client.run(input, options?, progress?)`** → full pipeline: resolve + enrich + lyrics + download
  - `options`: `{ resolve?: ResolveOptions, collection?: CollectionOverrides }`
  - `progress`: Node-style callback `(err, event) => { ... }` where `event.type` is `"track_started"`, `"download"`, or `"track_finished"`.
- **`client.registerDownloader(config)`** → register an additional `yt_dlp` or `lucida` downloader instance.

## Common Examples

```js
// Search once, inspect all cross-platform sources
const { items } = await client.search("aszka szet vagyok");
console.log(items[0].sources);

// Get artist discography from Spotify only (no download)
const artist = await client.resolveArtist("ászka", { providers: ["spotify"] });
console.log(artist.tracks.length);

// Download an entire album with progress updates
await client.run(
  "lovecity",
  { resolve: { mode: "album" }, collection: { lyrics: { saveLrc: true } } },
  (err, event) => {
    if (err) console.error(err);
    else if (event.type === "track_finished") console.log(event.title, event.saved, event.error);
  },
);
```
