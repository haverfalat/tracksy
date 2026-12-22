use super::{Lyrics, LyricsLine, LyricsProvider, LyricsWord, SyncLevel};

pub fn to_lrc(lines: &[LyricsLine]) -> Option<String> {
    let mut out = Vec::new();
    for line in lines {
        let Some(ms) = line.start_ms else {
            continue;
        };
        out.push(format!("[{}] {}", format_timestamp(ms), line.text.trim()));
    }
    (!out.is_empty()).then(|| out.join("\n"))
}

pub fn to_plain(lines: &[LyricsLine]) -> String {
    lines
        .iter()
        .map(|line| line.text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_timestamp(ms: u64) -> String {
    let mins = ms / 60_000;
    let secs = (ms % 60_000) / 1000;
    let hundredths = (ms % 1000) / 10;
    format!("{mins:02}:{secs:02}.{hundredths:02}")
}

pub fn from_lrc(provider: LyricsProvider, raw: &str) -> Option<Lyrics> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut rest = trimmed;
        let mut stamps = Vec::new();
        while let Some(after) = rest.strip_prefix('[') {
            let Some(end) = after.find(']') else {
                break;
            };
            let tag = &after[..end];
            if let Some(ms) = parse_lrc_timestamp(tag) {
                stamps.push(ms);
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
        let text = rest.trim().to_owned();
        if stamps.is_empty() {
            continue;
        }
        for ms in stamps {
            lines.push(LyricsLine {
                start_ms: Some(ms),
                end_ms: None,
                text: text.clone(),
                words: Vec::new(),
            });
        }
    }
    lines.sort_by_key(|line| line.start_ms.unwrap_or(0));
    if lines.is_empty() {
        return None;
    }
    let plain = to_plain(&lines);
    if plain.is_empty() {
        return None;
    }
    let lrc = to_lrc(&lines);
    Some(Lyrics {
        provider,
        sync: SyncLevel::Line,
        plain,
        lrc,
        lines,
        instrumental: false,
    })
}

pub fn from_plain(provider: LyricsProvider, raw: &str) -> Option<Lyrics> {
    let lines: Vec<_> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|text| LyricsLine {
            start_ms: None,
            end_ms: None,
            text: text.to_owned(),
            words: Vec::new(),
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    let plain = to_plain(&lines);
    Some(Lyrics {
        provider,
        sync: SyncLevel::Plain,
        plain,
        lrc: None,
        lines,
        instrumental: false,
    })
}

pub fn from_ttml(provider: LyricsProvider, xml: &str) -> Option<Lyrics> {
    let mut lines = Vec::new();
    let mut cursor = xml;
    let mut has_words = false;

    while let Some(p_start) = find_tag(cursor, "p") {
        let after_p = &cursor[p_start..];
        let Some(open_end) = after_p.find('>') else {
            break;
        };
        let open_tag = &after_p[..open_end];
        let body_start = &after_p[open_end + 1..];
        let Some(close_idx) = body_start.find("</p>") else {
            break;
        };
        let body = &body_start[..close_idx];
        cursor = &body_start[close_idx + 4..];

        let line_begin = attr(open_tag, "begin").and_then(parse_ttml_time);
        let line_end = attr(open_tag, "end").and_then(parse_ttml_time);
        let words = parse_spans(body);
        if !words.is_empty() {
            has_words = true;
        }
        let text = if !words.is_empty() {
            join_words(&words)
        } else {
            unescape_xml(&strip_tags(body)).trim().to_owned()
        };
        if text.is_empty() {
            continue;
        }
        let start_ms = line_begin.or_else(|| words.first().map(|w| w.start_ms));
        let end_ms = line_end.or_else(|| words.last().map(|w| w.end_ms));
        lines.push(LyricsLine {
            start_ms,
            end_ms,
            text,
            words,
        });
    }

    if lines.is_empty() {
        return None;
    }
    let plain = to_plain(&lines);
    if plain.is_empty() {
        return None;
    }
    let lrc = to_lrc(&lines);
    let sync = if has_words {
        SyncLevel::Word
    } else if lrc.is_some() {
        SyncLevel::Line
    } else {
        SyncLevel::Plain
    };
    Some(Lyrics {
        provider,
        sync,
        plain,
        lrc,
        lines,
        instrumental: false,
    })
}

fn parse_spans(mut body: &str) -> Vec<LyricsWord> {
    let mut words = Vec::new();
    while let Some(span_start) = find_tag(body, "span") {
        let after = &body[span_start..];
        let Some(open_end) = after.find('>') else {
            break;
        };
        let open_tag = &after[..open_end];
        let inner = &after[open_end + 1..];
        let Some(close_idx) = inner.find("</span>") else {
            break;
        };
        let content = &inner[..close_idx];
        body = &inner[close_idx + 7..];

        if open_tag.contains("x-bg") || open_tag.contains("x-roman") || open_tag.contains("x-translation") {
            continue;
        }
        let (Some(start_ms), Some(end_ms)) = (
            attr(open_tag, "begin").and_then(parse_ttml_time),
            attr(open_tag, "end").and_then(parse_ttml_time),
        ) else {
            continue;
        };
        let text = unescape_xml(&strip_tags(content));
        if !text.trim().is_empty() {
            words.push(LyricsWord {
                start_ms,
                end_ms,
                text: text.trim().to_owned(),
            });
        }
    }
    words
}

fn join_words(words: &[LyricsWord]) -> String {
    words
        .iter()
        .map(|w| w.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn find_tag(haystack: &str, name: &str) -> Option<usize> {
    let needle = format!("<{name}");
    let mut offset = 0;
    while let Some(pos) = haystack[offset..].find(&needle) {
        let abs = offset + pos;
        let next = haystack.as_bytes().get(abs + needle.len()).copied();
        if matches!(next, Some(b' ' | b'>' | b'\t' | b'\n' | b'\r')) {
            return Some(abs);
        }
        offset = abs + needle.len();
    }
    None
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')?;
    Some(&tag[start..start + end])
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn unescape_xml(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
}

fn parse_lrc_timestamp(tag: &str) -> Option<u64> {
    let (mins, rest) = tag.split_once(':')?;
    let mins: u64 = mins.trim().parse().ok()?;
    let secs: f64 = rest.trim().parse().ok()?;
    if !secs.is_finite() || secs < 0.0 {
        return None;
    }
    Some(mins * 60_000 + (secs * 1000.0).round() as u64)
}

pub(super) fn parse_ttml_time(raw: &str) -> Option<u64> {
    let raw = raw.trim();
    if let Some(secs) = raw.strip_suffix('s') {
        let val: f64 = secs.parse().ok()?;
        return Some((val * 1000.0).round() as u64);
    }
    let parts: Vec<&str> = raw.split(':').collect();
    match parts.as_slice() {
        [secs] => {
            let val: f64 = secs.parse().ok()?;
            Some((val * 1000.0).round() as u64)
        }
        [mins, secs] => {
            let mins: u64 = mins.parse().ok()?;
            let secs: f64 = secs.parse().ok()?;
            Some(mins * 60_000 + (secs * 1000.0).round() as u64)
        }
        [hours, mins, secs] => {
            let hours: u64 = hours.parse().ok()?;
            let mins: u64 = mins.parse().ok()?;
            let secs: f64 = secs.parse().ok()?;
            Some(hours * 3_600_000 + mins * 60_000 + (secs * 1000.0).round() as u64)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_and_formats_back() {
        let raw = "[00:12.50] First line\n[00:15.00] Second line";
        let lyrics = from_lrc(LyricsProvider::Lrclib, raw).unwrap();
        assert_eq!(lyrics.sync, SyncLevel::Line);
        assert_eq!(lyrics.lines.len(), 2);
        assert_eq!(lyrics.lines[0].start_ms, Some(12_500));
        assert_eq!(lyrics.plain, "First line\nSecond line");
        assert!(lyrics.lrc.unwrap().contains("[00:12.50] First line"));
    }

    #[test]
    fn parses_word_timed_ttml() {
        let xml = r#"<tt><body><div><p begin="00:01.000" end="00:02.500"><span begin="00:01.000" end="00:01.500">Hello</span> <span begin="00:01.500" end="00:02.500">world</span></p></div></body></tt>"#;
        let lyrics = from_ttml(LyricsProvider::BetterLyrics, xml).unwrap();
        assert_eq!(lyrics.sync, SyncLevel::Word);
        assert_eq!(lyrics.lines.len(), 1);
        assert_eq!(lyrics.lines[0].text, "Hello world");
        assert_eq!(lyrics.lines[0].words.len(), 2);
        assert_eq!(lyrics.lines[0].words[0].start_ms, 1000);
    }
}
