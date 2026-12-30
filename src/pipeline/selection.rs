use crate::Item;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub(super) fn compact(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

pub(super) fn ranked(query: &str, items: Vec<Item>) -> Vec<Item> {
    let query_flat = compact(query);
    let tokens: Vec<_> = query
        .split_whitespace()
        .map(compact)
        .filter(|s| !s.is_empty())
        .collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<_> = items
        .into_iter()
        .filter_map(|item| {
            let s = score(&query_flat, &tokens, &item);
            (s > 0).then_some((s, item))
        })
        .collect();
    scored.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    scored.into_iter().map(|(_, item)| item).collect()
}

fn score(query_flat: &str, tokens: &[String], item: &Item) -> usize {
    let title = compact(&item.title);
    let combined = compact(&format!("{} {}", item.artists.join(" "), item.title));
    if title.is_empty() || !tokens.iter().all(|token| combined.contains(token)) {
        return 0;
    }
    let exact_title = query_flat.contains(&title);
    let exact_artist = item.artists.iter().any(|artist| {
        let artist = compact(artist);
        !artist.is_empty() && query_flat.contains(&artist)
    });
    1 + usize::from(exact_title) * 1000
        + usize::from(exact_artist) * 100
        + item.sources.len().min(20)
}

#[cfg(test)]
#[path = "../../tests/cli/selection.rs"]
mod tests;
