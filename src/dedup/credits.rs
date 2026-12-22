pub(super) fn split(title: &str) -> (String, Vec<String>) {
    let lower = title.to_ascii_lowercase();
    for (marker, closing) in [
        (" (feat. ", Some(')')),
        (" (feat ", Some(')')),
        (" [feat. ", Some(']')),
        (" [feat ", Some(']')),
        (" (ft. ", Some(')')),
        (" (ft ", Some(')')),
        (" [ft. ", Some(']')),
        (" [ft ", Some(']')),
        (" feat. ", None),
        (" feat ", None),
        (" ft. ", None),
        (" ft ", None),
        (" featuring ", None),
    ] {
        let Some(start) = lower.rfind(marker) else {
            continue;
        };
        let credit_start = start + marker.len();
        let (end, suffix_start) = match closing {
            Some(closing) => {
                let Some(length) = title[credit_start..].find(closing) else {
                    continue;
                };
                let end = credit_start + length;
                (end, end + closing.len_utf8())
            }
            None => {
                let suffix = [" (", " ["]
                    .iter()
                    .filter_map(|marker| title[credit_start..].find(marker))
                    .min()
                    .map(|offset| credit_start + offset)
                    .unwrap_or(title.len());
                (suffix, suffix)
            }
        };
        let base = format!("{}{}", &title[..start], &title[suffix_start..]);
        let artists = names(&title[credit_start..end]);
        if !base.trim().is_empty() && !artists.is_empty() {
            return (base.trim().to_owned(), artists);
        }
    }
    (title.to_owned(), Vec::new())
}

fn names(credit: &str) -> Vec<String> {
    let lower = credit.to_ascii_lowercase();
    let mut start = 0;
    let mut artists = Vec::new();
    while let Some((offset, length)) = [" & ", " and ", ", "]
        .iter()
        .filter_map(|separator| {
            lower[start..]
                .find(separator)
                .map(|offset| (offset, separator.len()))
        })
        .min_by_key(|(offset, _)| *offset)
    {
        artists.push(credit[start..start + offset].trim().to_owned());
        start += offset + length;
    }
    artists.push(credit[start..].trim().to_owned());
    artists.retain(|artist| !artist.is_empty());
    artists
}

pub(super) fn version(title: &str) -> String {
    match title.strip_suffix(" - live") {
        Some(base) => format!("{base} (live)"),
        None => title.to_owned(),
    }
}
