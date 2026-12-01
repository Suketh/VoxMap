#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ambient;
mod atlas;
#[cfg(test)]
mod benchmarks;
mod building;
mod cartography;
mod detail;
mod drape;
mod editor;
mod example;
mod firstperson;
mod houses;
mod import;
mod landscape;
mod materials;
mod more_assets;
mod presets;
mod project;
mod recovery;
mod reference_assets;
mod reference_caves;
mod reference_map;
mod roads;
mod sculpt;
mod settlement;
mod shore;
mod style;
mod sunlight;
mod surroundings;
mod terrain;
#[cfg(test)]
mod tests;
mod view;
mod village;
mod world;

fn options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(concat!("VoxMap ", env!("CARGO_PKG_VERSION")))
            .with_inner_size([1300., 820.])
            .with_min_inner_size([840., 560.]),
        ..Default::default()
    }
}

fn create_editor(
    cc: &eframe::CreationContext<'_>,
    initial: Option<std::path::PathBuf>,
) -> editor::Editor {
    let mut editor = editor::Editor::new(&cc.egui_ctx, initial);
    if let Some(gl) = &cc.gl {
        match sunlight::Sunlight::new(gl) {
            Ok(pass) => editor.sunlight = Some(pass),
            Err(reason) => eprintln!("Solljus: {reason}"),
        }
    }
    editor
}

fn main() -> eframe::Result<()> {
    let initial = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::PathBuf::from("--referens")));
    eframe::run_native(
        "VoxMap",
        options(),
        Box::new(move |cc| {
            let mut editor = create_editor(cc, initial);
            editor.enable_local_recovery();
            Ok(Box::new(editor))
        }),
    )
}
