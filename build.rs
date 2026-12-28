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

fn main() {
    bundle("scorch.pack", &["assets/scorch"]);
    bundle(
        "field.pack",
        &[
            "assets/meadow",
            "assets/stride",
            "assets/attacks",
            "assets/skills",
            "assets/kumbaba",
            "assets/sand",
            "assets/roster",
            "assets/techniques",
            "assets/siege",
            "assets/grove",
            "assets/varek",
            "assets/ghoul",
            "assets/wind",
        ],
    );
}
