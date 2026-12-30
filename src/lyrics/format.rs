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

pub(super) fn from_lines(provider: LyricsProvider, lines: Vec<LyricsLine>) -> Option<Lyrics> {
    if lines.is_empty() {
        return None;
    }
    let plain = to_plain(&lines);
    if plain.is_empty() {
        return None;
    }
    let lrc = to_lrc(&lines);
    let sync = if lines.iter().any(|line| !line.words.is_empty()) {
        SyncLevel::Word
    } else if lrc.is_some() {
        SyncLevel::Line
    } else {
        SyncLevel::Plain
    };
    Some(Lyrics {
        attribution: None,
        provider,
        sync,
        plain,
        lrc,
        lines,
        instrumental: false,
    })
}

pub fn from_lrc(provider: LyricsProvider, raw: &str) -> Option<Lyrics> {
    let parsed = lrc::Lyrics::from_str(raw).ok()?;
    let lines: Vec<_> = parsed
        .get_timed_lines()
        .iter()
        .filter_map(|(tag, text)| {
            let ms = u64::try_from(tag.get_timestamp()).ok()?;
            Some(LyricsLine {
                start_ms: Some(ms),
                end_ms: None,
                text: text.trim().to_owned(),
                words: Vec::new(),
            })
        })
        .collect();
    from_lines(provider, lines)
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
    from_lines(provider, lines)
}

pub fn from_ttml(provider: LyricsProvider, xml: &str) -> Option<Lyrics> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    let mut lines = Vec::new();

    for node in doc.descendants().filter(|n| n.has_tag_name("p")) {
        let line_begin = node.attribute("begin").and_then(parse_ttml_time);
        let line_end = node.attribute("end").and_then(parse_ttml_time);
        let words = parse_spans(node);
        let text = if !words.is_empty() {
            join_words(&words)
        } else {
            node_text(node).trim().to_owned()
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

    from_lines(provider, lines)
}

fn parse_spans(parent: roxmltree::Node<'_, '_>) -> Vec<LyricsWord> {
    let mut words: Vec<LyricsWord> = Vec::new();
    let mut saw_space = true;
    collect_spans(parent, &mut words, &mut saw_space);
    words
}

fn collect_spans(
    node: roxmltree::Node<'_, '_>,
    words: &mut Vec<LyricsWord>,
    saw_space: &mut bool,
) {
    for child in node.children() {
        if child.is_text() {
            if child.text().is_some_and(|t| t.chars().any(char::is_whitespace)) {
                *saw_space = true;
            }
            continue;
        }
        if !child.has_tag_name("span") {
            collect_spans(child, words, saw_space);
            continue;
        }
        let skip = child.attributes().any(|a| {
            matches!(a.value(), "x-bg" | "x-roman" | "x-translation")
                || a.value().contains("x-bg")
                || a.value().contains("x-roman")
                || a.value().contains("x-translation")
        });
        if skip {
            continue;
        }
        let (Some(start_ms), Some(end_ms)) = (
            child.attribute("begin").and_then(parse_ttml_time),
            child.attribute("end").and_then(parse_ttml_time),
        ) else {
            collect_spans(child, words, saw_space);
            continue;
        };
        let raw = node_text(child);
        let leading_space = raw.chars().next().is_some_and(char::is_whitespace);
        let trailing_space = raw.chars().last().is_some_and(char::is_whitespace);
        let text = raw.trim();
        if !text.is_empty() {
            if !*saw_space && !leading_space && let Some(last) = words.last_mut() {
                last.text.push_str(text);
                last.end_ms = end_ms;
            } else {
                words.push(LyricsWord {
                    start_ms,
                    end_ms,
                    text: text.to_owned(),
                });
            }
            *saw_space = trailing_space;
        } else if leading_space || trailing_space {
            *saw_space = true;
        }
    }
}

fn node_text(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}

pub(super) fn join_words(words: &[LyricsWord]) -> String {
    words
        .iter()
        .map(|w| w.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn secs_to_ms(secs: f64) -> Option<u64> {
    (secs.is_finite() && secs >= 0.0).then(|| (secs * 1000.0).round() as u64)
}

fn parse_ttml_time(raw: &str) -> Option<u64> {
    let raw = raw.trim();
    if let Some(secs) = raw.strip_suffix('s') {
        return secs_to_ms(secs.parse().ok()?);
    }
    let parts: Vec<&str> = raw.split(':').collect();
    match parts.as_slice() {
        [secs] => secs_to_ms(secs.parse().ok()?),
        [mins, secs] => {
            let mins: u64 = mins.parse().ok()?;
            Some(mins * 60_000 + secs_to_ms(secs.parse().ok()?)?)
        }
        [hours, mins, secs] => {
            let hours: u64 = hours.parse().ok()?;
            let mins: u64 = mins.parse().ok()?;
            Some(hours * 3_600_000 + mins * 60_000 + secs_to_ms(secs.parse().ok()?)?)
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

    #[test]
    fn merges_adjacent_syllable_spans_without_whitespace() {
        let xml = r#"<tt><body><div><p begin="00:01.000" end="00:02.000"><span begin="00:01.000" end="00:01.200">long</span> <span begin="00:01.200" end="00:01.400">e</span><span begin="00:01.400" end="00:01.900">nough</span></p></div></body></tt>"#;
        let lyrics = from_ttml(LyricsProvider::BetterLyrics, xml).unwrap();
        assert_eq!(lyrics.lines[0].text, "long enough");
        assert_eq!(lyrics.lines[0].words.len(), 2);
        assert_eq!(lyrics.lines[0].words[1].text, "enough");
        assert_eq!(lyrics.lines[0].words[1].start_ms, 1200);
        assert_eq!(lyrics.lines[0].words[1].end_ms, 1900);
    }
}
