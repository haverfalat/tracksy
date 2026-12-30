# Lyrics Guide

[README](../README.md) | [CLI](cli.md) | [Python](python.md) | [JavaScript](javascript.md) | [Rust](rust.md) | **Lyrics**

Tracksy fetches **word-timed (TTML / syllable)**, **line-synced (LRC)**, and **plain** lyrics from 6 fast, free, no-auth providers concurrently, returning the highest-priority hit as soon as it resolves.

---

## Default Provider Order

| Priority | Provider ID | Backend | Typical Latency | Sync Level | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | `better_lyrics` | `lyrics-api.boidu.dev` | ~160-190 ms | Word-timed TTML | Fastest word-level source |
| 2 | `lrc_red` | `lrc.red` | ~200-290 ms | Word / line JSON | Direct ISRC lookup + strong indie coverage |
| 3 | `lrclib` | `lrclib.net` | ~330-425 ms | Line-synced + plain | Reliable open database + instrumental detection |
| 4 | `bini_lyrics` | `lyrics-api.binimum.org` | ~300-525 ms | Word-timed TTML | Wide catalog, duration-matched |
| 5 | `unison` | `unison.boidu.dev` | ~440-820 ms | Word-timed TTML / LRC | Community-curated richsync |
| 6 | `megalobiz` | `api.megalobiz.com/api/public/v1` | ~580-875 ms | Line-synced LRC | Official public API (30 req/min, no key) |

---

## Embedding and Sidecar Files

- **Automatic embedding (default):** Synced lyrics are embedded as LRC and unsynced lyrics as plain text directly into MP3, FLAC, M4A, Opus, Ogg, WAV, and AAC files via `lofty`.
- **Sidecar `.lrc` / `.txt` files:** Pass `--lrc` in the CLI (or set `lyrics.saveLrc = true` in Python / Node.js / Rust) to write a matching `.lrc` (or `.txt` for plain lyrics) next to each audio file.
- **Lyrics only:** Pass `--lyrics-only` to skip audio downloads completely.

```sh
tracksy "The Weeknd Blinding Lights" --lyrics-only                        # print LRC to stdout
tracksy "The Weeknd Blinding Lights" --lyrics-only --lrc                  # save .lrc file
tracksy "Daft Punk" --type artist --lyrics-only --output ./lrcs           # save all found lyrics
tracksy "The Weeknd Blinding Lights" --lyrics-only --lyrics-providers lrc_red,lrclib --json
```

---

## Programmatic Usage

`client.lyrics(input, options)` accepts either a query object (`{ title, artist, album?, durationMs?, isrc?, spotifyId?, appleMusicId? }`) or any resolved track (`Item`).

```python
# Python
lyrics = client.lyrics(
    {"title": "Blinding Lights", "artist": "The Weeknd", "durationMs": 200000},
    {"providers": ["better_lyrics", "lrc_red", "lrclib"]},
)
```

```js
// Node.js / TypeScript
const lyrics = await client.lyrics(
  { title: "Blinding Lights", artist: "The Weeknd", durationMs: 200000 },
  { providers: ["better_lyrics", "lrc_red", "lrclib"] },
);
```

### Response Schema

```json
{
  "provider": "better_lyrics",
  "sync": "word",
  "plain": "I been tryna call\n...",
  "lrc": "[00:27.39] I been tryna call\n...",
  "lines": [
    {
      "startMs": 27395,
      "endMs": 28960,
      "text": "I been tryna call",
      "words": [{ "startMs": 27395, "endMs": 27549, "text": "I" }]
    }
  ],
  "instrumental": false
}
```

---

## Spicy Lyrics (Opt-In)

`spicy_lyrics` is opt-in and uses a developer key from the [Spicy Lyrics developer portal](https://developers.spicylyrics.org/docs). Keep secret keys in a trusted environment only; Tracksy omits secrets from config snapshots and rejects keys inside CLI config files.

### CLI Setup (PowerShell)

```powershell
$env:SPICY_LYRICS_SECRET_KEY = Read-Host "Spicy Lyrics secret key" -MaskInput
tracksy config setup --spicy-lyrics
tracksy config check
tracksy "spotify:track:3D8NPb3UjTzQsomY6EuhOU" --lyrics-only --lyrics-providers spicy_lyrics
```

- Looks up tracks by `spotifyId`, `isrc`, or `appleMusicId` in that order, falling back to an exact title/artist search.
- Maps `Static`, `Line`, and `Syllable` responses to `plain`, `line`, and `word` sync levels.
- See [Python](python.md#spicy-lyrics), [JavaScript](javascript.md#spicy-lyrics), and [Rust](rust.md#spicy-lyrics) for code configuration.

> [!NOTE]
> The standard [Spicy Lyrics API terms](https://developers.spicylyrics.org/terms) prohibit exporting lyrics without explicit permission. Display the returned `attribution` (**Apple Music** for `apple_music`, **Spicy Lyrics** for `spicy_lyrics`, linking `uploader` and `maker` usernames to their URLs when present) per their [attribution guide](https://developers.spicylyrics.org/docs/attribution).
