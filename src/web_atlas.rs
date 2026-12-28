//! AFOR's build host and browser read the same versioned asset metadata.
//! The large slice atlas follows separately so the browser can fill its
//! final allocation a chunk at a time. The small sprite atlas stays inline.
use std::path::Path;
use susuki::assets::{Assets, ATLAS_W, MAX_BLINKS};

const VERSION: &[u8] = b"AFORatlas\x01";

#[cfg(not(target_arch = "wasm32"))]
pub fn encode(mut assets: Assets) -> Result<(Vec<u8>, Vec<u8>), String> {
    let pixels = std::mem::take(&mut assets.atlas);
    let mut index = VERSION.to_vec();
    index.extend(postcard::to_allocvec(&assets).map_err(|e| e.to_string())?);
    Ok((index, pixels))
}

pub fn decode(bytes: &[u8], dirs: &[&str]) -> Result<(Assets, usize), String> {
    let data = bytes
        .strip_prefix(VERSION)
        .ok_or("Unsupported AFOR atlas version")?;
    let (a, rest) = postcard::take_from_bytes::<Assets>(data)
        .map_err(|e| format!("Unreadable AFOR atlas index: {e}"))?;
    let sprites = &a.sprites;
    let sprite_bytes = u64::from(sprites.atlas_w) * u64::from(sprites.atlas_h);
    if !rest.is_empty()
        || !a.atlas.is_empty()
        // Susuki pads 16,384 addressable rows to three equal layers.
        || !(1..=16_386).contains(&a.atlas_h)
        || a.atlas_h % a.atlas_layers() != 0
        || a.blinks.len() > MAX_BLINKS
        || sprite_bytes == 0
        || sprite_bytes.checked_mul(4) != Some(sprites.atlas.len() as u64)
        || a.dirs
            .iter()
            .map(|d| d.as_path())
            .ne(dirs.iter().map(Path::new))
        || a.defs.iter().any(|d| d.pack >= dirs.len())
    {
        return Err("Invalid AFOR atlas metadata".into());
    }
    let size = (ATLAS_W * a.atlas_h * 4) as usize;
    Ok((a, size))
}
