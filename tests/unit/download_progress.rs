use super::*;

#[test]
fn extracts_real_backend_byte_totals_and_speed() {
    let (sender, mut events) = tokio::sync::mpsc::unbounded_channel();
    let mut details = String::new();
    handle(
        "tracksy-progress:{\"downloaded_bytes\":1024,\"total_bytes\":2048,\"speed\":512.0}",
        Some(&sender),
        &mut details,
    );
    match events.try_recv().unwrap() {
        DownloadProgress::Transfer {
            downloaded,
            total,
            speed,
        } => {
            assert_eq!(downloaded, 1024);
            assert_eq!(total, Some(2048));
            assert_eq!(speed, Some(512.0));
        }
        _ => panic!("expected a transfer event"),
    }
    assert!(details.is_empty());
}
