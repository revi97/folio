mod app;
#[cfg(not(feature = "mock"))]
mod artwork;
#[cfg(not(feature = "mock"))]
mod db;
mod design;
mod model;
mod player;
#[cfg(not(feature = "mock"))]
mod scanner;
#[cfg(not(feature = "mock"))]
mod stress;
mod theme;
mod ui;

use std::path::PathBuf;

use app::{CliArgs, FolioApp};

fn parse_args() -> CliArgs {
    let mut screenshot_dir = None;
    let mut media_file = None;
    let mut proof_screenshot = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshots" {
            screenshot_dir = args.next().map(PathBuf::from);
        } else if arg == "--proof-screenshot" {
            proof_screenshot = args.next().map(PathBuf::from);
        } else if !arg.starts_with('-') && media_file.is_none() {
            media_file = Some(PathBuf::from(arg));
        }
    }
    CliArgs {
        screenshot_dir,
        media_file,
        proof_screenshot,
    }
}

fn main() -> eframe::Result<()> {
    #[cfg(not(feature = "mock"))]
    if std::env::args().any(|a| a == "--stress") {
        stress::run_stress_suite();
        return Ok(());
    }

    let cli = parse_args();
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
        Box::new(move |cc| Ok(Box::new(FolioApp::new(cc, cli)))),
    )
}
