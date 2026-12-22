use tracksy::downloaders::{DownloaderConfig, Registry};
use tracksy::{Item, Kind, Source, SourcePlatform};

pub fn source() -> Source {
    Source {
        provider: SourcePlatform::Soundcloud,
        id: "test".into(),
        url: "https://soundcloud.com/artist/test".into(),
    }
}

pub fn track() -> Item {
    Item {
        release_date: None,
        kind: Kind::Track,
        title: "Test".into(),
        artists: vec!["Artist".into()],
        album: None,
        duration_ms: None,
        isrc: None,
        artwork_url: None,
        sources: vec![
            source(),
            Source {
                provider: SourcePlatform::YoutubeMusic,
                id: "test".into(),
                url: "https://music.youtube.com/watch?v=test".into(),
            },
        ],
    }
}

pub fn configure(registry: &Registry, value: serde_json::Value) {
    let config: DownloaderConfig = serde_json::from_value(value).unwrap();
    registry.configure(config).unwrap();
}

#[cfg(unix)]
pub fn executable(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/downloaders")
        .join(name);
    let destination = root.join(name);
    std::fs::copy(source, &destination).unwrap();
    std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o700)).unwrap();
    destination
}
