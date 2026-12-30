pub mod films;
pub mod home;
pub mod liked;
#[cfg(target_os = "macos")]
pub mod macos_menu;
#[cfg(not(target_os = "macos"))]
pub mod menubar;
pub mod music;
pub mod music_player;
pub mod playlists;
pub mod search;
pub mod seekbar;
pub mod settings;
pub mod shows;
pub mod sidebar;
pub mod video_player;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Screen {
    Home,
    Films,
    Shows,
    Music,
    Playlists,
    Liked,
    Search,
    Settings,
    VideoPlayer,
    MusicPlayer,
}

impl Screen {
    pub const NAV_ITEMS: [Screen; 8] = [
        Screen::Home,
        Screen::Films,
        Screen::Shows,
        Screen::Music,
        Screen::Playlists,
        Screen::Liked,
        Screen::Search,
        Screen::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Films => "Films",
            Self::Shows => "Shows",
            Self::Music => "Music",
            Self::Playlists => "Playlists",
            Self::Liked => "Liked",
            Self::Search => "Search",
            Self::Settings => "Settings",
            Self::VideoPlayer => "Video Player",
            Self::MusicPlayer => "Music Player",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Films => "films",
            Self::Shows => "shows",
            Self::Music => "music",
            Self::Playlists => "playlists",
            Self::Liked => "liked",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::VideoPlayer => "video_player",
            Self::MusicPlayer => "music_player",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTarget {
    Film(u64),
    Show(u64),
    Album(u64),
    Playlist(u64),
}

#[derive(Debug, Clone)]
pub enum UiAction {
    Navigate(Screen),
    OpenDetail(DetailTarget),
    CloseDetail,
    PlayFilm(u64),
    PlayEpisode { show_id: u64, episode_id: u64 },
    PlayTrack(u64),
    ToggleLikeFilm(u64),
    ToggleLikeShow(u64),
    ToggleLikeAlbum(u64),
    ToggleLikeTrack(u64),
    ToggleEpisodeWatched { show_id: u64, episode_id: u64 },
    ToggleSidebar,
    ScanNow,
    OpenMediaFile(std::path::PathBuf),
    OpenFolder(std::path::PathBuf),
    OpenPlaylistFile(std::path::PathBuf),
    SavePlaylistDialog,
    AddExternalSubtitle(std::path::PathBuf),
    TogglePlayPause,
    SeekRelative(i32),
    SetVideoSpeed(f32),
    FrameStep,
    SetMuted(bool),
    AdjustSubtitlePos(i32),
    RestartVideo,
    ToggleMusicMiniWindow,
    CheckForUpdates,
    DownloadUpdate,
    InstallUpdate,
    OpenUrl(String),
}
