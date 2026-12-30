use std::path::PathBuf;

use egui::{RichText, Ui};

use crate::design::typography;
use crate::model::{MusicPlayerState, VideoPlayerState};
use crate::theme::{ThemeId, ThemeMode, ThemeTokens};
use crate::ui::{Screen, UiAction};

pub fn render_menu_bar(
    ui: &mut Ui,
    t: &ThemeTokens,
    theme_mode: &mut ThemeMode,
    vp: &mut VideoPlayerState,
    mp: &mut MusicPlayerState,
    actions: &mut Vec<UiAction>,
) {
    egui::menu::bar(ui, |ui| {
        ui.menu_button(
            RichText::new("Media")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Open File...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            "Media",
                            &[
                                "mp4", "mkv", "mov", "avi", "webm", "m4v", "ts", "wmv", "mp3",
                                "flac", "m4a", "aac", "ogg", "opus", "wav", "aiff",
                            ],
                        )
                        .pick_file()
                    {
                        actions.push(UiAction::OpenMediaFile(path));
                    }
                    ui.close_menu();
                }
                if ui.button("Open Folder...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        actions.push(UiAction::OpenFolder(path));
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Open Playlist...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("M3U Playlist", &["m3u", "m3u8"])
                        .pick_file()
                    {
                        actions.push(UiAction::OpenPlaylistFile(path));
                    }
                    ui.close_menu();
                }
                if ui.button("Save Playlist...").clicked() {
                    actions.push(UiAction::SavePlaylistDialog);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Scan Library Now").clicked() {
                    actions.push(UiAction::ScanNow);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Quit Folio").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            },
        );

        ui.menu_button(
            RichText::new("Playback")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Play / Pause (Space)").clicked() {
                    actions.push(UiAction::TogglePlayPause);
                    ui.close_menu();
                }
                if ui.button("Jump Forward +10s (Right)").clicked() {
                    actions.push(UiAction::SeekRelative(10));
                    ui.close_menu();
                }
                if ui.button("Jump Backward -10s (Left)").clicked() {
                    actions.push(UiAction::SeekRelative(-10));
                    ui.close_menu();
                }
                ui.separator();
                ui.menu_button("Speed", |ui| {
                    for s in [0.25, 0.5, 1.0, 1.25, 1.5, 2.0, 4.0] {
                        if ui
                            .selectable_value(&mut vp.speed, s, format!("{s:.2}x"))
                            .clicked()
                        {
                            actions.push(UiAction::SetVideoSpeed(s));
                            ui.close_menu();
                        }
                    }
                });
                if ui.button("Frame Step +1 (.)").clicked() {
                    actions.push(UiAction::FrameStep);
                    ui.close_menu();
                }
            },
        );

        ui.menu_button(
            RichText::new("Audio")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.checkbox(&mut vp.muted, "Mute (M)").changed() {
                    actions.push(UiAction::SetMuted(vp.muted));
                }
                ui.checkbox(&mut mp.replay_gain, "ReplayGain");
                ui.checkbox(&mut mp.gapless, "Gapless Playback");
                ui.separator();
                if ui.button("Open Music Player").clicked() {
                    actions.push(UiAction::Navigate(Screen::MusicPlayer));
                    ui.close_menu();
                }
                if ui.button("Mini Player Window").clicked() {
                    actions.push(UiAction::ToggleMusicMiniWindow);
                    ui.close_menu();
                }
            },
        );

        ui.menu_button(
            RichText::new("Video")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Toggle Fullscreen (F)").clicked() {
                    let is_fs = ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Fullscreen(!is_fs));
                    ui.close_menu();
                }
                ui.checkbox(&mut vp.pip, "Picture-in-Picture");
                ui.checkbox(&mut vp.hw_decode, "Hardware Decoding");
                ui.separator();
                if ui.button("Open Video Player").clicked() {
                    actions.push(UiAction::Navigate(Screen::VideoPlayer));
                    ui.close_menu();
                }
            },
        );

        ui.menu_button(
            RichText::new("Subtitle")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Add Subtitle File...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Subtitles", &["srt", "ass", "ssa", "vtt", "sub"])
                        .pick_file()
                    {
                        actions.push(UiAction::AddExternalSubtitle(path));
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Move Subtitles Up (R)").clicked() {
                    actions.push(UiAction::AdjustSubtitlePos(-5));
                }
                if ui.button("Move Subtitles Down (T)").clicked() {
                    actions.push(UiAction::AdjustSubtitlePos(5));
                }
                if ui.button("Reset Subtitle Position (95%)").clicked() {
                    actions.push(UiAction::AdjustSubtitlePos(0));
                }
                ui.separator();
                for (i, label) in vp.subtitle_tracks.iter().enumerate() {
                    ui.selectable_value(&mut vp.subtitle_track, i, label);
                }
            },
        );

        ui.menu_button(
            RichText::new("View")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Toggle Sidebar (Cmd+B / Ctrl+B)").clicked() {
                    actions.push(UiAction::ToggleSidebar);
                    ui.close_menu();
                }
                ui.menu_button("Theme", |ui| {
                    ui.selectable_value(theme_mode, ThemeMode::FollowSystem, "Follow System");
                    for id in ThemeId::ALL {
                        ui.selectable_value(theme_mode, ThemeMode::Fixed(id), id.tokens().name);
                    }
                });
            },
        );

        ui.menu_button(
            RichText::new("Tools")
                .font(typography::body(12.5))
                .color(t.text),
            |ui| {
                if ui.button("Check for Updates...").clicked() {
                    actions.push(UiAction::Navigate(Screen::Settings));
                    actions.push(UiAction::CheckForUpdates);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Settings & Commands").clicked() {
                    actions.push(UiAction::Navigate(Screen::Settings));
                    ui.close_menu();
                }
                if ui.button("Licenses & About").clicked() {
                    actions.push(UiAction::Navigate(Screen::Settings));
                    ui.close_menu();
                }
            },
        );
    });
}

#[allow(dead_code)]
fn _keep_pathbuf(_: PathBuf) {}
