use base64::{Engine, engine::general_purpose::STANDARD};

// FLAC picture blocks are also the cover-art representation used by Ogg/Opus.
pub fn encode(image: &[u8]) -> String {
    let mime: &[u8] = if image.starts_with(b"\x89PNG") {
        b"image/png"
    } else {
        b"image/jpeg"
    };
    let mut block = Vec::new();
    block.extend(3u32.to_be_bytes());
    block.extend((mime.len() as u32).to_be_bytes());
    block.extend(mime);
    for value in [0u32, 0, 0, 24, 0] {
        block.extend(value.to_be_bytes());
    }
    block.extend((image.len() as u32).to_be_bytes());
    block.extend(image);
    STANDARD.encode(block)
}
