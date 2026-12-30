use std::path::PathBuf;

use egui::{CornerRadius, Key, Margin, Stroke};

use crate::design::grain::PaperGrain;
use crate::design::states::ScreenState;
use crate::design::typography;
#[cfg(not(feature = "mock"))]
use crate::model::{AbLoopState, RepeatMode};
use crate::model::{LibraryData, MusicPlayerState, VideoPlayerState};
use crate::theme::{self, ThemeId, ThemeMode};
use crate::ui::films::FilmSort;
use crate::ui::music::MusicTab;
use crate::ui::settings::SettingsState;
use crate::ui::{DetailTarget, Screen, UiAction};

const SIDEBAR_OPEN_KEY: &str = "folio.sidebar_open";
const THEME_MODE_KEY: &str = "folio.theme_mode";
const SUBTITLE_POS_KEY: &str = "folio.subtitle_pos";
const VIDEO_VOLUME_KEY: &str = "folio.video_volume";
const MUSIC_VOLUME_KEY: &str = "folio.music_volume";
const MUTED_KEY: &str = "folio.muted";
const DOWNLOAD_ARTWORK_KEY: &str = "folio.download_artwork";
const RESUME_POSITIONS_KEY: &str = "folio.resume_positions";

#[derive(Debug, Clone)]
pub struct CliArgs {
    pub screenshot_dir: Option<PathBuf>,
    #[cfg_attr(feature = "mock", allow(dead_code))]
    pub media_file: Option<PathBuf>,
    pub proof_screenshot: Option<PathBuf>,
}

#[derive(Debug, Clone)]
struct ProofScreenshotPlan {
    out_path: PathBuf,
    wait_frames: u8,
    requested: bool,
}

#[derive(Debug, Clone)]
struct ScreenshotStep {
    theme: ThemeId,
    screen: Screen,
    sidebar_open: bool,
    filename: String,
}

#[derive(Debug, Clone)]
struct ScreenshotPlan {
    dir: PathBuf,
    steps: Vec<ScreenshotStep>,
    index: usize,
    wait_frames: u8,
    requested: bool,
}

impl ScreenshotPlan {
    fn new(dir: PathBuf) -> Self {
        let screens = [
            Screen::Home,
            Screen::Films,
            Screen::Shows,
            Screen::Music,
            Screen::Playlists,
            Screen::Liked,
            Screen::Search,
            Screen::Settings,
            Screen::VideoPlayer,
            Screen::MusicPlayer,
        ];
        let mut steps = Vec::new();
        for theme in [ThemeId::Paper, ThemeId::Ink] {
            for screen in screens {
                steps.push(ScreenshotStep {
                    theme,
                    screen,
                    sidebar_open: true,
                    filename: format!("{}_{}.png", theme.slug(), screen.slug()),
                });
            }
            steps.push(ScreenshotStep {
                theme,
                screen: Screen::Home,
                sidebar_open: false,
                filename: format!("{}_home_sidebar_closed.png", theme.slug()),
            });
        }
        steps.push(ScreenshotStep {
            theme: ThemeId::Wire,
            screen: Screen::Home,
            sidebar_open: true,
            filename: "wire_home.png".to_owned(),
        });
        Self {
            dir,
            steps,
            index: 0,
            wait_frames: 2,
            requested: false,
        }
    }
}

#[cfg(not(feature = "mock"))]
type ScanResultRx = std::sync::mpsc::Receiver<
    Option<(
        LibraryData,
        std::collections::HashMap<String, crate::db::FileStamp>,
    )>,
>;

pub struct FolioApp {
    theme_mode: ThemeMode,
    sidebar_open: bool,
    active_screen: Screen,
    detail: Option<DetailTarget>,
    screen_state: ScreenState,
    library: LibraryData,
    video_player: VideoPlayerState,
    music_player: MusicPlayerState,
    grain: PaperGrain,
    film_genre: String,
    film_sort: FilmSort,
    selected_season: u16,
    music_tab: MusicTab,
    new_playlist_name: String,
    playlist_note: Option<String>,
    search_query: String,
    settings: SettingsState,
    last_applied_theme: Option<(ThemeId, bool)>,
    saved_window_size: Option<egui::Vec2>,
    #[cfg(target_os = "macos")]
    _mac_menu: Option<crate::ui::macos_menu::MacMenuBar>,
    screenshot_plan: Option<ScreenshotPlan>,
    proof_screenshot: Option<ProofScreenshotPlan>,
    #[cfg(not(feature = "mock"))]
    mpv: Option<crate::player::mpv_gl::MpvGlPlayer>,
    #[cfg(not(feature = "mock"))]
    audio_mpv: Option<crate::player::mpv_gl::MpvAudioPlayer>,
    #[cfg(not(feature = "mock"))]
    mpv_error: Option<String>,
    #[cfg(not(feature = "mock"))]
    scan_rx: Option<ScanResultRx>,
    #[cfg(not(feature = "mock"))]
    artwork_rx: Option<std::sync::mpsc::Receiver<(String, egui::ColorImage)>>,
    #[cfg(not(feature = "mock"))]
    db: Option<crate::db::Database>,
    #[cfg(not(feature = "mock"))]
    update_check_rx:
        Option<std::sync::mpsc::Receiver<Result<Option<crate::updater::ReleaseInfo>, String>>>,
    #[cfg(not(feature = "mock"))]
    update_download_rx: Option<std::sync::mpsc::Receiver<Result<(PathBuf, bool), String>>>,
    #[cfg(not(feature = "mock"))]
    pending_update: Option<crate::updater::ReleaseInfo>,
    #[cfg(not(feature = "mock"))]
    downloaded_update_path: Option<PathBuf>,
    current_video_path: Option<String>,
    #[cfg_attr(feature = "mock", allow(dead_code))]
    pending_resume_seek: Option<f64>,
    resume_positions: std::collections::HashMap<String, u32>,
    last_resume_save_time: f64,
    hud_last_active_time: f64,
    last_pointer_pos: Option<egui::Pos2>,
}

impl FolioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cli: CliArgs) -> Self {
        typography::install_fonts(&cc.egui_ctx);

        #[cfg(feature = "mock")]
        let (library, video_player, music_player, screen_state) = (
            crate::model::mock::mock_library(),
            crate::model::mock::mock_video_player(),
            crate::model::mock::mock_music_player(),
            ScreenState::Ready,
        );

        #[cfg(not(feature = "mock"))]
        let (db, library, video_player, music_player, screen_state, scan_rx, artwork_rx) = {
            let db = match crate::db::Database::open(&crate::db::default_db_path()) {
                Ok(db) => {
                    crate::win_log::log("Database opened successfully");
                    Some(db)
                }
                Err(e) => {
                    crate::win_log::log(&format!("Database open failed: {e}"));
                    None
                }
            };
            let loaded = db.as_ref().and_then(|d| d.load_library().ok());
            let now_epoch = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let last_scan = db
                .as_ref()
                .map(|d| d.last_successful_scan_epoch())
                .unwrap_or(0);

            let (lib, needs_scan) = match loaded {
                Some(l) if !l.folders.is_empty() => {
                    let stale = now_epoch.saturating_sub(last_scan) > 86_400;
                    (l, stale)
                }
                _ => {
                    let mut folders = Vec::new();
                    for (path, kind) in [
                        (
                            "/Users/revanth/Downloads/videos",
                            crate::model::FolderKind::Video,
                        ),
                        (
                            "/Users/revanth/Documents/Music",
                            crate::model::FolderKind::Music,
                        ),
                    ] {
                        if std::path::Path::new(path).exists() {
                            folders.push(crate::model::FolderEntry {
                                path: path.to_owned(),
                                kind,
                                excluded: false,
                                item_count: 0,
                                last_scan: "Scanning...".to_owned(),
                                offline: false,
                            });
                        }
                    }
                    let has_folders = !folders.is_empty();
                    (
                        LibraryData {
                            folders,
                            films: Vec::new(),
                            shows: Vec::new(),
                            albums: Vec::new(),
                            tracks: Vec::new(),
                            playlists: Vec::new(),
                        },
                        has_folders,
                    )
                }
            };

            let scan_rx = if needs_scan {
                let (tx, rx) = std::sync::mpsc::channel();
                let scan_folders_input = lib.folders.clone();
                let stamps = db
                    .as_ref()
                    .and_then(|d| d.file_stamps().ok())
                    .unwrap_or_default();
                let ctx_clone = cc.egui_ctx.clone();
                std::thread::spawn(move || {
                    let mut f = scan_folders_input;
                    let cancel = std::sync::atomic::AtomicBool::new(false);
                    let res = crate::scanner::scan_folders_incremental(&mut f, &stamps, &cancel);
                    let _ = tx.send(res);
                    ctx_clone.request_repaint();
                });
                Some(rx)
            } else {
                None
            };

            let init_state =
                if !lib.films.is_empty() || !lib.shows.is_empty() || !lib.tracks.is_empty() {
                    ScreenState::Ready
                } else if lib.folders.is_empty() {
                    ScreenState::Empty
                } else {
                    ScreenState::Scanning
                };

            let mut mp = default_music_state();
            mp.queue_track_ids = lib.tracks.iter().map(|t| t.id).collect();
            let artwork_rx = if !needs_scan
                && (!lib.shows.is_empty() || !lib.films.is_empty() || !lib.albums.is_empty())
            {
                spawn_artwork_worker(&cc.egui_ctx, &lib, true)
            } else {
                None
            };

            (
                db,
                lib,
                default_video_state(),
                mp,
                init_state,
                scan_rx,
                artwork_rx,
            )
        };

        let screenshot_plan = cli.screenshot_dir.map(ScreenshotPlan::new);
        let proof_screenshot = cli.proof_screenshot.map(|out_path| ProofScreenshotPlan {
            out_path,
            wait_frames: 45,
            requested: false,
        });
        let sidebar_open = cc
            .storage
            .and_then(|s| eframe::get_value::<bool>(s, SIDEBAR_OPEN_KEY))
            .unwrap_or(true);
        let theme_mode = cc
            .storage
            .and_then(|s| eframe::get_value::<String>(s, THEME_MODE_KEY))
            .map(|slug| {
                if slug == "system" {
                    ThemeMode::FollowSystem
                } else {
                    ThemeId::ALL
                        .into_iter()
                        .find(|id| id.slug() == slug)
                        .map(ThemeMode::Fixed)
                        .unwrap_or_default()
                }
            })
            .unwrap_or_default();
        let mut video_player = video_player;
        let mut music_player = music_player;
        let mut settings = SettingsState::default();
        if let Some(sub_pos) = cc
            .storage
            .and_then(|s| eframe::get_value::<i32>(s, SUBTITLE_POS_KEY))
        {
            video_player.subtitle_pos = sub_pos.clamp(0, 100);
        }
        if let Some(vol) = cc
            .storage
            .and_then(|s| eframe::get_value::<f32>(s, VIDEO_VOLUME_KEY))
        {
            video_player.volume = vol.clamp(0.0, 1.0);
        }
        if let Some(vol) = cc
            .storage
            .and_then(|s| eframe::get_value::<f32>(s, MUSIC_VOLUME_KEY))
        {
            music_player.volume = vol.clamp(0.0, 1.0);
        }
        if let Some(muted) = cc
            .storage
            .and_then(|s| eframe::get_value::<bool>(s, MUTED_KEY))
        {
            video_player.muted = muted;
        }
        if let Some(dl_art) = cc
            .storage
            .and_then(|s| eframe::get_value::<bool>(s, DOWNLOAD_ARTWORK_KEY))
        {
            settings.download_artwork = dl_art;
        }
        let resume_positions: std::collections::HashMap<String, u32> = cc
            .storage
            .and_then(|s| eframe::get_value::<String>(s, RESUME_POSITIONS_KEY))
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();

        // Defer libmpv initialization until playback starts (unless a media file was passed on CLI)
        #[cfg(not(feature = "mock"))]
        let (mpv, mpv_error, active_screen, video_player) = if let Some(media) = &cli.media_file {
            match crate::player::mpv_gl::MpvGlPlayer::new(cc.egui_ctx.clone()) {
                Ok(player) => {
                    let mut vp = video_player;
                    let mut screen = Screen::Home;
                    let path_str = media.to_string_lossy();
                    if let Err(err) = player.load_file(&path_str) {
                        vp.last_action_note = Some(err);
                    } else {
                        vp.title = media
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Video".to_owned());
                        vp.subtitle = "libmpv OpenGL render callback • 4K HEVC MKV".to_owned();
                        vp.playing = true;
                        screen = Screen::VideoPlayer;
                    }
                    (Some(player), None, screen, vp)
                }
                Err(err) => (None, Some(err), Screen::Home, video_player),
            }
        } else {
            (None, None, Screen::Home, video_player)
        };

        #[cfg(not(feature = "mock"))]
        let audio_mpv: Option<crate::player::mpv_gl::MpvAudioPlayer> = None;

        #[cfg(feature = "mock")]
        let active_screen = Screen::Home;

        Self {
            theme_mode,
            sidebar_open,
            active_screen,
            detail: None,
            screen_state,
            library,
            video_player,
            music_player,
            grain: PaperGrain::default(),
            film_genre: "All".to_owned(),
            film_sort: FilmSort::Title,
            selected_season: 1,
            music_tab: MusicTab::Albums,
            new_playlist_name: String::new(),
            playlist_note: None,
            search_query: String::new(),
            settings,
            last_applied_theme: None,
            saved_window_size: None,
            #[cfg(target_os = "macos")]
            _mac_menu: Some(crate::ui::macos_menu::init_macos_menu()),
            screenshot_plan,
            proof_screenshot,
            #[cfg(not(feature = "mock"))]
            mpv,
            #[cfg(not(feature = "mock"))]
            audio_mpv,
            #[cfg(not(feature = "mock"))]
            mpv_error,
            #[cfg(not(feature = "mock"))]
            scan_rx,
            #[cfg(not(feature = "mock"))]
            artwork_rx,
            #[cfg(not(feature = "mock"))]
            db,
            #[cfg(not(feature = "mock"))]
            update_check_rx: None,
            #[cfg(not(feature = "mock"))]
            update_download_rx: None,
            #[cfg(not(feature = "mock"))]
            pending_update: None,
            #[cfg(not(feature = "mock"))]
            downloaded_update_path: None,
            current_video_path: None,
            pending_resume_seek: None,
            resume_positions,
            last_resume_save_time: 0.0,
            hud_last_active_time: 0.0,
            last_pointer_pos: None,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(Key::B) {
                self.sidebar_open = !self.sidebar_open;
            }
            if i.key_pressed(Key::Escape) {
                if self.detail.is_some() {
                    self.detail = None;
                } else if self.active_screen == Screen::VideoPlayer
                    || self.active_screen == Screen::MusicPlayer
                {
                    self.active_screen = Screen::Home;
                }
            }
            if i.key_pressed(Key::Space) {
                if self.active_screen == Screen::VideoPlayer {
                    self.video_player.playing = !self.video_player.playing;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_paused(!self.video_player.playing);
                    }
                } else {
                    self.music_player.playing = !self.music_player.playing;
                    #[cfg(not(feature = "mock"))]
                    if let Some(audio) = &self.audio_mpv {
                        audio.set_paused(!self.music_player.playing);
                    }
                }
            }

            let step_secs: i32 = if i.modifiers.shift { 30 } else { 10 };
            let mut seek_delta: i32 = 0;
            if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::L) {
                seek_delta = step_secs;
            } else if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::J) {
                seek_delta = -step_secs;
            }

            let digit_pct: Option<u32> = [
                (Key::Num0, 0),
                (Key::Num1, 10),
                (Key::Num2, 20),
                (Key::Num3, 30),
                (Key::Num4, 40),
                (Key::Num5, 50),
                (Key::Num6, 60),
                (Key::Num7, 70),
                (Key::Num8, 80),
                (Key::Num9, 90),
            ]
            .iter()
            .find_map(|&(k, pct)| i.key_pressed(k).then_some(pct));

            let jump_home = i.key_pressed(Key::Home);
            let jump_end = i.key_pressed(Key::End);

            if self.active_screen == Screen::VideoPlayer {
                let dur = self.video_player.duration_secs;
                let mut new_pos: Option<u32> = None;
                if seek_delta != 0 {
                    new_pos = Some(
                        (self.video_player.position_secs as i64 + i64::from(seek_delta))
                            .clamp(0, i64::from(dur)) as u32,
                    );
                } else if let Some(pct) = digit_pct {
                    new_pos = Some((u64::from(dur) * u64::from(pct) / 100) as u32);
                } else if jump_home {
                    new_pos = Some(0);
                } else if jump_end {
                    new_pos = Some(dur);
                }
                if let Some(pos) = new_pos {
                    self.video_player.position_secs = pos;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.seek_absolute(f64::from(pos));
                    }
                }

                if i.key_pressed(Key::OpenBracket) {
                    self.video_player.speed = (self.video_player.speed - 0.25).clamp(0.25, 4.0);
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_speed(f64::from(self.video_player.speed));
                    }
                } else if i.key_pressed(Key::CloseBracket) {
                    self.video_player.speed = (self.video_player.speed + 0.25).clamp(0.25, 4.0);
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_speed(f64::from(self.video_player.speed));
                    }
                }

                if i.key_pressed(Key::Period) {
                    self.video_player.playing = false;
                    self.video_player.frame_step_count += 1;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.frame_step();
                    }
                }
                if i.key_pressed(Key::R) {
                    self.video_player.subtitle_pos =
                        (self.video_player.subtitle_pos - 5).clamp(0, 100);
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_sub_pos(self.video_player.subtitle_pos);
                    }
                } else if i.key_pressed(Key::T) {
                    self.video_player.subtitle_pos =
                        (self.video_player.subtitle_pos + 5).clamp(0, 100);
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_sub_pos(self.video_player.subtitle_pos);
                    }
                }
            } else {
                let current_id = self
                    .music_player
                    .queue_track_ids
                    .get(self.music_player.current_index)
                    .copied();
                let dur = current_id
                    .and_then(|id| self.library.tracks.iter().find(|t| t.id == id))
                    .map(|t| t.duration_secs)
                    .unwrap_or(0);
                if dur > 0 {
                    let mut new_pos: Option<u32> = None;
                    if seek_delta != 0 {
                        new_pos = Some(
                            (self.music_player.position_secs as i64 + i64::from(seek_delta))
                                .clamp(0, i64::from(dur)) as u32,
                        );
                    } else if let Some(pct) = digit_pct {
                        new_pos = Some((u64::from(dur) * u64::from(pct) / 100) as u32);
                    } else if jump_home {
                        new_pos = Some(0);
                    } else if jump_end {
                        new_pos = Some(dur);
                    }
                    if let Some(pos) = new_pos {
                        self.music_player.position_secs = pos;
                        #[cfg(not(feature = "mock"))]
                        if let Some(audio) = &self.audio_mpv {
                            audio.seek_absolute(f64::from(pos));
                        }
                    }
                }
            }
            if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowDown) {
                let delta = if i.key_pressed(Key::ArrowUp) {
                    0.05
                } else {
                    -0.05
                };
                if self.active_screen == Screen::VideoPlayer {
                    self.video_player.volume = (self.video_player.volume + delta).clamp(0.0, 1.0);
                    if self.video_player.volume > 0.0 {
                        self.video_player.muted = false;
                    }
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_volume(f64::from(self.video_player.volume));
                        player.set_muted(self.video_player.muted);
                    }
                } else {
                    self.music_player.volume = (self.music_player.volume + delta).clamp(0.0, 1.0);
                    #[cfg(not(feature = "mock"))]
                    if let Some(audio) = &self.audio_mpv {
                        audio.set_volume(f64::from(self.music_player.volume));
                    }
                }
            }
            if i.key_pressed(Key::M) {
                self.video_player.muted = !self.video_player.muted;
                #[cfg(not(feature = "mock"))]
                if let Some(player) = &self.mpv {
                    player.set_muted(self.video_player.muted);
                }
            }
            if i.key_pressed(Key::F) {
                let is_fs = i.viewport().fullscreen.unwrap_or(false);
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!is_fs));
            }
        });
    }

    #[cfg(not(feature = "mock"))]
    fn ensure_mpv(&mut self, ctx: &egui::Context) -> Option<&crate::player::mpv_gl::MpvGlPlayer> {
        if self.mpv.is_none() && self.mpv_error.is_none() {
            match crate::player::mpv_gl::MpvGlPlayer::new(ctx.clone()) {
                Ok(p) => {
                    p.set_sub_pos(self.video_player.subtitle_pos);
                    p.set_volume(f64::from(self.video_player.volume));
                    p.set_muted(self.video_player.muted);
                    crate::win_log::log("MpvGlPlayer initialized");
                    self.mpv = Some(p);
                }
                Err(e) => {
                    crate::win_log::log(&format!("MpvGlPlayer init error: {e}"));
                    self.mpv_error = Some(e);
                }
            }
        }
        self.mpv.as_ref()
    }

    #[cfg(not(feature = "mock"))]
    fn ensure_audio_mpv(&mut self) -> Option<&crate::player::mpv_gl::MpvAudioPlayer> {
        if self.audio_mpv.is_none() {
            match crate::player::mpv_gl::MpvAudioPlayer::new() {
                Ok(a) => {
                    a.set_volume(f64::from(self.music_player.volume));
                    crate::win_log::log("MpvAudioPlayer initialized");
                    self.audio_mpv = Some(a);
                }
                Err(e) => {
                    crate::win_log::log(&format!("MpvAudioPlayer init error: {e}"));
                }
            }
        }
        self.audio_mpv.as_ref()
    }

    fn save_current_video_resume(&mut self) {
        let Some(path) = self.current_video_path.clone() else {
            return;
        };
        let pos = self.video_player.position_secs;
        let dur = self.video_player.duration_secs;
        #[cfg(not(feature = "mock"))]
        let progress = if dur > 0 {
            Some((pos as f32 / dur as f32).clamp(0.0, 1.0))
        } else {
            None
        };
        if dur > 0 && pos as f32 / dur as f32 >= 0.97 {
            self.resume_positions.remove(&path);
            #[cfg(not(feature = "mock"))]
            if let Some(db) = &self.db {
                let _ = db.set_progress(&path, None);
            }
        } else if pos >= 5 {
            self.resume_positions.insert(path.clone(), pos);
            #[cfg(not(feature = "mock"))]
            if let Some(db) = &self.db {
                let _ = db.set_progress(&path, progress);
            }
        }
    }

    fn queue_resume_for_video(&mut self, path: &str, fallback_secs: u32) {
        self.current_video_path = Some(path.to_owned());
        let saved = self
            .resume_positions
            .get(path)
            .copied()
            .unwrap_or(fallback_secs);
        if saved >= 5 {
            self.video_player.position_secs = saved;
            self.pending_resume_seek = Some(f64::from(saved));
            self.video_player.last_action_note = Some(format!(
                "Resumed from {} — click ↺ Restart to start over.",
                crate::model::format_duration_secs(saved)
            ));
        } else {
            self.video_player.position_secs = 0;
            self.pending_resume_seek = None;
            self.video_player.last_action_note = None;
        }
    }

    fn process_actions(&mut self, ctx: &egui::Context, actions: Vec<UiAction>) {
        for action in actions {
            match action {
                UiAction::Navigate(screen) => {
                    if self.music_player.mini_player && screen != Screen::MusicPlayer {
                        self.music_player.mini_player = false;
                        let restore = self
                            .saved_window_size
                            .take()
                            .unwrap_or_else(|| egui::vec2(1240.0, 800.0));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(restore));
                    }
                    self.active_screen = screen;
                    self.detail = None;
                }
                UiAction::ToggleMusicMiniWindow => {
                    self.music_player.mini_player = !self.music_player.mini_player;
                    if self.music_player.mini_player {
                        if self.saved_window_size.is_none() {
                            self.saved_window_size =
                                ctx.input(|i| i.viewport().inner_rect.map(|r| r.size()));
                        }
                        self.active_screen = Screen::MusicPlayer;
                        self.detail = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                            420.0, 260.0,
                        )));
                    } else {
                        let restore = self
                            .saved_window_size
                            .take()
                            .unwrap_or_else(|| egui::vec2(1240.0, 800.0));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(restore));
                    }
                }
                UiAction::OpenDetail(target) => {
                    self.detail = Some(target);
                    self.selected_season = 1;
                }
                UiAction::CloseDetail => {
                    self.detail = None;
                }
                UiAction::PlayFilm(id) => {
                    if let Some(film) = self.library.films.iter().find(|f| f.id == id).cloned() {
                        self.save_current_video_resume();
                        self.video_player.title = film.title.clone();
                        self.video_player.subtitle =
                            format!("{} • {} • {}", film.director, film.year, film.resolution);
                        self.video_player.duration_secs = u32::from(film.duration_mins) * 60;
                        let fallback = film
                            .progress
                            .map(|p| (p * self.video_player.duration_secs as f32) as u32)
                            .unwrap_or(0);
                        self.queue_resume_for_video(&film.file_path, fallback);
                        self.video_player.playing = true;
                        self.video_player.show_controls = true;
                        self.hud_last_active_time = ctx.input(|i| i.time);
                        self.active_screen = Screen::VideoPlayer;
                        self.detail = None;
                        #[cfg(not(feature = "mock"))]
                        if !film.file_path.is_empty()
                            && let Some(player) = self.ensure_mpv(ctx)
                        {
                            let _ = player.load_file(&film.file_path);
                        }
                    }
                }
                UiAction::PlayEpisode {
                    show_id,
                    episode_id,
                } => {
                    let found = self
                        .library
                        .shows
                        .iter()
                        .find(|s| s.id == show_id)
                        .and_then(|show| {
                            show.seasons.iter().find_map(|season| {
                                season
                                    .episodes
                                    .iter()
                                    .find(|e| e.id == episode_id)
                                    .map(|ep| (show.title.clone(), show.genre.clone(), ep.clone()))
                            })
                        });
                    if let Some((show_title, show_genre, ep)) = found {
                        self.save_current_video_resume();
                        self.video_player.title = format!(
                            "{show_title} — S{:02}E{:02} {}",
                            ep.season_num, ep.episode_num, ep.title
                        );
                        self.video_player.subtitle =
                            format!("{show_genre} • {} min", ep.duration_mins);
                        self.video_player.duration_secs = u32::from(ep.duration_mins) * 60;
                        self.queue_resume_for_video(&ep.file_path, 0);
                        self.video_player.playing = true;
                        self.video_player.show_controls = true;
                        self.hud_last_active_time = ctx.input(|i| i.time);
                        self.active_screen = Screen::VideoPlayer;
                        self.detail = None;
                        #[cfg(not(feature = "mock"))]
                        if !ep.file_path.is_empty()
                            && let Some(player) = self.ensure_mpv(ctx)
                        {
                            let _ = player.load_file(&ep.file_path);
                        }
                    }
                }
                UiAction::PlayTrack(track_id) => {
                    if let Some(idx) = self
                        .music_player
                        .queue_track_ids
                        .iter()
                        .position(|id| *id == track_id)
                    {
                        self.music_player.current_index = idx;
                    } else {
                        self.music_player.queue_track_ids.insert(0, track_id);
                        self.music_player.current_index = 0;
                    }
                    self.music_player.position_secs = 0;
                    self.music_player.playing = true;
                    #[cfg(not(feature = "mock"))]
                    if let Some(path) = self
                        .library
                        .tracks
                        .iter()
                        .find(|t| t.id == track_id)
                        .map(|t| t.file_path.clone())
                        .filter(|p| !p.is_empty())
                        && let Some(audio) = self.ensure_audio_mpv()
                    {
                        let _ = audio.load_file(&path);
                        audio.set_paused(false);
                    }
                }
                UiAction::ToggleLikeFilm(id) => {
                    if let Some(f) = self.library.films.iter_mut().find(|f| f.id == id) {
                        f.liked = !f.liked;
                        #[cfg(not(feature = "mock"))]
                        if let Some(db) = &self.db {
                            let _ = db.set_liked(&f.file_path, f.liked);
                        }
                    }
                }
                UiAction::ToggleLikeShow(id) => {
                    if let Some(s) = self.library.shows.iter_mut().find(|s| s.id == id) {
                        s.liked = !s.liked;
                    }
                }
                UiAction::ToggleLikeAlbum(id) => {
                    if let Some(a) = self.library.albums.iter_mut().find(|a| a.id == id) {
                        a.liked = !a.liked;
                    }
                }
                UiAction::ToggleLikeTrack(id) => {
                    if let Some(tr) = self.library.tracks.iter_mut().find(|tr| tr.id == id) {
                        tr.liked = !tr.liked;
                        #[cfg(not(feature = "mock"))]
                        if let Some(db) = &self.db {
                            let _ = db.set_liked(&tr.file_path, tr.liked);
                        }
                    }
                }
                UiAction::ToggleEpisodeWatched {
                    show_id,
                    episode_id,
                } => {
                    if let Some(show) = self.library.shows.iter_mut().find(|s| s.id == show_id) {
                        for season in &mut show.seasons {
                            if let Some(ep) =
                                season.episodes.iter_mut().find(|e| e.id == episode_id)
                            {
                                ep.watched = !ep.watched;
                                #[cfg(not(feature = "mock"))]
                                if let Some(db) = &self.db {
                                    let _ = db.set_watched(&ep.file_path, ep.watched);
                                }
                            }
                        }
                    }
                }
                UiAction::ToggleSidebar => {
                    self.sidebar_open = !self.sidebar_open;
                }
                UiAction::OpenMediaFile(path) => {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let is_audio = matches!(
                        ext.as_str(),
                        "mp3" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wav" | "aiff"
                    );
                    let path_str = path.to_string_lossy();
                    if is_audio {
                        #[cfg(not(feature = "mock"))]
                        if let Some(audio) = self.ensure_audio_mpv() {
                            let _ = audio.load_file(&path_str);
                            audio.set_paused(false);
                        }
                        self.music_player.playing = true;
                        self.active_screen = Screen::MusicPlayer;
                    } else {
                        self.save_current_video_resume();
                        self.queue_resume_for_video(&path_str, 0);
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = self.ensure_mpv(ctx) {
                            let _ = player.load_file(&path_str);
                        }
                        self.video_player.title = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Video".to_owned());
                        self.video_player.playing = true;
                        self.video_player.show_controls = true;
                        self.hud_last_active_time = ctx.input(|i| i.time);
                        self.active_screen = Screen::VideoPlayer;
                    }
                    let _ = &path_str;
                }
                UiAction::AddExternalSubtitle(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "External Sub".to_owned());
                    self.video_player.subtitle_tracks.push(name);
                    self.video_player.subtitle_track = self.video_player.subtitle_tracks.len() - 1;
                }
                UiAction::TogglePlayPause => {
                    if self.active_screen == Screen::VideoPlayer {
                        self.video_player.playing = !self.video_player.playing;
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = &self.mpv {
                            player.set_paused(!self.video_player.playing);
                        }
                    } else {
                        self.music_player.playing = !self.music_player.playing;
                        #[cfg(not(feature = "mock"))]
                        if let Some(audio) = &self.audio_mpv {
                            audio.set_paused(!self.music_player.playing);
                        }
                    }
                }
                UiAction::SeekRelative(delta) => {
                    if self.active_screen == Screen::VideoPlayer {
                        let pos = (self.video_player.position_secs as i64 + i64::from(delta))
                            .clamp(0, i64::from(self.video_player.duration_secs))
                            as u32;
                        self.video_player.position_secs = pos;
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = &self.mpv {
                            player.seek_absolute(f64::from(pos));
                        }
                    }
                }
                UiAction::SetVideoSpeed(s) => {
                    self.video_player.speed = s;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_speed(f64::from(s));
                    }
                }
                UiAction::FrameStep => {
                    self.video_player.playing = false;
                    self.video_player.frame_step_count += 1;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.frame_step();
                    }
                }
                UiAction::SetMuted(muted) => {
                    self.video_player.muted = muted;
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_muted(muted);
                    }
                }
                UiAction::AdjustSubtitlePos(delta) => {
                    if delta == 0 {
                        self.video_player.subtitle_pos = 95;
                    } else {
                        self.video_player.subtitle_pos =
                            (self.video_player.subtitle_pos + delta).clamp(0, 100);
                    }
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.set_sub_pos(self.video_player.subtitle_pos);
                    }
                }
                UiAction::RestartVideo => {
                    self.video_player.position_secs = 0;
                    self.video_player.playing = true;
                    self.pending_resume_seek = None;
                    if let Some(path) = self.current_video_path.clone() {
                        self.resume_positions.remove(&path);
                        #[cfg(not(feature = "mock"))]
                        if let Some(db) = &self.db {
                            let _ = db.set_progress(&path, None);
                        }
                    }
                    #[cfg(not(feature = "mock"))]
                    if let Some(player) = &self.mpv {
                        player.seek_absolute(0.0);
                        player.set_paused(false);
                    }
                    self.video_player.last_action_note =
                        Some("Restarted from the beginning.".to_owned());
                }
                UiAction::ScanNow => {
                    self.start_library_scan(ctx);
                }
                UiAction::OpenFolder(path) => {
                    let path_str = path.to_string_lossy().into_owned();
                    if !self.library.folders.iter().any(|f| f.path == path_str) {
                        self.library.folders.push(crate::model::FolderEntry {
                            path: path_str,
                            kind: crate::model::FolderKind::Mixed,
                            excluded: false,
                            item_count: 0,
                            last_scan: "Scanning...".to_owned(),
                            offline: false,
                        });
                    }
                    self.start_library_scan(ctx);
                }
                UiAction::OpenPlaylistFile(path) => match std::fs::read_to_string(&path) {
                    Ok(content) => {
                        let items = crate::ui::playlists::parse_m3u(&content);
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Imported Playlist")
                            .to_owned();
                        let next_id = self
                            .library
                            .playlists
                            .iter()
                            .map(|p| p.id)
                            .max()
                            .unwrap_or(400)
                            + 1;
                        let count = items.len();
                        self.library.playlists.push(crate::model::Playlist {
                            id: next_id,
                            name: name.clone(),
                            description: format!("Opened from {}", path.display()),
                            cover_color: self.theme_mode.resolve(ctx).accent,
                            items,
                        });
                        self.playlist_note = Some(format!("Opened '{name}' ({count} items)."));
                        self.active_screen = Screen::Playlists;
                        self.detail = Some(DetailTarget::Playlist(next_id));
                    }
                    Err(e) => {
                        self.playlist_note = Some(format!("Failed to open playlist: {e}"));
                        self.active_screen = Screen::Playlists;
                    }
                },
                UiAction::SavePlaylistDialog => {
                    let target = match self.detail {
                        Some(DetailTarget::Playlist(id)) => {
                            self.library.playlists.iter().find(|p| p.id == id)
                        }
                        _ => self.library.playlists.first(),
                    };
                    if let Some(pl) = target {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name(format!("{}.m3u8", pl.name))
                            .add_filter("M3U Playlist", &["m3u8", "m3u"])
                            .save_file()
                        {
                            match std::fs::write(&path, crate::ui::playlists::format_m3u(pl)) {
                                Ok(()) => {
                                    self.playlist_note =
                                        Some(format!("Saved playlist to '{}'.", path.display()));
                                }
                                Err(e) => {
                                    self.playlist_note =
                                        Some(format!("Failed to save playlist: {e}"));
                                }
                            }
                            self.active_screen = Screen::Playlists;
                        }
                    } else {
                        self.playlist_note = Some(
                            "No playlist available to save. Create one in Playlists first."
                                .to_owned(),
                        );
                        self.active_screen = Screen::Playlists;
                    }
                }
                UiAction::CheckForUpdates => {
                    #[cfg(not(feature = "mock"))]
                    {
                        self.settings.update_status = crate::ui::settings::UpdateStatus::Checking;
                        self.pending_update = None;
                        self.downloaded_update_path = None;
                        let (tx, rx) = std::sync::mpsc::channel();
                        let ctx_clone = ctx.clone();
                        std::thread::spawn(move || {
                            let res = crate::updater::check_for_updates();
                            let _ = tx.send(res);
                            ctx_clone.request_repaint();
                        });
                        self.update_check_rx = Some(rx);
                    }
                    #[cfg(feature = "mock")]
                    {
                        self.settings.update_status = crate::ui::settings::UpdateStatus::UpToDate {
                            checked_version: env!("CARGO_PKG_VERSION").to_owned(),
                        };
                    }
                }
                UiAction::DownloadUpdate =>
                {
                    #[cfg(not(feature = "mock"))]
                    if let Some(info) = self.pending_update.clone() {
                        self.settings.update_status =
                            crate::ui::settings::UpdateStatus::Downloading {
                                version: info.version.clone(),
                                asset_name: info.asset_name.clone().unwrap_or_default(),
                            };
                        let (tx, rx) = std::sync::mpsc::channel();
                        let ctx_clone = ctx.clone();
                        std::thread::spawn(move || {
                            let res = crate::updater::download_update(&info);
                            let _ = tx.send(res);
                            ctx_clone.request_repaint();
                        });
                        self.update_download_rx = Some(rx);
                    }
                }
                UiAction::InstallUpdate =>
                {
                    #[cfg(not(feature = "mock"))]
                    if let Some(path) = self.downloaded_update_path.clone() {
                        match crate::updater::launch_installer(&path) {
                            Ok(()) => {
                                #[cfg(target_os = "windows")]
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            Err(e) => {
                                self.settings.update_status =
                                    crate::ui::settings::UpdateStatus::Error(e);
                            }
                        }
                    }
                }
                UiAction::OpenUrl(url) => {
                    #[cfg(not(feature = "mock"))]
                    crate::updater::open_url(&url);
                    #[cfg(feature = "mock")]
                    let _ = url;
                }
            }
        }
    }

    fn step_screenshots(&mut self, ctx: &egui::Context) {
        let Some(plan) = self.screenshot_plan.as_mut() else {
            return;
        };
        if plan.index >= plan.steps.len() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let step = plan.steps[plan.index].clone();
        self.theme_mode = ThemeMode::Fixed(step.theme);
        self.active_screen = step.screen;
        self.sidebar_open = step.sidebar_open;
        self.detail = None;

        if plan.wait_frames > 0 {
            plan.wait_frames -= 1;
            ctx.request_repaint();
            return;
        }

        if !plan.requested {
            plan.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            ctx.request_repaint();
            return;
        }

        let captured = ctx.input(|i| {
            i.events.iter().find_map(|ev| {
                if let egui::Event::Screenshot { image, .. } = ev {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });

        if let Some(img) = captured {
            let _ = std::fs::create_dir_all(&plan.dir);
            let out_path = plan.dir.join(&step.filename);
            let rgba: Vec<u8> = img
                .pixels
                .iter()
                .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                .collect();
            let _ = image::save_buffer(
                &out_path,
                &rgba,
                img.width() as u32,
                img.height() as u32,
                image::ColorType::Rgba8,
            );
            plan.index += 1;
            plan.wait_frames = 2;
            plan.requested = false;
            ctx.request_repaint();
        }
    }

    fn step_proof_screenshot(&mut self, ctx: &egui::Context) {
        let Some(plan) = self.proof_screenshot.as_mut() else {
            return;
        };
        #[cfg(not(feature = "mock"))]
        if self.scan_rx.is_some() {
            ctx.request_repaint();
            return;
        }
        if plan.wait_frames > 0 {
            plan.wait_frames -= 1;
            ctx.request_repaint();
            return;
        }
        if !plan.requested {
            plan.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            ctx.request_repaint();
            return;
        }
        let captured = ctx.input(|i| {
            i.events.iter().find_map(|ev| {
                if let egui::Event::Screenshot { image, .. } = ev {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(img) = captured {
            if let Some(parent) = plan.out_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let rgba: Vec<u8> = img
                .pixels
                .iter()
                .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                .collect();
            let _ = image::save_buffer(
                &plan.out_path,
                &rgba,
                img.width() as u32,
                img.height() as u32,
                image::ColorType::Rgba8,
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn start_library_scan(&mut self, ctx: &egui::Context) {
        #[cfg(not(feature = "mock"))]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            let scan_folders_input = self.library.folders.clone();
            let stamps = self
                .db
                .as_ref()
                .and_then(|d| d.file_stamps().ok())
                .unwrap_or_default();
            let ctx_clone = ctx.clone();
            std::thread::spawn(move || {
                let mut f = scan_folders_input;
                let cancel = std::sync::atomic::AtomicBool::new(false);
                let res = crate::scanner::scan_folders_incremental(&mut f, &stamps, &cancel);
                let _ = tx.send(res);
                ctx_clone.request_repaint();
            });
            self.scan_rx = Some(rx);
            self.screen_state = ScreenState::Scanning;
        }
        #[cfg(feature = "mock")]
        let _ = ctx;
    }
}

impl eframe::App for FolioApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_current_video_resume();
        eframe::set_value(storage, SIDEBAR_OPEN_KEY, &self.sidebar_open);
        let theme_slug = match self.theme_mode {
            ThemeMode::FollowSystem => "system".to_owned(),
            ThemeMode::Fixed(id) => id.slug().to_owned(),
        };
        eframe::set_value(storage, THEME_MODE_KEY, &theme_slug);
        eframe::set_value(storage, SUBTITLE_POS_KEY, &self.video_player.subtitle_pos);
        eframe::set_value(storage, VIDEO_VOLUME_KEY, &self.video_player.volume);
        eframe::set_value(storage, MUSIC_VOLUME_KEY, &self.music_player.volume);
        eframe::set_value(storage, MUTED_KEY, &self.video_player.muted);
        eframe::set_value(
            storage,
            DOWNLOAD_ARTWORK_KEY,
            &self.settings.download_artwork,
        );
        if let Ok(json) = serde_json::to_string(&self.resume_positions) {
            eframe::set_value(storage, RESUME_POSITIONS_KEY, &json);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.step_screenshots(ctx);
        self.step_proof_screenshot(ctx);

        // Handle drag-and-drop media files
        #[cfg(not(feature = "mock"))]
        {
            let dropped: Vec<PathBuf> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            });
            if let Some(path) = dropped.first() {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let is_audio = matches!(
                    ext.as_str(),
                    "mp3" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wav" | "aiff"
                );
                let path_str = path.to_string_lossy();
                if is_audio {
                    if let Some(audio) = self.ensure_audio_mpv() {
                        let _ = audio.load_file(&path_str);
                        audio.set_paused(false);
                        self.music_player.playing = true;
                        self.active_screen = Screen::MusicPlayer;
                    }
                } else {
                    self.save_current_video_resume();
                    self.queue_resume_for_video(&path_str, 0);
                    if let Some(player) = self.ensure_mpv(ctx) {
                        let _ = player.load_file(&path_str);
                        self.video_player.title = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "Video".to_owned());
                        self.video_player.playing = true;
                        self.video_player.show_controls = true;
                        self.hud_last_active_time = ctx.input(|i| i.time);
                        self.active_screen = Screen::VideoPlayer;
                    }
                }
            }
        }

        // Sync live music playback position from audio_mpv
        #[cfg(not(feature = "mock"))]
        if self.music_player.playing
            && let Some(audio) = &self.audio_mpv
        {
            let (pos, _) = audio.position_and_duration();
            self.music_player.position_secs = pos.round() as u32;
        }

        // Video player: apply pending resume seek, periodically persist resume position, and auto-hide HUD
        if self.active_screen == Screen::VideoPlayer {
            let now = ctx.input(|i| i.time);
            #[cfg(not(feature = "mock"))]
            if let Some(target_secs) = self.pending_resume_seek
                && let Some(player) = &self.mpv
            {
                let (_, dur) = player.position_and_duration();
                if dur > 0.0 {
                    if target_secs < dur * 0.97 {
                        player.seek_absolute(target_secs);
                    }
                    self.pending_resume_seek = None;
                }
            }
            if self.video_player.playing && now - self.last_resume_save_time >= 2.0 {
                self.save_current_video_resume();
                self.last_resume_save_time = now;
            }
            let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
            let interacted =
                ctx.input(|i| i.pointer.any_click() || i.smooth_scroll_delta.length_sq() > 0.25);
            let moved = pointer_pos != self.last_pointer_pos && pointer_pos.is_some();
            if moved || interacted {
                self.last_pointer_pos = pointer_pos;
                self.hud_last_active_time = now;
                self.video_player.show_controls = true;
            } else if self.video_player.playing
                && self.video_player.show_controls
                && !ctx.memory(|m| m.any_popup_open())
                && now - self.hud_last_active_time > 2.5
            {
                self.video_player.show_controls = false;
            } else if self.video_player.playing && self.video_player.show_controls {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            }
        }

        #[cfg(not(feature = "mock"))]
        if let Some(rx) = &self.scan_rx {
            match rx.try_recv() {
                Ok(Some((data, new_stamps))) => {
                    if let Some(db) = &mut self.db {
                        let _ = db.sync_scanned_library(&data, &new_stamps);
                        let now_epoch = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        let _ = db.set_last_successful_scan_epoch(now_epoch);
                        self.library = db.load_library().unwrap_or(data);
                    } else {
                        self.library = data;
                    }
                    self.music_player.queue_track_ids =
                        self.library.tracks.iter().map(|t| t.id).collect();
                    self.screen_state = if self.library.films.is_empty()
                        && self.library.shows.is_empty()
                        && self.library.tracks.is_empty()
                    {
                        ScreenState::Empty
                    } else {
                        ScreenState::Ready
                    };
                    self.settings.last_scan_note = format!(
                        "Scanned {} films, {} shows, {} tracks.",
                        self.library.films.len(),
                        self.library.shows.len(),
                        self.library.tracks.len()
                    );
                    self.scan_rx = None;

                    // Load any cached thumbnails immediately and fetch/extract missing ones in background
                    self.artwork_rx =
                        spawn_artwork_worker(ctx, &self.library, self.settings.download_artwork);
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.scan_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                }
            }
        }

        #[cfg(not(feature = "mock"))]
        if let Some(rx) = &self.artwork_rx {
            let mut disconnected = false;
            loop {
                match rx.try_recv() {
                    Ok((title, color_img)) => {
                        crate::artwork::register_color_image(ctx, &title, color_img);
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
            if disconnected {
                self.artwork_rx = None;
            }
        }

        #[cfg(not(feature = "mock"))]
        if let Some(rx) = &self.update_check_rx
            && let Ok(res) = rx.try_recv()
        {
            self.update_check_rx = None;
            match res {
                Ok(None) => {
                    self.settings.update_status = crate::ui::settings::UpdateStatus::UpToDate {
                        checked_version: crate::updater::CURRENT_VERSION.to_owned(),
                    };
                }
                Ok(Some(info)) => {
                    self.settings.update_status = crate::ui::settings::UpdateStatus::Available {
                        version: info.version.clone(),
                        tag: info.tag.clone(),
                        html_url: info.html_url.clone(),
                        notes: info.notes.clone(),
                        asset_name: info.asset_name.clone(),
                        asset_size_mb: (info.asset_size_bytes as f32) / (1024.0 * 1024.0),
                    };
                    self.pending_update = Some(info);
                }
                Err(e) => {
                    self.settings.update_status = crate::ui::settings::UpdateStatus::Error(e);
                }
            }
        }

        #[cfg(not(feature = "mock"))]
        if let Some(rx) = &self.update_download_rx
            && let Ok(res) = rx.try_recv()
        {
            self.update_download_rx = None;
            match res {
                Ok((path, checksum_ok)) => {
                    let version = self
                        .pending_update
                        .as_ref()
                        .map(|i| i.version.clone())
                        .unwrap_or_default();
                    self.settings.update_status =
                        crate::ui::settings::UpdateStatus::ReadyToInstall {
                            version,
                            path: path.to_string_lossy().into_owned(),
                            checksum_ok,
                        };
                    self.downloaded_update_path = Some(path);
                }
                Err(e) => {
                    self.settings.update_status = crate::ui::settings::UpdateStatus::Error(e);
                }
            }
        }

        let tokens = self.theme_mode.resolve(ctx);
        let is_video_player = self.active_screen == Screen::VideoPlayer;
        if self.last_applied_theme != Some((tokens.id, is_video_player)) {
            if is_video_player {
                let mut visuals = egui::Visuals::dark();
                visuals.override_text_color = Some(egui::Color32::from_rgb(240, 238, 234));
                visuals.window_fill = egui::Color32::from_rgb(24, 26, 32);
                visuals.window_stroke = Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 32),
                );
                visuals.widgets.inactive.bg_fill =
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20);
                visuals.widgets.inactive.weak_bg_fill =
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20);
                visuals.widgets.inactive.bg_stroke = Stroke::NONE;
                visuals.widgets.hovered.bg_fill =
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 38);
                visuals.widgets.hovered.weak_bg_fill =
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 38);
                visuals.widgets.hovered.bg_stroke = Stroke::NONE;
                visuals.selection.bg_fill = tokens.accent;
                visuals.selection.stroke = Stroke::new(1.0_f32, tokens.on_accent);
                ctx.set_visuals(visuals);
            } else {
                theme::apply_to_egui(ctx, &tokens);
            }
            self.last_applied_theme = Some((tokens.id, is_video_player));
        }

        self.handle_shortcuts(ctx);
        let mut actions = Vec::new();
        #[cfg(target_os = "macos")]
        crate::ui::macos_menu::poll_macos_menu_events(
            ctx,
            &mut self.theme_mode,
            &mut self.video_player,
            &mut actions,
        );
        let is_mini_music =
            self.active_screen == Screen::MusicPlayer && self.music_player.mini_player;
        let show_music_bar =
            !is_video_player && !is_mini_music && self.active_screen != Screen::MusicPlayer;

        // VLC-style in-window menu bar on Windows/Linux (macOS uses native global NSMenu)
        #[cfg(not(target_os = "macos"))]
        if !is_video_player && !is_mini_music {
            egui::TopBottomPanel::top("folio_top_menu_bar")
                .exact_height(28.0)
                .frame(
                    egui::Frame::NONE
                        .fill(tokens.surface)
                        .stroke(Stroke::new(1.0_f32, tokens.rule))
                        .inner_margin(Margin::symmetric(10, 4)),
                )
                .show(ctx, |ui| {
                    crate::ui::menubar::render_menu_bar(
                        ui,
                        &tokens,
                        &mut self.theme_mode,
                        &mut self.video_player,
                        &mut self.music_player,
                        &mut actions,
                    );
                });
        }

        // Left sidebar (hidden during full-bleed video playback, mini music window, or when collapsed)
        if !is_video_player && !is_mini_music && self.sidebar_open {
            egui::SidePanel::left("folio_sidebar")
                .exact_width(214.0)
                .resizable(false)
                .frame(
                    egui::Frame::NONE
                        .fill(tokens.surface)
                        .stroke(Stroke::new(1.0_f32, tokens.rule))
                        .inner_margin(Margin::symmetric(12, 8)),
                )
                .show(ctx, |ui| {
                    crate::ui::sidebar::render_sidebar(
                        ui,
                        &tokens,
                        self.active_screen,
                        &mut self.theme_mode,
                        &mut actions,
                    );
                });
        }

        // Persistent bottom music bar
        if show_music_bar && self.screen_state == ScreenState::Ready {
            egui::TopBottomPanel::bottom("folio_music_bar")
                .exact_height(66.0)
                .frame(
                    egui::Frame::NONE
                        .fill(tokens.surface)
                        .stroke(Stroke::new(1.0_f32, tokens.rule))
                        .inner_margin(Margin::symmetric(16, 10)),
                )
                .show(ctx, |ui| {
                    crate::ui::music_player::render_bottom_music_bar(
                        ui,
                        &tokens,
                        &self.library,
                        &mut self.music_player,
                        &mut actions,
                    );
                });
        }

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(tokens.bg)
                    .inner_margin(if is_video_player {
                        Margin::ZERO
                    } else if is_mini_music {
                        Margin::symmetric(14, 12)
                    } else {
                        Margin::symmetric(28, 22)
                    }),
            )
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();
                if !is_video_player {
                    self.grain.paint(ui, panel_rect, &tokens);
                }

                if is_video_player {
                    crate::ui::video_player::render_video_player(
                        ui,
                        &tokens,
                        &mut self.video_player,
                        #[cfg(not(feature = "mock"))]
                        self.mpv.as_ref(),
                        #[cfg(not(feature = "mock"))]
                        self.mpv_error.as_deref(),
                        &mut actions,
                    );
                    return;
                }

                if is_mini_music {
                    crate::ui::music_player::render_music_mini_window(
                        ui,
                        &tokens,
                        &self.library,
                        &mut self.music_player,
                        #[cfg(not(feature = "mock"))]
                        self.audio_mpv.as_ref(),
                        &mut actions,
                    );
                    return;
                }

                if !self.sidebar_open {
                    ui.horizontal(|ui| {
                        let reopen_btn = egui::Button::new(
                            egui::RichText::new("»  Show Sidebar")
                                .font(crate::design::typography::body(12.5))
                                .color(tokens.text),
                        )
                        .fill(tokens.card)
                        .stroke(Stroke::new(1.0_f32, tokens.rule))
                        .corner_radius(CornerRadius::same(8));
                        if ui
                            .add(reopen_btn)
                            .on_hover_text("Show sidebar (Cmd+B / Ctrl+B)")
                            .clicked()
                        {
                            actions.push(UiAction::ToggleSidebar);
                        }
                    });
                    ui.add_space(10.0);
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(target) = self.detail {
                            match target {
                                DetailTarget::Film(id) => {
                                    if let Some(film) =
                                        self.library.films.iter().find(|f| f.id == id)
                                    {
                                        crate::ui::films::render_film_detail(
                                            ui,
                                            &tokens,
                                            film,
                                            &mut actions,
                                        );
                                    }
                                }
                                DetailTarget::Show(id) => {
                                    if let Some(show) =
                                        self.library.shows.iter().find(|s| s.id == id)
                                    {
                                        crate::ui::shows::render_show_detail(
                                            ui,
                                            &tokens,
                                            show,
                                            &mut self.selected_season,
                                            &mut actions,
                                        );
                                    }
                                }
                                DetailTarget::Album(id) => {
                                    if let Some(album) =
                                        self.library.albums.iter().find(|a| a.id == id)
                                    {
                                        crate::ui::music::render_album_detail(
                                            ui,
                                            &tokens,
                                            &self.library,
                                            album,
                                            &mut actions,
                                        );
                                    }
                                }
                                DetailTarget::Playlist(id) => {
                                    if let Some(pl) =
                                        self.library.playlists.iter_mut().find(|p| p.id == id)
                                    {
                                        crate::ui::playlists::render_playlist_detail(
                                            ui,
                                            &tokens,
                                            pl,
                                            &mut self.playlist_note,
                                            &mut actions,
                                        );
                                    }
                                }
                            }
                            return;
                        }

                        match self.active_screen {
                            Screen::Home => crate::ui::home::render_home(
                                ui,
                                &tokens,
                                &self.library,
                                self.screen_state,
                                &mut actions,
                            ),
                            Screen::Films => crate::ui::films::render_films(
                                ui,
                                &tokens,
                                &self.library,
                                self.screen_state,
                                &mut self.film_genre,
                                &mut self.film_sort,
                                &mut actions,
                            ),
                            Screen::Shows => crate::ui::shows::render_shows(
                                ui,
                                &tokens,
                                &self.library,
                                self.screen_state,
                                &mut actions,
                            ),
                            Screen::Music => crate::ui::music::render_music(
                                ui,
                                &tokens,
                                &self.library,
                                self.screen_state,
                                &mut self.music_tab,
                                &mut actions,
                            ),
                            Screen::Playlists => crate::ui::playlists::render_playlists(
                                ui,
                                &tokens,
                                &mut self.library,
                                self.screen_state,
                                &mut self.new_playlist_name,
                                &mut self.playlist_note,
                                &mut actions,
                            ),
                            Screen::Liked => crate::ui::liked::render_liked(
                                ui,
                                &tokens,
                                &self.library,
                                self.screen_state,
                                &mut actions,
                            ),
                            Screen::Search => {
                                #[cfg(not(feature = "mock"))]
                                let fts_set: Option<
                                    std::collections::HashSet<String>,
                                > = if !self.search_query.trim().is_empty() {
                                    self.db
                                        .as_ref()
                                        .and_then(|d| d.search_fts(&self.search_query).ok())
                                        .map(|v| v.into_iter().collect())
                                } else {
                                    None
                                };
                                #[cfg(feature = "mock")]
                                let fts_set: Option<
                                    std::collections::HashSet<String>,
                                > = None;

                                crate::ui::search::render_search(
                                    ui,
                                    &tokens,
                                    &self.library,
                                    self.screen_state,
                                    &mut self.search_query,
                                    fts_set.as_ref(),
                                    &mut actions,
                                );
                            }
                            Screen::Settings => crate::ui::settings::render_settings(
                                ui,
                                &tokens,
                                &mut self.library,
                                &mut self.theme_mode,
                                &mut self.screen_state,
                                &mut self.settings,
                                &mut actions,
                            ),
                            Screen::VideoPlayer => {}
                            Screen::MusicPlayer => crate::ui::music_player::render_music_player(
                                ui,
                                &tokens,
                                &self.library,
                                &mut self.music_player,
                                #[cfg(not(feature = "mock"))]
                                self.audio_mpv.as_ref(),
                                &mut actions,
                            ),
                        }
                    });
            });

        self.process_actions(ctx, actions);
        let _ = CornerRadius::ZERO;
    }
}

#[cfg(not(feature = "mock"))]
fn spawn_artwork_worker(
    ctx: &egui::Context,
    library: &LibraryData,
    allow_online: bool,
) -> Option<std::sync::mpsc::Receiver<(String, egui::ColorImage)>> {
    let mut cached_items = Vec::new();
    let mut to_fetch = Vec::new();
    for show in &library.shows {
        if let Some(p) = crate::artwork::get_cached(crate::artwork::ArtworkKind::Video, &show.title)
        {
            cached_items.push((show.title.clone(), p));
        } else {
            let first_ep_path = show
                .seasons
                .first()
                .and_then(|s| s.episodes.first())
                .map(|e| e.file_path.clone());
            to_fetch.push((
                crate::artwork::ArtworkKind::Video,
                show.title.clone(),
                None,
                first_ep_path,
            ));
        }
    }
    for film in &library.films {
        if let Some(p) = crate::artwork::get_cached(crate::artwork::ArtworkKind::Video, &film.title)
        {
            cached_items.push((film.title.clone(), p));
        } else {
            to_fetch.push((
                crate::artwork::ArtworkKind::Video,
                film.title.clone(),
                None,
                Some(film.file_path.clone()),
            ));
        }
    }
    for album in &library.albums {
        if let Some(p) =
            crate::artwork::get_cached(crate::artwork::ArtworkKind::Music, &album.title)
        {
            cached_items.push((album.title.clone(), p));
        } else {
            let first_track_path = album
                .track_ids
                .first()
                .and_then(|tid| library.tracks.iter().find(|t| t.id == *tid))
                .map(|t| t.file_path.clone());
            to_fetch.push((
                crate::artwork::ArtworkKind::Music,
                album.title.clone(),
                Some(album.artist.clone()),
                first_track_path,
            ));
        }
    }
    if cached_items.is_empty() && to_fetch.is_empty() {
        return None;
    }
    let (art_tx, art_rx) = std::sync::mpsc::channel();
    let ctx_clone = ctx.clone();
    std::thread::spawn(move || {
        // 1. Decode cached thumbnails off the UI thread first so they appear immediately
        for (title, path) in cached_items {
            if let Some(img) = crate::artwork::decode_color_image(&path) {
                let _ = art_tx.send((title, img));
                ctx_clone.request_repaint();
            }
        }
        // 2. Fetch/extract missing thumbnails
        for (kind, title, artist, media_path) in to_fetch {
            if let Some(path) = crate::artwork::fetch_and_cache(
                kind,
                &title,
                artist.as_deref(),
                media_path.as_deref(),
                allow_online,
            ) && let Some(img) = crate::artwork::decode_color_image(&path)
            {
                let _ = art_tx.send((title, img));
                ctx_clone.request_repaint();
            }
        }
    });
    Some(art_rx)
}

#[cfg(not(feature = "mock"))]
fn default_video_state() -> VideoPlayerState {
    VideoPlayerState {
        title: "No video loaded".to_owned(),
        subtitle: String::new(),
        playing: false,
        position_secs: 0,
        duration_secs: 0,
        speed: 1.0,
        volume: 0.85,
        muted: false,
        audio_track: 0,
        audio_tracks: vec!["Default".to_owned()],
        subtitle_track: 0,
        subtitle_tracks: vec!["Off".to_owned()],
        subtitle_delay_ms: 0,
        subtitle_pos: 95,
        aspect_ratio: "Auto".to_owned(),
        ab_loop: AbLoopState::Off,
        hw_decode: true,
        pip: false,
        show_controls: true,
        chapters: vec![],
        frame_step_count: 0,
        last_action_note: None,
    }
}

#[cfg(not(feature = "mock"))]
fn default_music_state() -> MusicPlayerState {
    MusicPlayerState {
        queue_track_ids: vec![],
        current_index: 0,
        playing: false,
        position_secs: 0,
        shuffle: false,
        repeat: RepeatMode::Off,
        gapless: true,
        replay_gain: true,
        eq_bands: [0.0; 10],
        show_lyrics: false,
        show_eq: false,
        mini_player: false,
        volume: 0.8,
    }
}
