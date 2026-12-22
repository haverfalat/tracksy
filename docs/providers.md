# Provider research

Checked 2026-12-12 from this development machine. A successful public request establishes current technical access. Distribution rights and long-term availability require reviewing each provider's terms. Unofficial endpoints can change or impose IP-based restrictions.

| Service | Official route | Credential-free route and evidence | Tracksy status |
| --- | --- | --- | --- |
| Deezer | REST `/search/track`, `/search/album` | Public JSON requests succeeded with no token. New authenticated app registration is restricted according to Deezer's community manager. | Implemented, live tracks and albums verified |
| Apple / iTunes | iTunes Search API | `itunes.apple.com/search`, `entity=song` or `album`, country storefront. Requests succeeded without a key. This searches the iTunes catalog, which has different coverage from the Apple Music subscription catalog. | Implemented, live tracks and albums verified |
| SoundCloud | Official API uses OAuth | Public web bundles expose a client ID for `api-v2.soundcloud.com/search/tracks` and `/search/albums`. Track and set permalinks resolve through `/resolve`; set responses may return shallow entries after the first few tracks, so the remaining IDs are fetched from `/tracks?ids=`. Tracksy discovers the client ID automatically and caches it per client. Users supply no credentials. Requests succeeded. | Implemented, live tracks, sets, and album search verified |
| YouTube Music | YouTube Data API provides video search using an API key | Music's internal `youtubei/v1/search` accepts a WEB_REMIX client context without a key or login. Songs and albums use separate filters. Requests succeeded. `ytmusicapi` documents the broader protocol. | Implemented, live tracks and albums verified |
| Spotify | Web API `/v1/search` uses OAuth | `spotify-anon` is an existing Rust implementation of anonymous web sessions, including rotating TOTP secrets and client tokens. `noauth` documents an older anonymous approach. A live anonymous search returned three tracks, including Daft Punk’s One More Time. The async adapter was then integrated into Tracksy. No developer credentials, cookies, or user login were supplied. | Implemented for tracks, live search verified. Upstream has album lookup but no album search. |
| TIDAL | Official v2 JSON:API searchResults, OAuth | Direct anonymous request to `openapi.tidal.com/v2/searchResults/...` returned UNAUTHORIZED. Public third-party proxy instances are another operator dependency and require their own availability checks. | No verified credential-free route |
| Qobuz | Partner API with app ID | Direct `/api.json/0.2/catalog/search` request returned Invalid or missing app_id. Community clients use app IDs, sometimes extracted from web assets. Automatic extraction and anonymous search have **not** been verified here. | No verified credential-free route |
| Amazon Music | Official Web API catalog search with OAuth and program access | No working anonymous route established in this investigation. | Research only |
| Bandcamp | Public search and community clients | Community clients describe an undocumented autocomplete JSON endpoint. No live endpoint probe performed. | Additional candidate |

## Sources

- [Deezer API access statement](https://en.deezercommunity.com/features-feedback-44/api-auth-impossible-80857)
- [iTunes Search API documentation](https://performance-partners.apple.com/search-api)
- [iTunes response fields](https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/UnderstandingSearchResults.html)
- [Apple Music catalog search](https://developer.apple.com/documentation/applemusicapi/search-for-catalog-resources)
- [SoundCloud official API guide](https://developers.soundcloud.com/docs/api/guide)
- [SoundCloud extraction implementation in youtube-dl](https://github.com/ytdl-org/youtube-dl/blob/master/youtube_dl/extractor/soundcloud.py)
- [ytmusicapi search documentation](https://ytmusicapi.readthedocs.io/en/stable/reference/search.html)
- [YouTube official search documentation and quota](https://developers.google.com/youtube/data/reference/rest/v3/search/list)
- [Spotify official search](https://developer.spotify.com/business/documentation/web-api/reference/search)
- [spotify-anon Rust client](https://github.com/rohambob212/spotify-anon)
- [noauth anonymous Spotify client](https://github.com/kaangiray26/noauth)
- [TIDAL API reference](https://tidal-music.github.io/tidal-api-reference/)
- [Qobuz API terms and application IDs](https://static.qobuz.com/apps/api/QobuzAPI-TermsofUse.pdf)
- [Qobuz app integration guidelines](https://static.qobuz.com/apps/api/Qobuz-AppsGuidelines-V1.0.pdf)
- [Community Qobuz search implementation](https://github.com/CharlesPikachu/musicdl/blob/master/musicdl/modules/sources/qobuz.py)
- [Amazon Music API overview](https://developer.amazon.com/docs/music/API_web_overview_v2.html)
- [Amazon Music authentication](https://developer.amazon.com/docs/music/API_web_LWA.html)

## Release implications

Users can use the five implemented providers for tracks and four for albums without registering developer apps, supplying tokens, or signing in. SoundCloud internally uses an automatically discovered public client ID. YouTube Music uses an undocumented browser protocol with a client version that will eventually require maintenance.

Live results depend on storefront, location, throttling, and provider changes. The SDK reports failures beside successful results. No retry loop or third-party search proxy is configured. Keep a Tracksy instance alive to reuse connections and the SoundCloud discovery cache.

Spotify album search, TIDAL, Qobuz, Amazon Music, and Bandcamp require more work before they can be advertised as supported. Availability from this machine does not establish permission to redistribute data or operate a commercial integration.

Spotify integration pins upstream revision `c3772b566964d747f2d8ebca8f241d314adba321`. Fresh builds require its Git repository. The upstream client refreshes rotating anonymous session secrets from `code.thetadev.de/ThetaDev/spotify-secrets` and stores query hashes under the user cache directory. It uses one worker thread per Tracksy instance after Spotify is first selected. Per-request timeouts are eight seconds, while anonymous bootstrap can require multiple requests.

During the post-refactor album probe, SoundCloud returned one response that failed JSON decoding. A manual repeat succeeded with eight albums. Other providers continued returning results during that failure. Tracksy does not automatically retry this response.

Search performance uses gzip/Brotli responses and a default eight-second response budget per provider, including bootstrap. Results from slower providers are omitted and explicitly reported as timeout failures. Set `new Tracksy({ timeoutMs: 2700 })` for a shorter wait. Reuse the client for warm connections and anonymous sessions. The following measurements used a 2.7-second budget. A cold Bun probe for `Ászka szét vagyok` took 3.9 seconds before these changes. The first post-change example run took 2.51 seconds, returned all five providers successfully, and exited in 2.59 seconds. These are local observations rather than service latency guarantees.

A second post-change cold probe returned in 2.71 seconds with a SoundCloud timeout. The next search on the same client took 1.21 seconds and had no provider failures. iTunes returned zero matches for this query. The deadline bounds the wait by allowing partial results.
