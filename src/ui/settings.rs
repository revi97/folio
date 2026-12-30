use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::states::ScreenState;
use crate::design::typography;
use crate::model::{FolderEntry, FolderKind, LibraryData};
use crate::theme::{ThemeId, ThemeMode, ThemeTokens};
use crate::ui::UiAction;

#[cfg_attr(feature = "mock", allow(dead_code))]
#[derive(Debug, Clone, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        checked_version: String,
    },
    Available {
        version: String,
        tag: String,
        html_url: String,
        notes: String,
        asset_name: Option<String>,
        asset_size_mb: f32,
    },
    Downloading {
        version: String,
        asset_name: String,
    },
    ReadyToInstall {
        version: String,
        path: String,
        checksum_ok: bool,
    },
    Error(String),
}

pub struct SettingsState {
    pub daily_scan: bool,
    pub download_artwork: bool,
    pub reduced_motion: bool,
    pub hw_decode_default: bool,
    pub last_scan_note: String,
    pub new_folder_kind: FolderKind,
    pub update_status: UpdateStatus,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            daily_scan: true,
            download_artwork: true,
            reduced_motion: false,
            hw_decode_default: true,
            last_scan_note: "Last scan: Today, 09:16 (no changes pending)".to_owned(),
            new_folder_kind: FolderKind::Mixed,
            update_status: UpdateStatus::Idle,
        }
    }
}

pub fn render_settings(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &mut LibraryData,
    theme_mode: &mut ThemeMode,
    screen_state: &mut ScreenState,
    settings: &mut SettingsState,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Settings")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(12.0);

    // 1. Folders & Scanning
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Library Folders")
                        .font(typography::display(20.0))
                        .color(t.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Scan now")
                                    .font(typography::body(13.0))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        actions.push(UiAction::ScanNow);
                        settings.last_scan_note =
                            "Incremental scan completed (mock preview).".to_owned();
                    }
                });
            });
            ui.label(
                RichText::new("Folio recursively scans the folders you add and all subfolders inside them. Media files are never modified or deleted.")
                    .font(typography::body(12.5))
                    .color(t.text_muted),
            );
            ui.add_space(10.0);

            let mut remove_idx: Option<usize> = None;
            for (idx, folder) in lib.folders.iter_mut().enumerate() {
                egui::Frame::NONE
                    .fill(t.surface)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&folder.path)
                                        .font(typography::mono(12.5))
                                        .color(t.text),
                                );
                                let status = if folder.offline {
                                    "Offline — drive disconnected"
                                } else if folder.excluded {
                                    "Excluded from scans"
                                } else {
                                    "Active"
                                };
                                ui.label(
                                    RichText::new(format!(
                                        "{} • {} items • {} • {}",
                                        folder.kind.label(),
                                        folder.item_count,
                                        folder.last_scan,
                                        status
                                    ))
                                    .font(typography::body(11.5))
                                    .color(if folder.offline { t.warning } else { t.text_muted }),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Remove").clicked() {
                                        remove_idx = Some(idx);
                                    }
                                    let ex_label = if folder.excluded { "Include" } else { "Exclude" };
                                    if ui.small_button(ex_label).clicked() {
                                        folder.excluded = !folder.excluded;
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(6.0);
            }
            if let Some(idx) = remove_idx {
                lib.folders.remove(idx);
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("new_folder_kind")
                    .selected_text(settings.new_folder_kind.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.new_folder_kind,
                            FolderKind::Video,
                            "Video",
                        );
                        ui.selectable_value(
                            &mut settings.new_folder_kind,
                            FolderKind::Music,
                            "Music",
                        );
                        ui.selectable_value(
                            &mut settings.new_folder_kind,
                            FolderKind::Mixed,
                            "Mixed",
                        );
                    });
                let btn = egui::Button::new(
                    RichText::new("+ Add folder...")
                        .font(typography::body(13.0))
                        .color(t.on_accent),
                )
                .fill(t.accent)
                .corner_radius(CornerRadius::same(8));
                if ui.add(btn).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title("Select Media Folder")
                        .pick_folder()
                {
                    let path_str = path.to_string_lossy().into_owned();
                    if !lib.folders.iter().any(|f| f.path == path_str) {
                        lib.folders.push(FolderEntry {
                            path: path_str,
                            kind: settings.new_folder_kind,
                            excluded: false,
                            item_count: 0,
                            last_scan: "Scanning...".to_owned(),
                            offline: false,
                        });
                        actions.push(UiAction::ScanNow);
                    }
                }
            });

            ui.add_space(8.0);
            ui.checkbox(
                &mut settings.daily_scan,
                "Scan once a day while open (and on launch if >24h since last scan)",
            );
            ui.label(
                RichText::new(&settings.last_scan_note)
                    .font(typography::body(12.0))
                    .color(t.text_muted),
            );
        });

    ui.add_space(16.0);

    // 2. Appearance & Themes
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Appearance & Themes")
                    .font(typography::display(20.0))
                    .color(t.text),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let follow = *theme_mode == ThemeMode::FollowSystem;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Follow System")
                                .font(typography::body(13.0))
                                .color(if follow { t.on_accent } else { t.text }),
                        )
                        .fill(if follow { t.accent } else { t.surface })
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                {
                    *theme_mode = ThemeMode::FollowSystem;
                }

                for id in ThemeId::ALL {
                    let tok = id.tokens();
                    let active = *theme_mode == ThemeMode::Fixed(id);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(tok.name)
                                    .font(typography::body(13.0))
                                    .color(if active { t.on_accent } else { t.text }),
                            )
                            .fill(if active { t.accent } else { t.surface })
                            .stroke(Stroke::new(1.0_f32, t.rule))
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        *theme_mode = ThemeMode::Fixed(id);
                    }
                }
            });
            ui.add_space(8.0);
            ui.checkbox(&mut settings.reduced_motion, "Reduced motion");
            ui.checkbox(
                &mut settings.hw_decode_default,
                "Hardware video decoding by default",
            );
            ui.add_space(6.0);
            ui.checkbox(
                &mut settings.download_artwork,
                "Download artwork from keyless sources (TVmaze, Wikimedia Commons, Cover Art Archive)",
            );
            ui.label(
                RichText::new("No API keys required. Attribution and rate limits respected; falls back to embedded art, sidecar files, or a video frame.")
                    .font(typography::body(12.0))
                    .color(t.text_muted),
            );
        });

    ui.add_space(16.0);

    // 3. UI Preview State Toggle (for Phase 1 inspection of Empty / Loading / Scanning / Error)
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Preview Library State (Mock Mode)")
                    .font(typography::display(18.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new("Switch between Ready, Empty, Loading, Scanning, and Error states across all library screens.")
                    .font(typography::body(12.5))
                    .color(t.text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for st in ScreenState::ALL {
                    let active = *screen_state == st;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(st.label())
                                    .font(typography::body(12.5))
                                    .color(if active { t.on_accent } else { t.text }),
                            )
                            .fill(if active { t.accent } else { t.surface })
                            .stroke(Stroke::new(1.0_f32, t.rule))
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        *screen_state = st;
                    }
                }
            });
        });

    ui.add_space(16.0);

    // 3b. Updates (opt-in GitHub Releases check & download)
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Updates")
                            .font(typography::display(18.0))
                            .color(t.text),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Current version: v{}  •  Checks GitHub only when you click the button.",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .font(typography::body(12.5))
                        .color(t.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let busy = matches!(
                        settings.update_status,
                        UpdateStatus::Checking | UpdateStatus::Downloading { .. }
                    );
                    if ui
                        .add_enabled(
                            !busy,
                            egui::Button::new(
                                RichText::new("Check for Updates")
                                    .font(typography::body(13.0))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        actions.push(UiAction::CheckForUpdates);
                    }
                });
            });

            match &settings.update_status {
                UpdateStatus::Idle => {}
                UpdateStatus::Checking => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Checking GitHub Releases for updates...")
                            .font(typography::body(13.0))
                            .color(t.text_muted),
                    );
                }
                UpdateStatus::UpToDate { checked_version } => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("You are up to date (v{checked_version})."))
                            .font(typography::body(13.0))
                            .color(t.success),
                    );
                }
                UpdateStatus::Available {
                    version,
                    tag,
                    html_url,
                    notes,
                    asset_name,
                    asset_size_mb,
                } => {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!("Update available: {tag} (v{version})"))
                            .font(typography::body(14.0))
                            .color(t.accent)
                            .strong(),
                    );
                    if let Some(name) = asset_name {
                        ui.label(
                            RichText::new(format!("Installer: {name} ({asset_size_mb:.1} MB)"))
                                .font(typography::mono(12.0))
                                .color(t.text_muted),
                        );
                    }
                    if !notes.is_empty() {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(notes)
                                .font(typography::body(12.5))
                                .color(t.text),
                        );
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if asset_name.is_some()
                            && ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Approve & Download Update")
                                            .font(typography::body(13.0))
                                            .color(t.on_accent),
                                    )
                                    .fill(t.accent)
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                        {
                            actions.push(UiAction::DownloadUpdate);
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Open Release Page")
                                        .font(typography::body(13.0))
                                        .color(t.text),
                                )
                                .fill(t.surface)
                                .stroke(Stroke::new(1.0_f32, t.rule))
                                .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            actions.push(UiAction::OpenUrl(html_url.clone()));
                        }
                    });
                }
                UpdateStatus::Downloading {
                    version,
                    asset_name,
                } => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!(
                            "Downloading {asset_name} (v{version}) and verifying SHA-256..."
                        ))
                        .font(typography::body(13.0))
                        .color(t.text_muted),
                    );
                }
                UpdateStatus::ReadyToInstall {
                    version,
                    path,
                    checksum_ok,
                } => {
                    ui.add_space(10.0);
                    let verify_msg = if *checksum_ok {
                        "SHA-256 verified"
                    } else {
                        "no SHA256SUMS.txt found in release"
                    };
                    ui.label(
                        RichText::new(format!(
                            "Update v{version} downloaded ({verify_msg})."
                        ))
                        .font(typography::body(13.5))
                        .color(t.accent)
                        .strong(),
                    );
                    ui.label(
                        RichText::new(path)
                            .font(typography::mono(11.5))
                            .color(t.text_muted),
                    );
                    ui.add_space(6.0);
                    let install_label = if cfg!(target_os = "windows") {
                        "Install Update & Restart"
                    } else if cfg!(target_os = "macos") {
                        "Open Downloaded DMG"
                    } else {
                        "Open Download Folder"
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(install_label)
                                    .font(typography::body(13.0))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        actions.push(UiAction::InstallUpdate);
                    }
                }
                UpdateStatus::Error(err) => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("Update error: {err}"))
                            .font(typography::body(12.5))
                            .color(t.error),
                    );
                }
            }
        });

    ui.add_space(16.0);

    // 4. Commands & Keyboard Shortcuts Reference
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Commands & Shortcuts")
                    .font(typography::display(18.0))
                    .color(t.text),
            );
            ui.add_space(6.0);
            for (key, desc) in [
                ("Cmd+B / Ctrl+B", "Toggle sidebar"),
                ("Space", "Play / Pause (Video & Music)"),
                (
                    "Click / Drag Seekbar",
                    "Tap or drag to jump to any position",
                ),
                ("Left / Right", "Seek -10s / +10s (Video & Music)"),
                ("Shift+Left / Right", "Seek -30s / +30s (Video & Music)"),
                ("J / L", "Seek -10s / +10s"),
                ("0 – 9", "Jump to 0% – 90% of timeline"),
                ("Home / End", "Jump to start / end"),
                ("[ / ]", "Playback speed -0.25x / +0.25x"),
                (". (Period)", "Frame step +1 (Video)"),
                ("R / T", "Move subtitles up / down (Video)"),
                ("Up / Down / Scroll", "Adjust volume ±5%"),
                ("Double-click Video", "Toggle fullscreen"),
                ("Click Video", "Play / Pause"),
                ("F", "Toggle Fullscreen"),
                ("M", "Mute / Unmute"),
                ("Esc", "Exit player / Close detail"),
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{key:<22}"))
                            .font(typography::mono(12.5))
                            .color(t.accent),
                    );
                    ui.label(
                        RichText::new(desc)
                            .font(typography::body(13.0))
                            .color(t.text),
                    );
                });
            }
        });

    ui.add_space(16.0);

    // 5. Licenses & Third-Party Notices
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.label(
                RichText::new("Licenses & Third-Party Notices")
                    .font(typography::display(18.0))
                    .color(t.text),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Folio v0.1.0 — App license pending owner selection (see THIRD_PARTY.md).",
                )
                .font(typography::body(12.5))
                .color(t.text_muted),
            );
            ui.add_space(8.0);
            for (pkg, lic) in [
                ("libmpv", "GPL-2.0+ / LGPL-2.1+"),
                ("SQLite (via rusqlite)", "Public Domain / MIT"),
                ("egui / eframe / egui_glow", "MIT / Apache-2.0"),
                ("Fraunces & Inter fonts", "SIL OFL 1.1"),
                (
                    "lofty / walkdir / ureq / image / rfd",
                    "MIT / Apache-2.0 / Unlicense",
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{pkg:<36}"))
                            .font(typography::mono(12.0))
                            .color(t.text),
                    );
                    ui.label(
                        RichText::new(lic)
                            .font(typography::body(12.5))
                            .color(t.text_muted),
                    );
                });
            }
        });
}
