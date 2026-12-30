#[cfg(feature = "mock")]
pub mod mock;

use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderKind {
    Video,
    Music,
    Mixed,
}

impl FolderKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Music => "Music",
            Self::Mixed => "Mixed",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FolderEntry {
    pub path: String,
    pub kind: FolderKind,
    pub excluded: bool,
    pub item_count: usize,
    pub last_scan: String,
    pub offline: bool,
}

#[derive(Debug, Clone)]
pub struct Film {
    pub id: u64,
    #[cfg_attr(feature = "mock", allow(dead_code))]
    pub file_path: String,
    pub title: String,
    pub year: u16,
    pub director: String,
    pub duration_mins: u16,
    pub resolution: String,
    pub genre: String,
    pub synopsis: String,
    pub cover_color: Color32,
    pub progress: Option<f32>,
    pub liked: bool,
    pub offline: bool,
}

#[derive(Debug, Clone)]
pub struct Episode {
    pub id: u64,
    #[cfg_attr(feature = "mock", allow(dead_code))]
    pub file_path: String,
    pub season_num: u16,
    pub episode_num: u16,
    pub title: String,
    pub duration_mins: u16,
    pub watched: bool,
    pub progress: Option<f32>,
    pub synopsis: String,
}

#[derive(Debug, Clone)]
pub struct Season {
    pub number: u16,
    pub episodes: Vec<Episode>,
}

#[derive(Debug, Clone)]
pub struct Show {
    pub id: u64,
    pub title: String,
    pub year: u16,
    pub genre: String,
    pub synopsis: String,
    pub cover_color: Color32,
    pub liked: bool,
    pub seasons: Vec<Season>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Track {
    pub id: u64,
    pub file_path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub track_no: u16,
    pub duration_secs: u32,
    pub format: String,
    pub genre: String,
    pub cover_color: Color32,
    pub liked: bool,
    pub replay_gain_db: f32,
    pub lrc_lines: Vec<(u32, String)>,
}

#[derive(Debug, Clone)]
pub struct Album {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub year: u16,
    pub genre: String,
    pub cover_color: Color32,
    pub liked: bool,
    pub track_ids: Vec<u64>,
}

#[derive(Debug, Clone)]
pub struct Playlist {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub cover_color: Color32,
    pub items: Vec<PlaylistEntry>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PlaylistEntry {
    pub title: String,
    pub subtitle: String,
    pub duration_label: String,
    pub is_video: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::All => "All",
            Self::One => "One",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbLoopState {
    Off,
    PointA(u32),
    Active(u32, u32),
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct VideoPlayerState {
    pub title: String,
    pub subtitle: String,
    pub playing: bool,
    pub position_secs: u32,
    pub duration_secs: u32,
    pub speed: f32,
    pub volume: f32,
    pub muted: bool,
    pub audio_track: usize,
    pub audio_tracks: Vec<String>,
    pub subtitle_track: usize,
    pub subtitle_tracks: Vec<String>,
    pub subtitle_delay_ms: i32,
    pub subtitle_pos: i32,
    pub aspect_ratio: String,
    pub ab_loop: AbLoopState,
    pub hw_decode: bool,
    pub pip: bool,
    pub show_controls: bool,
    pub chapters: Vec<(u32, String)>,
    pub frame_step_count: u32,
    pub last_action_note: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct MusicPlayerState {
    pub queue_track_ids: Vec<u64>,
    pub current_index: usize,
    pub playing: bool,
    pub position_secs: u32,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub gapless: bool,
    pub replay_gain: bool,
    pub eq_bands: [f32; 10],
    pub show_lyrics: bool,
    pub show_eq: bool,
    pub mini_player: bool,
    pub volume: f32,
}

#[derive(Debug, Clone)]
pub struct LibraryData {
    pub folders: Vec<FolderEntry>,
    pub films: Vec<Film>,
    pub shows: Vec<Show>,
    pub albums: Vec<Album>,
    pub tracks: Vec<Track>,
    pub playlists: Vec<Playlist>,
}

pub fn format_duration_secs(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
