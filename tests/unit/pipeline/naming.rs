use super::*;

fn fields<'a>(artist: &'a str, album: Option<&'a str>, title: &'a str) -> Fields<'a> {
    Fields {
        collection: "Collection",
        artist,
        album_artist: artist,
        album,
        title,
        track: Some(1),
        year: Some("2026"),
        ext: "m4a",
    }
}

#[test]
fn renders_single_and_collection_templates() {
    let single = render(DEFAULT_SINGLE, &fields("PTSD KFT", None, "I <3 HATERS")).unwrap();
    let expected = if cfg!(windows) {
        "PTSD KFT - I _3 HATERS.m4a"
    } else {
        "PTSD KFT - I <3 HATERS.m4a"
    };
    assert_eq!(single, PathBuf::from(expected));
    let collection = render(DEFAULT_COLLECTION, &fields("Artist", Some("Album"), "Song")).unwrap();
    assert_eq!(collection, PathBuf::from("Collection/01 Artist - Song.m4a"));
}

#[test]
fn renders_custom_templates_and_drops_empty_segments() {
    let fields = Fields {
        collection: "Collection",
        artist: "ászka, spnlmnk",
        album_artist: "ászka",
        album: Some("Panaxia"),
        title: "epe",
        track: Some(6),
        year: Some("2026"),
        ext: "opus",
    };
    assert_eq!(
        render(
            "{album_artist}/{album}/{track:02} {artist} - {title}",
            &fields
        )
        .unwrap(),
        PathBuf::from("ászka/Panaxia/06 ászka, spnlmnk - epe.opus")
    );
    assert_eq!(
        render(
            "{album_artist}/{album}/{title}",
            &Fields {
                album: None,
                ..fields
            }
        )
        .unwrap(),
        PathBuf::from("ászka/epe.opus")
    );
}

#[test]
fn appends_extension_even_when_the_title_contains_a_dot() {
    for title in ["város (ayo.desire)", "destiny 2.0", "www.aludjvelem.hu"] {
        let rendered = render(DEFAULT_SINGLE, &fields("ászka", None, title)).unwrap();
        assert_eq!(
            rendered
                .extension()
                .and_then(|extension| extension.to_str()),
            Some("m4a"),
            "{rendered:?} must end with the file extension"
        );
    }
}

#[test]
fn rejects_unknown_placeholders_and_traversal() {
    let fields = fields("Artist", Some("Album"), "Title");
    assert!(render("{unknown}", &fields).is_err());
    assert!(render("{title}/../escape", &fields).is_err());
}

#[test]
fn rejects_oversized_padding_and_backslash_paths() {
    let fields = fields("Artist", Some("Album"), "Title");
    assert!(render("{track:999999999} {title}", &fields).is_err());
    assert!(render("..\\escape/{title}", &fields).is_err());
}
