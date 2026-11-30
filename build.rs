use image::imageops::{resize, FilterType};
use std::{env, fs, path::PathBuf};
#[path = "build/shore_stone.rs"]
mod shore_stone;

fn main() {
    let source = "assets/Bellaria-sammansatt.png";
    println!("cargo:rerun-if-changed={source}");
    let original = image::open(source)
        .expect("Bellaria-kartan saknas")
        .into_rgba8();
    let atlas = resize(
        &original,
        original.width().div_ceil(4),
        original.height().div_ceil(4),
        FilterType::Triangle,
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    shore_stone::bake(&out);
    atlas
        .save(out.join("bellaria.png"))
        .expect("Kunde inte bygga kartunderlaget");
    // Package the original art in independently decodable tiles for close-up editing.
    let mut index = String::from("const TILES: &[(u32,u32,&[u8])] = &[\n");
    for y in (0..original.height()).step_by(512) {
        for x in (0..original.width()).step_by(512) {
            let tile = image::imageops::crop_imm(
                &original,
                x,
                y,
                512.min(original.width() - x),
                512.min(original.height() - y),
            )
            .to_image();
            if tile.pixels().all(|p| p[3] == 0) {
                continue;
            }
            let name = format!("tile-{x}-{y}.png");
            tile.save(out.join(&name))
                .expect("Kunde inte packa kartdetaljer");
            index.push_str(&format!(
                "({},{},include_bytes!({name:?})),\n",
                x / 4,
                y / 4
            ));
        }
    }
    index.push_str("];\n");
    fs::write(out.join("tiles.rs"), index).expect("Kunde inte bygga kartindex");
}
