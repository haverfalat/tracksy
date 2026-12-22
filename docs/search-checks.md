# Live search checks

Checked 2026-12-12 through the native addon in Bun. The batch covered ten track searches and two album searches. Five track searches were also inspected through individual provider calls. No provider failures occurred in these runs. Catalog results can change between calls.

| Query | Inspected result |
| --- | --- |
| ászka MEG | The requested recording merged across SoundCloud, YouTube Music, and Spotify. Deezer returned other matches. |
| ászka mérték | Deezer, YouTube Music, and Spotify merged after normalizing multiple featured artists. A SoundCloud entry credits BIKI instead of BIKI! and remains separate. |
| ászka az igazi arcom | The latest check merged Deezer, SoundCloud, YouTube Music, and Spotify into one recording. The SoundCloud credit list shares ászka and glxy and is a subset of the three-artist list. The result has the title az igazi arcom and artists ászka, glxy, and JUGGHÁLÓZAT. A longer remix stays separate. |
| ászka lúdtalp | One requested recording with Deezer, SoundCloud, YouTube Music, and Spotify sources. |
| ászka szúnyog | One requested recording with Deezer, SoundCloud, YouTube Music, and Spotify sources. Songs named Szúnyog by other artists stay separate. |
| ászka KET BINGE | One requested recording with Deezer, SoundCloud, YouTube Music, and Spotify sources. |
| Azahriah introvertált dal | Studio release groups stay separate when album labels differ. Live labels `(Live)` and `- Live` now compare equally. A substantially longer SoundCloud upload stays separate. |
| DESH STRAWBERRY | The standard recording merged across Deezer, YouTube Music, and Spotify. A much shorter SoundCloud Superfast version stays separate. |
| Daft Punk Get Lucky | Several groups remain. See the metadata differences below. |
| The Weeknd Starboy | Several groups remain. Conflicting ISRCs, guest credits, release editions, and remix labels prevent some merges. |
| ászka panaxia, album | Deezer returned the requested album. Other searched providers returned no albums in this run. |
| Daft Punk Discovery, album | Discovery appeared separately on Deezer, iTunes, SoundCloud, and YouTube Music. Cross-provider album deduplication is still pending. |

## Changes from these checks

Comparison now understands multiple featured names separated by commas, `&`, or `and` inside supported terminal feature credits. It also compares album names with terminal feature credits removed and normalizes terminal `- Live` to `(Live)`. Returned track titles and album labels have recognized feature clauses removed, and the featured names appear in the structured artist list. Source IDs and links are retained.

Real response fixtures were added for mérték, az igazi arcom, and introvertált dal. Tests cover the successful merges, conflicting or missing guest names, and live/studio/longer-upload separation. The latest verification passed twenty Rust tests, four Node tests, and Clippy. The native addon was rebuilt.

## Remaining gaps

- Get Lucky had a 367-second Deezer result and approximately 370-second YouTube/Spotify results. The difference exceeds the two-second metadata tolerance. Its iTunes artist field combines several names in one string. Radio-edit credit placement and remix label formatting also vary. These groups remain separate.
- Starboy exposes two different ISRCs with otherwise similar metadata on Deezer. Other providers include a Daft Punk credit that Deezer's search artist field omits. Tracksy preserves the conflicting identities and cannot establish every cross-provider match from these search fields.
- A single recording can appear on a single, album, deluxe release, and compilation. Different album names block fallback matching unless a shared ISRC is available.
- Artist aliases and conflicting spellings such as BIKI versus BIKI! remain unresolved. Partial guest credits can match when the lead and at least one guest are shared and the known artist sets agree by inclusion. Primary-only matches with additional guest credits remain separate.
- Album comparison currently combines identical provider records only. Search responses lack sufficient shared release identifiers for reliable edition matching.
- Providers return related tracks and loose keyword matches. The aggregator currently retains their results in provider order, so unrelated suggestions can still appear.

These checks inspect metadata and source identities. They do not compare audio. Heuristic matching can leave duplicates and can merge indistinguishable editions.

## Timing observations

The initial batch's first track query took 3.71 seconds. Subsequent track queries on that client took 0.45–0.98 seconds. Album queries took approximately 0.46 seconds. The five follow-up track searches on a reused client took 0.48–0.76 seconds. Each client used the default eight-second provider budget. These measurements describe this machine and these runs.

The captured responses now live under `tests/fixtures/dedup/`, deduplication integration tests under `tests/dedup/`, and private unit tests under `tests/unit/`. Production source files use generic parsing and matching rules. A fresh live az igazi arcom search returned one clean recording with four platform links in 3.46 seconds, without provider failures. Follow-up szét vagyok, szopdki, and 2cBunny searches also returned clean grouped metadata.
