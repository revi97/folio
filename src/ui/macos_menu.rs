use muda::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};

use crate::model::VideoPlayerState;
use crate::theme::{ThemeId, ThemeMode};
use crate::ui::{Screen, UiAction};

pub struct MacMenuBar {
    _menu: Menu,
}

fn item(id: &str, label: &str) -> MenuItem {
    MenuItem::with_id(MenuId::new(id), label, true, None)
}

pub fn init_macos_menu() -> MacMenuBar {
    let menu = Menu::new();

    // Standard macOS application menu
    let app_menu = Submenu::new("Folio", true);
    let _ = app_menu.append_items(&[
        &PredefinedMenuItem::about(Some("About Folio"), None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::services(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::hide(None),
        &PredefinedMenuItem::hide_others(None),
        &PredefinedMenuItem::show_all(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::quit(Some("Quit Folio")),
    ]);

    // Media
    let media_menu = Submenu::new("Media", true);
    let _ = media_menu.append_items(&[
        &item("media.open_file", "Open File..."),
        &item("media.open_folder", "Open Folder..."),
        &PredefinedMenuItem::separator(),
        &item("media.open_playlist", "Open Playlist..."),
        &item("media.save_playlist", "Save Playlist..."),
        &PredefinedMenuItem::separator(),
        &item("media.scan_now", "Scan Library Now"),
    ]);

    // Playback
    let playback_menu = Submenu::new("Playback", true);
    let speed_menu = Submenu::new("Speed", true);
    for s in [0.25_f32, 0.5, 1.0, 1.25, 1.5, 2.0, 4.0] {
        let _ = speed_menu.append(&item(
            &format!("playback.speed.{s:.2}"),
            &format!("{s:.2}x"),
        ));
    }
    let _ = playback_menu.append_items(&[
        &item("playback.toggle", "Play / Pause (Space)"),
        &item("playback.fwd10", "Jump Forward +10s (Right)"),
        &item("playback.back10", "Jump Backward -10s (Left)"),
        &PredefinedMenuItem::separator(),
        &speed_menu,
        &item("playback.frame_step", "Frame Step +1 (.)"),
    ]);

    // Audio
    let audio_menu = Submenu::new("Audio", true);
    let _ = audio_menu.append_items(&[
        &item("audio.mute", "Toggle Mute (M)"),
        &PredefinedMenuItem::separator(),
        &item("audio.open_player", "Open Music Player"),
        &item("audio.mini_window", "Mini Player Window"),
    ]);

    // Video
    let video_menu = Submenu::new("Video", true);
    let _ = video_menu.append_items(&[
        &item("video.fullscreen", "Toggle Fullscreen (F)"),
        &PredefinedMenuItem::separator(),
        &item("video.open_player", "Open Video Player"),
    ]);

    // Subtitle
    let subtitle_menu = Submenu::new("Subtitle", true);
    let _ = subtitle_menu.append_items(&[
        &item("subtitle.add", "Add Subtitle File..."),
        &PredefinedMenuItem::separator(),
        &item("subtitle.pos_up", "Move Subtitles Up (R)"),
        &item("subtitle.pos_down", "Move Subtitles Down (T)"),
        &item("subtitle.pos_reset", "Reset Subtitle Position (95%)"),
    ]);

    // View
    let view_menu = Submenu::new("View", true);
    let theme_menu = Submenu::new("Theme", true);
    let _ = theme_menu.append(&item("view.theme.system", "Follow System"));
    for id in ThemeId::ALL {
        let _ = theme_menu.append(&item(
            &format!("view.theme.{}", id.slug()),
            id.tokens().name,
        ));
    }
    let _ = view_menu.append_items(&[
        &item("view.toggle_sidebar", "Toggle Sidebar (Cmd+B)"),
        &theme_menu,
    ]);

    // Tools
    let tools_menu = Submenu::new("Tools", true);
    let _ = tools_menu.append_items(&[
        &item("tools.check_updates", "Check for Updates..."),
        &PredefinedMenuItem::separator(),
        &item("tools.settings", "Settings & Commands"),
        &item("tools.about", "Licenses & About"),
    ]);

    let _ = menu.append_items(&[
        &app_menu,
        &media_menu,
        &playback_menu,
        &audio_menu,
        &video_menu,
        &subtitle_menu,
        &view_menu,
        &tools_menu,
    ]);
    menu.init_for_nsapp();
    MacMenuBar { _menu: menu }
}

pub fn poll_macos_menu_events(
    ctx: &egui::Context,
    theme_mode: &mut ThemeMode,
    vp: &mut VideoPlayerState,
    actions: &mut Vec<UiAction>,
) {
    while let Ok(ev) = MenuEvent::receiver().try_recv() {
        let id = ev.id.0.as_str();
        match id {
            "media.open_file" => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        "Media",
                        &[
                            "mp4", "mkv", "mov", "avi", "webm", "m4v", "ts", "wmv", "mp3", "flac",
                            "m4a", "aac", "ogg", "opus", "wav", "aiff",
                        ],
                    )
                    .pick_file()
                {
                    actions.push(UiAction::OpenMediaFile(path));
                }
            }
            "media.open_folder" => {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    actions.push(UiAction::OpenFolder(path));
                }
            }
            "media.open_playlist" => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("M3U Playlist", &["m3u", "m3u8"])
                    .pick_file()
                {
                    actions.push(UiAction::OpenPlaylistFile(path));
                }
            }
            "media.save_playlist" => actions.push(UiAction::SavePlaylistDialog),
            "media.scan_now" => actions.push(UiAction::ScanNow),
            "playback.toggle" => actions.push(UiAction::TogglePlayPause),
            "playback.fwd10" => actions.push(UiAction::SeekRelative(10)),
            "playback.back10" => actions.push(UiAction::SeekRelative(-10)),
            "playback.frame_step" => actions.push(UiAction::FrameStep),
            "audio.mute" => {
                vp.muted = !vp.muted;
                actions.push(UiAction::SetMuted(vp.muted));
            }
            "audio.open_player" => actions.push(UiAction::Navigate(Screen::MusicPlayer)),
            "audio.mini_window" => actions.push(UiAction::ToggleMusicMiniWindow),
            "video.fullscreen" => {
                let is_fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!is_fs));
            }
            "video.open_player" => actions.push(UiAction::Navigate(Screen::VideoPlayer)),
            "subtitle.add" => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Subtitles", &["srt", "ass", "ssa", "vtt", "sub"])
                    .pick_file()
                {
                    actions.push(UiAction::AddExternalSubtitle(path));
                }
            }
            "subtitle.pos_up" => actions.push(UiAction::AdjustSubtitlePos(-5)),
            "subtitle.pos_down" => actions.push(UiAction::AdjustSubtitlePos(5)),
            "subtitle.pos_reset" => actions.push(UiAction::AdjustSubtitlePos(0)),
            "view.toggle_sidebar" => actions.push(UiAction::ToggleSidebar),
            "view.theme.system" => *theme_mode = ThemeMode::FollowSystem,
            "tools.check_updates" => {
                actions.push(UiAction::Navigate(Screen::Settings));
                actions.push(UiAction::CheckForUpdates);
            }
            "tools.settings" | "tools.about" => actions.push(UiAction::Navigate(Screen::Settings)),
            other => {
                if let Some(speed_str) = other.strip_prefix("playback.speed.")
                    && let Ok(s) = speed_str.parse::<f32>()
                {
                    vp.speed = s;
                    actions.push(UiAction::SetVideoSpeed(s));
                } else if let Some(slug) = other.strip_prefix("view.theme.")
                    && let Some(tid) = ThemeId::ALL.into_iter().find(|t| t.slug() == slug)
                {
                    *theme_mode = ThemeMode::Fixed(tid);
                }
            }
        }
    }
}
