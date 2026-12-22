# Downloader providers

Tracksy's metadata providers find recordings and populate their `sources`. A downloader configuration declares the platforms it accepts. The registry combines those declarations with a recording's source links, requested format, and quality to select a compatible download route.

`SourcePlatform` names a streaming service. `Provider` remains a Rust compatibility alias. JavaScript source records keep the existing `{ provider, id, url }` schema. A downloader's `id` names a configured instance, while `engine` selects its implementation. Multiple configurations of one engine can use different IDs and settings.

## JavaScript

```js
import { Tracksy } from "tracksy";

const client = new Tracksy();
client.registerDownloader({ id: "yt", engine: "yt_dlp" });

const results = await client.search("ászka szét vagyok");
const track = results.items.find(
  (track) => track.title === "szét vagyok" && track.artists.includes("ászka"),
);
if (!track) throw new Error("Recording was not found");

console.log(client.metadataProviders());
console.log(client.downloaders());
console.log(client.downloadCandidates(track, { format: "mp3" }));

const outcome = await client.download(track, {
  directory: "downloads",
  downloader: "yt",
  source: "soundcloud",
  format: "mp3",
  bitrateKbps: 320,
  timeoutMs: 60000,
});
console.log(outcome);
```

`downloadSource({ provider, id, url }, options)` accepts a source directly, including Qobuz, TIDAL, and Amazon Music URLs obtained outside Tracksy's current search providers.

The full Lucida-first example is [examples/download.js](../examples/download.js). Running it starts a download. It uses a locally installed Lucida binary and falls back to yt-dlp. Runtime support requires Node.js or Bun plus the configured downloader executables. FFmpeg is needed for extraction, conversion, and metadata operations used by yt-dlp.

## Built-in adapters

| Engine | Declared platforms | Formats and quality |
| --- | --- | --- |
| `lucida` | `qobuz`, `tidal`, `amazon_music`, `soundcloud` | `original`, with `best` requesting the CLI's original-quality behavior |
| `yt_dlp` | `youtube_music`, `soundcloud` | `original`, `mp3`, `flac`, `m4a`, `opus`, `wav`, `aac`, `vorbis`, `alac`. `best` or `worst` source selection. |

Lucida uses the external `lucida` CLI from jelni/lucida-downloader. The inspected v0.10.0 commit is `55316c92b6306700ddcfad30d5c0915376c05f90`. Its service enum handles the four platforms listed above. Deezer, Yandex, and Grilledcheese are outside this adapter's declared capabilities. Its request code uses original quality and its CLI exposes no codec or bitrate selection. These limits follow the inspected client. [Lucida source](https://github.com/jelni/lucida-downloader/tree/55316c92b6306700ddcfad30d5c0915376c05f90), [yt-dlp options](https://github.com/yt-dlp/yt-dlp#usage-and-options).

A lossless output container requested from yt-dlp can contain audio converted from a lossy source. Actual source quality depends on the platform and recording. `bitrateKbps` sets the requested lossy encoding rate during conversion.

## Configuration

Register each downloader explicitly. The initial registry is empty. Duplicate IDs are rejected.

```js
client.registerDownloader({
  id: "lucida",
  engine: "lucida",
  sources: ["qobuz", "tidal", "soundcloud"],
  options: {
    executable: "/absolute/path/to/lucida",
    country: "auto",
    metadata: true,
    private: true,
    cover: true,
    trackWorkers: 1,
  },
});
```

`sources` narrows the adapter's supported platforms and sets their preference order. Defaults use the adapter's complete list. Registry order sets downloader priority. Candidate ordering uses downloader priority, then configured source priority, then the recording's links. Identical candidates are removed.

Lucida options are `executable` (default `lucida`), `country` (`auto`), `metadata` (`true`), `private` (`true`), `cover` (`true`), and `trackWorkers` (`1`). Private mode requests that Lucida hide the track from its recent-download list.

yt-dlp options are `executable` (`yt-dlp`), `ffmpegLocation` (optional), `cookiesFile` (optional), `formatSelector` (optional), `retries` (`2`), `metadata` (`true`), and `thumbnail` (`true`). A custom `formatSelector` takes precedence over `best`/`worst` source selection. yt-dlp's user configuration files are ignored so that Tracksy's configured arguments control the operation. [yt-dlp format selection](https://github.com/yt-dlp/yt-dlp#format-selection).

The local development setup includes a built Lucida executable at `.tools/bin/lucida`. For another machine, install the upstream CLI with `cargo install --git https://github.com/jelni/lucida-downloader --rev 55316c92b6306700ddcfad30d5c0915376c05f90` or configure an existing executable. Install yt-dlp and FFmpeg separately. These executables are external to the Rust library and native addon.

## Download options

| Option | Default | Meaning |
| --- | --- | --- |
| `directory` | `downloads` | Parent directory for completed download jobs |
| `downloader` | All registered instances | Restrict routing to one instance ID |
| `source` | All compatible platforms | Restrict routing to one platform |
| `format` | `mp3` | Output audio format; `original` keeps the source codec |
| `quality` | `best` | `best` or `worst` available input selection |
| `bitrateKbps` | `320` for `mp3`, otherwise source/encoder default | 8–1536, accepted with `mp3`, `m4a`, `opus`, `aac`, or `vorbis` |
| `timeoutMs` | `300000` | Total budget for download attempts, including fallback |
| `fallback` | `true` | Try the next compatible route after a failure |

The download budget is independent of the eight-second metadata search budget. Format and quality compatibility are checked before execution. An unavailable executable or a failed service request becomes an attempt failure. With fallback disabled, the first failure ends the operation. An exhausted time budget ends further attempts.

Unsupported requests, invalid configuration, invalid source URLs, album targets, or an empty compatible route list reject the call. Operational results have `{ download, failures }`. `download` contains the selected downloader, original source, and completed files with absolute paths, extensions, and byte counts. If every attempt fails, `download` is null and `failures` contains the attempted routes and their errors.

## Files and extension points

Each attempt writes into a private staging directory. A successful process must produce exactly one nonempty audio file with the requested extension before publication. A zero exit code alone is insufficient. Failed staging data is removed. Completed jobs are published as separate `directory/tracksy-*` subdirectories, preserving existing downloads. The result lists their actual paths.

Backend commands use argument arrays. Source validation checks HTTPS and the platform's accepted hosts. The requested operation handles one recording. Collection downloads and download progress callbacks require further implementation.

Rust callers can register another implementation through the `DownloadProvider` trait and `Tracksy::register_download_provider`. The trait declares `DownloaderInfo` and writes the recording's completed audio into the staging directory supplied to its async method. Built-in configuration and execution are in separate files under `src/downloaders/`.

## Verification

Offline tests cover routing, format filtering, source restrictions, duplicate IDs, invalid URLs/options, backend arguments, fallback, empty successful output, timeouts, staging cleanup, and native JS calls.

A live SoundCloud test downloaded ászka's szét vagyok through yt-dlp after Lucida returned a Cloudflare challenge. FFprobe identified AAC audio in M4A, approximately 160 kbps, 44.1 kHz, and 109.68 seconds. Lucida's successful media delivery remains unverified from this machine because of that challenge.

The full search → grouped recording → compatible route → MP3 workflow was also exercised through the native addon. It selected yt-dlp for a 320 kbps MP3 request, downloaded the SoundCloud source, and FFprobe confirmed MP3 at 320000 bits/s, 44.1 kHz, and 109.68 seconds. That conversion took 9.29 seconds. The input source was lossy AAC, so the configured MP3 rate describes the new encoding. Current automated checks pass 30 Rust tests, seven Node tests, and Clippy.

A live YouTube Music download of VAULTT also completed through the native addon and yt-dlp in 10.80 seconds. FFprobe identified Opus at 48 kHz and 107.32 seconds. Concurrent download and failed-partial-output cleanup tests also passed.
