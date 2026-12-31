use crate::metadata::json::string;
use crate::{Error, Item, Kind, Provider, Source};
use serde_json::Value;

pub(super) fn renderers<'a>(value: &'a Value, rows: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            if let Some(row) = map.get("musicResponsiveListItemRenderer") {
                rows.push(row);
            } else {
                for child in map.values() {
                    renderers(child, rows);
                }
            }
        }
        Value::Array(values) => {
            for child in values {
                renderers(child, rows);
            }
        }
        _ => {}
    }
}

pub(super) fn parse(row: &Value, kind: Kind) -> Result<Item, Error> {
    let columns = &row["flexColumns"];
    let title_run = &columns[0]["musicResponsiveListItemFlexColumnRenderer"]["text"]["runs"][0];
    let id = match kind {
        Kind::Track => string(title_run, "/navigationEndpoint/watchEndpoint/videoId")
            .or_else(|| string(row, "/playlistItemData/videoId")),
        Kind::Album => string(row, "/navigationEndpoint/browseEndpoint/browseId")
            .or_else(|| string(title_run, "/navigationEndpoint/browseEndpoint/browseId")),
    }
    .ok_or(Error::InvalidResponse)?;
    let runs = columns
        .as_array()
        .into_iter()
        .flatten()
        .skip(1)
        .flat_map(|column| {
            column
                .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .chain(
            row["fixedColumns"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|column| {
                    column
                        .pointer("/musicResponsiveListItemFixedColumnRenderer/text/runs")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                }),
        );
    let mut artists = Vec::new();
    let mut album = None;
    let mut duration_ms = None;
    for run in runs {
        let Some(text) = string(run, "/text") else {
            continue;
        };
        let page = run.pointer("/navigationEndpoint/browseEndpoint/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType")
            .and_then(Value::as_str);
        match page {
            Some("MUSIC_PAGE_TYPE_ARTIST") => artists.push(text),
            Some("MUSIC_PAGE_TYPE_ALBUM") => album = Some(text),
            _ if text.contains(':') => {
                if let Some(ms) = text
                    .split(':')
                    .try_fold(0u64, |total, part| {
                        total
                            .checked_mul(60)?
                            .checked_add(part.parse::<u64>().ok()?)
                    })
                    .and_then(|n| n.checked_mul(1000))
                {
                    duration_ms = Some(ms);
                }
            }
            _ => {}
        }
    }
    let url = if kind == Kind::Track {
        format!("https://music.youtube.com/watch?v={id}")
    } else {
        format!("https://music.youtube.com/browse/{id}")
    };
    let artwork_url = row
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|v| v.last())
        .and_then(|v| string(v, "/url"));
    let mut title = string(title_run, "/text").ok_or(Error::InvalidResponse)?;
    if kind == Kind::Track
        && artists.is_empty()
        && let Some((artist, song)) = split_upload_title(&title)
    {
        artists.push(artist);
        title = song;
    }
    Ok(Item {
        release_date: None,
        kind,
        title,
        artists,
        album,
        duration_ms,
        isrc: None,
        artwork_url,
        sources: vec![Source {
            provider: Provider::YoutubeMusic,
            id,
            url,
        }],
    })
}

pub(crate) fn split_upload_title(raw: &str) -> Option<(String, String)> {
    for sep in [" - ", " – ", " — "] {
        if let Some((left, right)) = raw.split_once(sep) {
            let artist = left.trim();
            let title = right.trim();
            if !artist.is_empty() && !title.is_empty() {
                return Some((artist.to_owned(), title.to_owned()));
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../tests/unit/providers/youtube.rs"]
mod tests;
