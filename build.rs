// Bundle self-contained packs for each executable, using Susuki's file format.
use std::{env, fs, path::PathBuf};

fn bundle(output: &str, dirs: &[&str]) {
    let mut names = Vec::new();
    for dir in dirs {
        println!("cargo:rerun-if-changed={dir}");
        // Optional additive sheets live alongside the volume pack. Include
        // them in both the standalone game and the browser build.
        let sprites = PathBuf::from(dir).join("sprites");
        if sprites.join("sprites.json").is_file() {
            names.push(format!("{dir}/sprites/sprites.json"));
            for entry in fs::read_dir(sprites).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|x| x == "png") {
                    names.push(path.to_str().unwrap().replace('\\', "/"));
                }
            }
        }
        names.push(format!("{dir}/objects.json"));
        let manifest = fs::read_to_string(format!("{dir}/objects.json")).unwrap();
        for entry in fs::read_dir(format!("{dir}/sheets")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|x| x == "png")
                && manifest.contains(path.file_name().unwrap().to_str().unwrap())
            {
                names.push(path.to_str().unwrap().replace('\\', "/"));
            }
        }
    }
    names.sort();
    let mut pack = (names.len() as u32).to_le_bytes().to_vec();
    for path in names {
        let data = fs::read(&path).unwrap();
        for bytes in [path.as_bytes(), data.as_slice()] {
            pack.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            pack.extend_from_slice(bytes);
        }
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(output),
        pack,
    )
    .unwrap();
}

// Both clients append the Silver Storm portrait in the same slot.
fn arena_sheet() {
    const ROW: usize = 144 * 4;
    const HEIGHT: usize = 272;
    let read = |file: &str| {
        println!("cargo:rerun-if-changed={file}");
        fs::read(file).unwrap()
    };
    let shared = read("assets/crest/arena.rgba");
    let boran = read("assets/crest/boran.rgba");
    assert_eq!(shared.len(), 11 * HEIGHT * ROW);
    assert_eq!(boran.len(), HEIGHT * ROW);
    let mut sheet = Vec::with_capacity(shared.len() + boran.len());
    for (row, extra) in shared
        .chunks_exact(shared.len() / HEIGHT)
        .zip(boran.chunks_exact(ROW))
    {
        // The shared sheet ends in Liora. Silver Storm keeps roster ID 10.
        let (stock, wind) = row.split_at(10 * ROW);
        sheet.extend_from_slice(stock);
        sheet.extend_from_slice(extra);
        sheet.extend_from_slice(wind);
    }
    // Keep portrait and ability indices stable. The menu font strikes, full
    // fighter poses and combat artwork share the same texture on both clients.
    let hud = read("assets/crest/realm.rgba");
    assert_eq!(hud.len(), 12 * ROW * (64 + 144 + 16 * 24 + 2 * 36));
    sheet.extend_from_slice(&hud);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("arena.rgba"),
        sheet,
    )
    .unwrap();
}

include!("src/field_dirs.rs");

fn main() {
    println!("cargo:rerun-if-changed=src/field_dirs.rs");
    bundle("scorch.pack", &["assets/scorch"]);
    arena_sheet();
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() != "wasm32" {
        bundle("field.pack", DIRS);
    }
}
