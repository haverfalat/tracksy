use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_SINGLE: &str = "{artist} - {title}";
pub const DEFAULT_COLLECTION: &str = "{collection}/{track:02} {artist} - {title}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Naming {
    pub single: String,
    pub collection: String,
}

impl Default for Naming {
    fn default() -> Self {
        Self {
            single: DEFAULT_SINGLE.into(),
            collection: DEFAULT_COLLECTION.into(),
        }
    }
}

pub struct Fields<'a> {
    pub collection: &'a str,
    pub artist: &'a str,
    pub album_artist: &'a str,
    pub album: Option<&'a str>,
    pub title: &'a str,
    pub track: Option<usize>,
    pub year: Option<&'a str>,
    pub ext: &'a str,
}

fn invalid(character: char) -> bool {
    if cfg!(windows) {
        character.is_control() || "/\\:*?\"<>|".contains(character)
    } else {
        character.is_control() || character == '/' || character == '\0'
    }
}

pub(super) fn safe(value: &str) -> String {
    value
        .chars()
        .map(|c| if invalid(c) { '_' } else { c })
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .to_owned()
}

fn expand(token: &str, fields: &Fields) -> Result<String, String> {
    let (name, spec) = token
        .split_once(':')
        .map_or((token, None), |(name, spec)| (name, Some(spec)));
    Ok(match name {
        "collection" => fields.collection.to_owned(),
        "artist" => safe(fields.artist),
        "album_artist" => safe(fields.album_artist),
        "album" => fields.album.map(safe).unwrap_or_default(),
        "title" => safe(fields.title),
        "year" => fields.year.map(safe).unwrap_or_default(),
        "ext" => safe(fields.ext),
        "track" => match (fields.track, spec) {
            (Some(number), Some(spec)) => {
                let width = spec
                    .trim_start_matches('0')
                    .parse::<usize>()
                    .map_err(|_| format!("invalid track width {spec:?} in template"))?;
                if !(1..=12).contains(&width) {
                    return Err("track width must be between 1 and 12".into());
                }
                format!("{number:0>width$}")
            }
            (Some(number), None) => number.to_string(),
            (None, _) => String::new(),
        },
        other => return Err(format!("unknown template placeholder {{{other}}}")),
    })
}

pub fn render(template: &str, fields: &Fields) -> Result<PathBuf, String> {
    if template.contains('\\') {
        return Err("use relative paths with '/' separators in templates".into());
    }
    if template.trim().is_empty() {
        return Err("template must not be empty".into());
    }
    let mut expanded = String::with_capacity(template.len() + 32);
    let mut chars = template.chars();
    while let Some(character) = chars.next() {
        if character != '{' {
            expanded.push(character);
            continue;
        }
        let mut token = String::new();
        let mut closed = false;
        for character in chars.by_ref() {
            if character == '}' {
                closed = true;
                break;
            }
            token.push(character);
        }
        if !closed {
            return Err(format!("unclosed placeholder in template {template:?}"));
        }
        expanded.push_str(&expand(&token, fields)?);
    }
    let mut segments = Vec::new();
    for segment in expanded.split('/') {
        let segment = segment.trim().trim_matches(|c: char| c == ' ' || c == '-');
        if segment.is_empty() {
            continue;
        }
        if segment == "." || segment == ".." {
            return Err("template may not contain '.' or '..' path segments".into());
        }
        segments.push(segment.to_owned());
    }
    if segments.iter().any(|segment| {
        std::path::Path::new(segment)
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    }) {
        return Err("template must produce a relative path".into());
    }
    let Some(mut name) = segments.pop() else {
        return Err("template produced an empty path".into());
    };
    let mut path = PathBuf::new();
    for directory in segments {
        path.push(directory);
    }
    if !fields.ext.is_empty() {
        let suffix = format!(".{}", safe(fields.ext));
        let has_suffix = name.len() >= suffix.len()
            && name.is_char_boundary(name.len() - suffix.len())
            && name[name.len() - suffix.len()..].eq_ignore_ascii_case(&suffix);
        if !has_suffix {
            name.push_str(&suffix);
        }
    }
    path.push(name);
    Ok(path)
}

pub fn validate(template: &str) -> Result<(), String> {
    render(
        template,
        &Fields {
            collection: "Collection",
            artist: "Artist",
            album_artist: "Artist",
            album: Some("Album"),
            title: "Title",
            track: Some(1),
            year: Some("2000"),
            ext: "m4a",
        },
    )
    .map(|_| ())
}

#[cfg(test)]
#[path = "../../tests/unit/pipeline/naming.rs"]
mod tests;
