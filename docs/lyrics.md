# Lyrics

Tracksy fetches **plain**, **line-synced (LRC)**, and **word-timed (TTML / syllable)** lyrics from 6 fast, free, no-auth backends. No API keys or proxy servers needed.

## Default Provider Order (fastest first)

Benchmarked directly against mainstream and indie/Hungarian tracks:

| Priority | ID | Backend | Typical Latency | Sync Level | Notes |
| --- | --- | --- | --- | --- | --- |
| 1 | `better_lyrics` | `lyrics-api.boidu.dev` | ~160-190 ms | Word-timed TTML | Fastest word-level source |
| 2 | `lrc_red` | `lrc.red` | ~200-290 ms | Word / line JSON | ISRC lookup + strong indie/Hungarian coverage |
| 3 | `lrclib` | `lrclib.net` | ~330-425 ms | Line-synced + plain | Reliable open database |
| 4 | `bini_lyrics` | `lyrics-api.binimum.org` | ~300-525 ms | Word-timed TTML | Wide catalog, duration-matched |
| 5 | `unison` | `unison.boidu.dev` | ~440-820 ms | Word-timed TTML / LRC | Community-curated richsync |
| 6 | `megalobiz` | `api.megalobiz.com/api/public/v1` | ~580-875 ms | Line-synced LRC | Official free public API (30 req/min no key) |

## Spicy Lyrics

Select `spicy_lyrics` in `lyrics.providers` and supply a developer key from the [developer portal](https://developers.spicylyrics.org/docs). Keep it in a trusted process. In PowerShell 7, enter the key privately for the current session.

```powershell
$env:SPICY_LYRICS_SECRET_KEY = Read-Host "Spicy Lyrics secret key" -MaskInput
tracksy config setup --spicy-lyrics
tracksy config check
tracksy "spotify:track:3D8NPb3UjTzQsomY6EuhOU" --lyrics-only --lyrics-providers spicy_lyrics
```

If you already have settings, skip setup and run `tracksy config set lyrics.providers spicy_lyrics,lrclib` to replace the priority list. Selecting only `spicy_lyrics` for a single call makes developer key errors visible even if another provider would succeed.

The provider uses `spotifyId`, `isrc`, or `appleMusicId` in that order. Without a usable ID it searches by title and artist and accepts only an exact match. Static, line and syllable responses map to plain, line and word sync.

Spicy Lyrics is opt-in. The standard [API terms](https://developers.spicylyrics.org/terms) prohibit export. Only select this provider for saving or exporting when your permission covers that use.

Tracksy embeds synced lyrics as LRC and unsynced lyrics as plain text in supported audio formats. Add `--lrc` to also write a matching `.lrc` or `.txt` file. Use `--lyrics-only --lrc` to save just the lyrics. This works for individual tracks and collections. In Node.js and Python, `lyrics.embed` and `lyrics.saveLrc` control the same behavior.

In your application, display the returned `attribution` alongside the lyrics. Show **Apple Music** for `apple_music` or **Spicy Lyrics** for `spicy_lyrics`. Link the uploader and maker usernames to their returned URLs when present. Follow the [attribution guide](https://developers.spicylyrics.org/docs/attribution). See [Node.js](javascript.md#spicy-lyrics), [Python](python.md#spicy-lyrics) and [Rust](rust.md#spicy-lyrics) for configuration.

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
