# Lyrics

Tracksy fetches **plain**, **line-synced (LRC)**, and **word-timed (TTML / syllable)** lyrics from **6 fast, free, no-auth backends** — no API keys, no AI transcription, no proxy servers.

## Default Provider Order (fastest first)

Benchmarked directly against mainstream and indie/Hungarian tracks:

| Priority | ID | Backend | Typical Latency | Sync Level | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | `better_lyrics` | `lyrics-api.boidu.dev` | ~160–190 ms | Word-timed TTML | Fastest word-level source |
| 2 | `lrc_red` | `lrc.red` | ~200–290 ms | Word / line JSON | ISRC lookup + strong indie/Hungarian coverage |
| 3 | `lrclib` | `lrclib.net` | ~330–425 ms | Line-synced + plain | Reliable open database |
| 4 | `bini_lyrics` | `lyrics-api.binimum.org` | ~300–525 ms | Word-timed TTML | Wide catalog, duration-matched |
| 5 | `unison` | `unison.boidu.dev` | ~440–820 ms | Word-timed TTML / LRC | Community-curated richsync |
| 6 | `megalobiz` | `api.megalobiz.com/api/public/v1` | ~580–875 ms | Line-synced LRC | Official free public API (30 req/min no key) |

> **Authenticated providers (noted, not enabled by default):** Apple Music AMP API, Spotify Color Lyrics, Deezer Pipe GraphQL, Musixmatch API, Genius official API, and SpicyLyrics (`developers.spicylyrics.org`) all require API keys or user tokens.

## CLI Usage

```sh
# Download audio and automatically embed synced lyrics (default)
tracksy "The Weeknd Blinding Lights"

# Also write a sidecar .lrc (or .txt) file next to each audio file
tracksy "ászka" --type artist --lrc

# Disable lyrics fetching/embedding entirely
tracksy "ászka" --type artist --no-lyrics

# Fetch lyrics ONLY (no audio download)
tracksy "The Weeknd Blinding Lights" --lyrics-only          # prints LRC to stdout
tracksy "ászka BANKÁR" --lyrics-only --lrc                  # saves .lrc file
tracksy "ászka" --type artist --lyrics-only --output ./lrcs # saves all found lyrics

# Choose provider order and get structured JSON (including word timestamps)
tracksy "The Weeknd Blinding Lights" --lyrics-only --lyrics-providers lrc_red,lrclib --json
```

## JavaScript / Python / Rust

Both `client.lyrics(input, options)` accept **either** a query object (`{ title, artist, album?, durationMs?, isrc? }`) **or** any resolved track returned by `search`, `resolve`, `resolveArtist`, or `resolveLink`.

```js
// JavaScript
const lyrics = await client.lyrics(
  { title: "Blinding Lights", artist: "The Weeknd", durationMs: 200000 },
  { providers: ["better_lyrics", "lrc_red", "lrclib"] },
);
```

```python
# Python
lyrics = client.lyrics(
    {"title": "Blinding Lights", "artist": "The Weeknd", "durationMs": 200000},
    {"providers": ["better_lyrics", "lrc_red", "lrclib"]},
)
```

Response schema:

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
