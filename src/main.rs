#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ambient;
mod building;
mod cartography;
mod detail;
mod editor;
mod example;
mod houses;
mod import;
mod landscape;
mod materials;
mod presets;
mod project;
mod sunlight;
mod terrain;
#[cfg(test)]
mod tests;
mod view;
mod world;

fn main() -> eframe::Result<()> {
    let initial = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(concat!("VoxMap ", env!("CARGO_PKG_VERSION")))
            .with_inner_size([1300., 820.])
            .with_min_inner_size([840., 560.]),
        ..Default::default()
    };
    eframe::run_native(
        "VoxMap",
        options,
        Box::new(move |cc| {
            let mut editor = editor::Editor::new(&cc.egui_ctx, initial);
            if let Some(gl) = &cc.gl {
                match sunlight::Sunlight::new(gl) {
                    Ok(pass) => editor.sunlight = Some(pass),
                    Err(reason) => eprintln!("Solljus: {reason}"),
                }
            }
            Ok(Box::new(editor))
        }),
    )
}
