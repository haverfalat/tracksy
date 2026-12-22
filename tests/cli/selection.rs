use super::*;

#[test]
fn handles_accents_missing_spaces_and_avoids_unrelated_results() {
    let items: Vec<Item> =
        serde_json::from_str(include_str!("../fixtures/dedup/aszka.json")).unwrap();
    assert_eq!(compact("ászka szét vagyok"), compact("aszka szetvagyok"));
    let result = ranked("aszka szetvagyok", items.clone());
    assert_eq!(result.len(), 2);
    assert!(ranked("completely unrelated", items).is_empty());
}
