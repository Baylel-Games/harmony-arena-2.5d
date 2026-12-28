//! Offline browser asset compiler. Always use Susuki's own loader so the
//! animation, collision and palette data agree with the standalone game.
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env, fs,
    path::{Path, PathBuf},
};
#[cfg(not(target_arch = "wasm32"))]
use susuki::{assets, files};

#[cfg(not(target_arch = "wasm32"))]
include!("../../src/field_dirs.rs");
#[cfg(not(target_arch = "wasm32"))]
#[path = "../../src/web_atlas.rs"]
mod web_atlas;

// Allow workspace-wide wasm checks without trying to bake on the client.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), String> {
    let out = PathBuf::from(env::args_os().nth(1).ok_or("Pass an output folder")?);
    let pack = fs::read(concat!(env!("OUT_DIR"), "/field.pack")).map_err(|e| e.to_string())?;
    files::mount_static(pack.leak())?;
    let dirs = DIRS.iter().map(Path::new).collect::<Vec<_>>();
    let a = assets::load_packs(&dirs, None)?;
    println!(
        "Baking {} objects, {} slices, {} sprite sheets, {} atlas layers",
        a.defs.len(),
        a.slice_count,
        a.sprites.sheets.len(),
        a.atlas_layers()
    );
    let (index, pixels) = web_atlas::encode(a)?;
    // Reject a broken bake before the bundler replaces a working preview.
    let (decoded, size) = web_atlas::decode(&index, DIRS)?;
    if size != pixels.len() || web_atlas::encode(decoded)?.0 != index {
        return Err("AFOR atlas did not round-trip".into());
    }
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    fs::write(out.join("index.bin"), index).map_err(|e| e.to_string())?;
    fs::write(out.join("pixels.bin"), pixels).map_err(|e| e.to_string())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use susuki::assets::{Assets, ATLAS_W};
    use susuki::sprites::SpriteSet;

    fn sample() -> Assets {
        Assets {
            defs: vec![],
            refs: vec![],
            background: [3, 5, 7],
            atlas: vec![42; (ATLAS_W * 4) as usize],
            atlas_h: 1,
            blinks: vec![],
            slice_count: 0,
            sprites: SpriteSet::empty(),
            dirs: DIRS.iter().map(PathBuf::from).collect(),
        }
    }

    #[test]
    fn only_slice_pixels_are_streamed_separately() {
        let (index, pixels) = web_atlas::encode(sample()).unwrap();
        let (a, expected) = web_atlas::decode(&index, DIRS).unwrap();
        assert!(a.atlas.is_empty());
        assert_eq!(a.background, [3, 5, 7]);
        assert_eq!(a.sprites.atlas, [0; 4]);
        assert_eq!(expected, pixels.len());
        assert_eq!(pixels, sample().atlas);
    }

    #[test]
    fn reject_incompatible_or_incomplete_index() {
        let (mut index, _) = web_atlas::encode(sample()).unwrap();
        assert!(web_atlas::decode(&index, &DIRS[1..]).is_err());
        assert!(web_atlas::decode(&index[..index.len() - 1], DIRS).is_err());
        index.push(0);
        assert!(web_atlas::decode(&index, DIRS).is_err());
        index.pop();
        index[0] ^= 1;
        assert!(web_atlas::decode(&index, DIRS).is_err());
    }

    #[test]
    fn reject_invalid_dimensions_before_reserving_memory() {
        for height in [0, 16_385, u32::MAX] {
            let mut a = sample();
            a.atlas_h = height;
            let (index, _) = web_atlas::encode(a).unwrap();
            assert!(web_atlas::decode(&index, DIRS).is_err());
        }
        let mut a = sample();
        a.sprites.atlas_w = 2;
        let (index, _) = web_atlas::encode(a).unwrap();
        assert!(web_atlas::decode(&index, DIRS).is_err());
    }
}
