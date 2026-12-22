use crate::Item;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub(super) fn compact(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

pub(super) fn ranked(query: &str, mut items: Vec<Item>) -> Vec<Item> {
    items.retain(|item| score(query, item) > 0);
    items.sort_by_key(|item| std::cmp::Reverse(score(query, item)));
    items
}

fn score(query: &str, item: &Item) -> usize {
    let query_flat = compact(query);
    let title = compact(&item.title);
    let combined = compact(&format!("{} {}", item.artists.join(" "), item.title));
    let tokens: Vec<_> = query
        .split_whitespace()
        .map(compact)
        .filter(|s| !s.is_empty())
        .collect();
    if tokens.is_empty() || title.is_empty() || !tokens.iter().all(|token| combined.contains(token))
    {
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
