use serde::Deserialize;

const B62: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

pub(crate) fn id_to_gid(id: &str) -> Option<String> {
    let mut value: u128 = 0;
    for byte in id.bytes() {
        let digit = B62.iter().position(|&b| b == byte)? as u128;
        value = value.checked_mul(62)?.checked_add(digit)?;
    }
    Some(format!("{value:032x}"))
}

pub(crate) fn gid_to_id(gid: &str) -> Option<String> {
    let mut value = u128::from_str_radix(gid, 16).ok()?;
    let mut out = Vec::new();
    while value > 0 {
        out.push(B62[(value % 62) as usize]);
        value /= 62;
    }
    out.reverse();
    String::from_utf8(out).ok()
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct ArtistRef {
    pub gid: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct ExternalId {
    #[serde(default, rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Image {
    #[serde(default)]
    pub file_id: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub width: i32,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct CoverGroup {
    #[serde(default)]
    pub image: Vec<Image>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Date {
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub month: i32,
    #[serde(default)]
    pub day: i32,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct AlbumRef {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub date: Date,
    #[serde(default)]
    pub cover_group: CoverGroup,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Track {
    pub gid: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub artist: Vec<ArtistRef>,
    #[serde(default)]
    pub album: Option<AlbumRef>,
    #[serde(default, rename = "duration")]
    pub duration_ms: u32,
    #[serde(default)]
    pub external_id: Vec<ExternalId>,
}

impl Track {
    pub(crate) fn id(&self) -> Option<String> {
        gid_to_id(&self.gid)
    }

    pub(crate) fn artists(&self) -> Vec<String> {
        self.artist.iter().map(|a| a.name.clone()).collect()
    }

    pub(crate) fn album_name(&self) -> Option<String> {
        self.album.as_ref().map(|a| a.name.clone())
    }

    pub(crate) fn isrc(&self) -> Option<String> {
        self.external_id
            .iter()
            .find(|e| e.kind.eq_ignore_ascii_case("isrc"))
            .map(|e| e.id.clone())
    }

    pub(crate) fn cover_url(&self, size: &str) -> Option<String> {
        let images = &self.album.as_ref()?.cover_group.image;
        images
            .iter()
            .find(|i| i.size.eq_ignore_ascii_case(size))
            .or_else(|| images.iter().max_by_key(|i| i.width))
            .map(|i| format!("https://i.scdn.co/image/{}", i.file_id))
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct GidRef {
    #[serde(default)]
    pub gid: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct AlbumTrack {
    #[serde(default)]
    pub gid: String,
}

impl AlbumTrack {
    pub(crate) fn id(&self) -> Option<String> {
        gid_to_id(&self.gid)
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Disc {
    #[serde(default)]
    pub track: Vec<AlbumTrack>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Album {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub disc: Vec<Disc>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct ArtistGroup {
    #[serde(default)]
    pub album: Vec<GidRef>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct Artist {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub album_group: Vec<ArtistGroup>,
    #[serde(default)]
    pub single_group: Vec<ArtistGroup>,
    #[serde(default)]
    pub compilation_group: Vec<ArtistGroup>,
    #[serde(default)]
    pub appears_on_group: Vec<ArtistGroup>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct TrackHit {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub artists: Vec<String>,
    #[serde(default)]
    pub album: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<u32>,
    #[serde(default)]
    pub cover_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchRoot {
    pub data: Option<SearchData>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchData {
    #[serde(rename = "searchV2")]
    pub search_v2: Option<SearchV2>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchV2 {
    #[serde(rename = "tracksV2")]
    pub tracks_v2: Option<TracksV2>,
}

#[derive(Debug, Deserialize)]
pub(super) struct TracksV2 {
    #[serde(default)]
    pub items: Vec<SearchItem>,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchItem {
    pub item: SearchItemInner,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchItemInner {
    pub data: SearchTrackData,
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchTrackData {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    artists: SearchArtists,
    #[serde(default, rename = "albumOfTrack")]
    album_of_track: Option<SearchAlbum>,
    #[serde(default)]
    duration: Option<SearchDuration>,
}

#[derive(Debug, Deserialize, Default)]
struct SearchArtists {
    #[serde(default)]
    items: Vec<SearchArtist>,
}

#[derive(Debug, Deserialize)]
struct SearchArtist {
    profile: SearchProfile,
}

#[derive(Debug, Deserialize)]
struct SearchProfile {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct SearchAlbum {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "coverArt")]
    cover_art: Option<SearchCoverArt>,
}

#[derive(Debug, Deserialize)]
struct SearchCoverArt {
    #[serde(default)]
    sources: Vec<SearchCoverSource>,
}

#[derive(Debug, Deserialize)]
struct SearchCoverSource {
    #[serde(default)]
    url: String,
    #[serde(default)]
    width: i32,
}

#[derive(Debug, Deserialize)]
struct SearchDuration {
    #[serde(default, rename = "totalMilliseconds")]
    total_milliseconds: u32,
}

impl SearchTrackData {
    pub(super) fn into_hit(self) -> TrackHit {
        let cover_url = self
            .album_of_track
            .as_ref()
            .and_then(|album| album.cover_art.as_ref())
            .and_then(|art| art.sources.iter().max_by_key(|s| s.width))
            .map(|s| s.url.clone());
        TrackHit {
            id: self.id,
            name: self.name,
            artists: self
                .artists
                .items
                .into_iter()
                .map(|a| a.profile.name)
                .collect(),
            album: self.album_of_track.and_then(|a| a.name),
            duration_ms: self.duration.map(|d| d.total_milliseconds),
            cover_url,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_gid_roundtrip() {
        assert_eq!(
            id_to_gid("5ThumMdlPp3BWqSMdLefea").as_deref(),
            Some("c194bb60a279473baa7eaaab041dfe8a")
        );
        assert_eq!(
            gid_to_id("c194bb60a279473baa7eaaab041dfe8a").as_deref(),
            Some("5ThumMdlPp3BWqSMdLefea")
        );
    }
}
