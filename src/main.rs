#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
#[cfg(not(feature = "mock"))]
mod updater;
mod win_log;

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
    win_log::init();

    #[cfg(not(feature = "mock"))]
    if std::env::args().any(|a| a == "--stress") {
        stress::run_stress_suite();
        return Ok(());
    }

    let cli = parse_args();
    win_log::log(&format!(
        "Launching eframe (media_file={:?})",
        cli.media_file
    ));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Folio")
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([960.0, 600.0]);
    if let Ok(icon) =
        eframe::icon_data::from_png_bytes(include_bytes!("../packaging/icons/folio-256.png"))
    {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let res = eframe::run_native(
        "Folio",
        native_options,
        Box::new(move |cc| Ok(Box::new(FolioApp::new(cc, cli)))),
    );
    if let Err(ref e) = res {
        win_log::log(&format!("eframe exited with error: {e}"));
    } else {
        win_log::log("Folio exited cleanly");
    }
    res
}
