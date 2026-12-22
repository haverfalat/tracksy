use super::*;

#[test]
fn rejects_provider_errors() {
    assert!(parse(&serde_json::json!({"error":{"code":4}}), Kind::Track).is_err());
}

#[test]
fn matches_artist_names_ignoring_case_and_whitespace() {
    assert_eq!(
        crate::metadata::normalize_name("  Ászka "),
        crate::metadata::normalize_name("ászka")
    );
    assert_ne!(
        crate::metadata::normalize_name("aszka"),
        crate::metadata::normalize_name("aszkak")
    );
}
