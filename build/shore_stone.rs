//! Convert the single bundled MagicaVoxel rock into VoxMap sections at build time.
use std::{fmt::Write, fs, path::Path};

const SOURCE: &str = "assets/zaddyfi-nature/rock_small.vox";

fn number(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}

// The bundled file contains one model and its explicit palette. Reject changes
// to that layout so an updated source can never silently produce the wrong prop.
fn chunk<'a>(input: &mut &'a [u8], tag: &[u8; 4]) -> &'a [u8] {
    assert_eq!(&input[..4], tag, "Unexpected chunk in rock_small.vox");
    assert_eq!(number(&input[8..]), 0, "Expected a leaf chunk");
    let (data, rest) = input[12..].split_at(number(&input[4..]));
    *input = rest;
    data
}

fn material(palette: &[u8], index: u8) -> &'static str {
    let at = (usize::from(index) - 1) * 4;
    match &palette[at..at + 4] {
        [109, 106, 103, 255] => "ShoreRockDark",
        [143, 139, 132, 255] => "ShoreRock",
        [178, 173, 164, 255] => "ShoreRockLight",
        rgba => panic!("Unmapped rock colour {rgba:?}"),
    }
}

pub fn bake(out: &Path) {
    println!("cargo:rerun-if-changed={SOURCE}");
    let bytes = fs::read(SOURCE).expect("Missing rock_small.vox");
    assert_eq!(&bytes[..4], b"VOX ");
    assert_eq!(number(&bytes[4..]), 150);
    assert_eq!(&bytes[8..12], b"MAIN");
    assert_eq!(number(&bytes[12..]), 0);
    assert_eq!(number(&bytes[16..]), bytes.len() - 20);
    let mut input = &bytes[20..];
    let size = chunk(&mut input, b"SIZE");
    assert_eq!(
        [number(size), number(&size[4..]), number(&size[8..])],
        [10, 10, 6]
    );
    let voxels = chunk(&mut input, b"XYZI");
    let palette = chunk(&mut input, b"RGBA");
    assert!(input.is_empty() && palette.len() == 1024);
    assert_eq!(voxels.len(), 4 + 4 * number(voxels));

    let mut columns = [[[0u8; 6]; 9]; 9];
    for &[x, y, z, color] in voxels[4..].as_chunks::<4>().0 {
        // Crop the empty margins and turn VOX +Y into map north.
        assert!((1..=9).contains(&x) && y <= 8 && z < 6 && color != 0);
        let slot = &mut columns[usize::from(8 - y)][usize::from(x - 1)][usize::from(z)];
        assert_eq!(*slot, 0);
        *slot = color;
    }

    let mut table = String::from("[\n");
    for row in columns {
        table.push_str("[\n");
        for layers in row {
            let Some(bottom) = layers.iter().position(|&c| c != 0) else {
                table.push_str("None,\n");
                continue;
            };
            let top = layers.iter().rposition(|&c| c != 0).unwrap() + 1;
            let filled = &layers[bottom..top];
            assert!(
                !filled.contains(&0),
                "A hollow column needs multiple vertical spans"
            );
            let cap = layers[top - 1];
            let cap_depth = filled.iter().rev().take_while(|&&c| c == cap).count();
            let eave = top - cap_depth;
            // Keep the upper band and choose the most frequent lower colour.
            let lower = &layers[bottom..eave];
            let side = lower
                .iter()
                .copied()
                .max_by_key(|c| lower.iter().filter(|v| *v == c).count())
                .unwrap_or(cap);
            writeln!(
                table,
                "Some(({bottom}, {eave}, {top}, Material::{}, Material::{})),",
                material(palette, side),
                material(palette, cap)
            )
            .unwrap();
        }
        table.push_str("],\n");
    }
    table.push_str("]\n");
    fs::write(out.join("shore_stone.rs"), table).expect("Could not bake shore stone");
}
