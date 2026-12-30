use unicode_normalization::UnicodeNormalization;

pub(crate) mod deezer;
pub(crate) mod itunes;
pub(crate) mod json;
pub(crate) mod musicbrainz;
pub(crate) mod soundcloud;
pub(crate) mod spotify;
pub(crate) mod youtube;

pub const SUPPORTED: &[crate::SourcePlatform] = &[
    crate::SourcePlatform::Deezer,
    crate::SourcePlatform::Itunes,
    crate::SourcePlatform::Soundcloud,
    crate::SourcePlatform::YoutubeMusic,
    crate::SourcePlatform::Spotify,
    crate::SourcePlatform::Musicbrainz,
];

/// Case-, whitespace-, and diacritic-insensitive key used to match artist names across
/// providers, so a query like `aszka` matches `ászka`.
pub(crate) fn normalize_name(value: &str) -> String {
    let folded: String = value
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();
    crate::dedup::normalize::text(&folded)
}
