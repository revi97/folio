mod app;
mod design;
mod model;
mod theme;
mod ui;

use std::path::PathBuf;

use app::FolioApp;

fn parse_screenshot_dir() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshots" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    let screenshot_dir = parse_screenshot_dir();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Folio")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Folio",
        native_options,
        Box::new(move |cc| Ok(Box::new(FolioApp::new(cc, screenshot_dir)))),
    )
}
