use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use egui::Color32;
use lofty::file::AudioFile;
use lofty::prelude::{Accessor, TaggedFileExt};
use walkdir::WalkDir;

use crate::db::FileStamp;
use crate::model::{
    Album, Episode, Film, FolderEntry, FolderKind, LibraryData, Season, Show, Track,
};

const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "mov", "avi", "webm", "m4v", "ts", "wmv"];
const AUDIO_EXTS: &[&str] = &["mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "aiff"];

const COVER_PALETTE: [Color32; 8] = [
    Color32::from_rgb(132, 42, 38),
    Color32::from_rgb(176, 94, 52),
    Color32::from_rgb(64, 78, 62),
    Color32::from_rgb(44, 86, 114),
    Color32::from_rgb(168, 108, 44),
    Color32::from_rgb(38, 72, 84),
    Color32::from_rgb(104, 42, 42),
    Color32::from_rgb(44, 62, 92),
];

fn color_for_title(title: &str) -> Color32 {
    let mut hash: usize = 5381;
    for b in title.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(usize::from(b));
    }
    COVER_PALETTE[hash % COVER_PALETTE.len()]
}

fn has_ext(path: &Path, list: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| list.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Detect `S01E02` or `s01e02` in a filename stem. Returns `(show_title, season, episode, ep_title)`.
fn parse_episode_pattern(stem: &str) -> Option<(String, u16, u16, String)> {
    let bytes = stem.as_bytes();
    for i in 0..bytes.len().saturating_sub(5) {
        if (bytes[i] == b'S' || bytes[i] == b's')
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2].is_ascii_digit()
            && (bytes[i + 3] == b'E' || bytes[i + 3] == b'e')
            && bytes[i + 4].is_ascii_digit()
            && bytes[i + 5].is_ascii_digit()
        {
            let s_str = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
            let e_str = std::str::from_utf8(&bytes[i + 4..i + 6]).ok()?;
            let season: u16 = s_str.parse().ok()?;
            let episode: u16 = e_str.parse().ok()?;
            let raw_show = stem[..i]
                .replace(['.', '_'], " ")
                .trim_matches(|c: char| c == ' ' || c == '-' || c == '_')
                .to_owned();
            let show_title = if raw_show.is_empty() {
                "Unknown Show".to_owned()
            } else {
                raw_show
            };
            let rest = stem[i + 6..]
                .replace(['.', '_'], " ")
                .trim_matches(|c: char| c == ' ' || c == '-' || c == '_')
                .to_owned();
            let ep_title = if rest.is_empty() {
                format!("Episode {episode}")
            } else {
                rest
            };
            return Some((show_title, season, episode, ep_title));
        }
    }
    None
}

/// Detect `Title (Year)` in a filename stem.
fn parse_title_year(stem: &str) -> (String, u16) {
    let clean = stem.replace(['.', '_'], " ");
    if let Some(open) = clean.rfind('(')
        && let Some(close) = clean[open..].find(')')
    {
        let inner = clean[open + 1..open + close].trim();
        if inner.len() == 4
            && let Ok(year) = inner.parse::<u16>()
            && (1900..=2100).contains(&year)
        {
            let title = clean[..open].trim().to_owned();
            if !title.is_empty() {
                return (title, year);
            }
        }
    }
    (clean.trim().to_owned(), 2024)
}

fn parse_lrc_sidecar(audio_path: &Path) -> Vec<(u32, String)> {
    let lrc_path = audio_path.with_extension("lrc");
    let Ok(text) = std::fs::read_to_string(lrc_path) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('[')
            && let Some((ts, lyric)) = rest.split_once(']')
            && let Some((mm, ss)) = ts.split_once(':')
            && let Ok(m) = mm.trim().parse::<u32>()
        {
            let s_part = ss.split('.').next().unwrap_or("0");
            if let Ok(s) = s_part.trim().parse::<u32>() {
                let text = lyric.trim();
                if !text.is_empty() {
                    lines.push((m * 60 + s, text.to_owned()));
                }
            }
        }
    }
    lines
}

fn clean_folder_title(raw: &str) -> String {
    let mut s = raw.trim().to_owned();
    if let Some(rest) = s.strip_prefix('[')
        && let Some((_, after)) = rest.split_once(']')
    {
        s = after.trim().to_owned();
    }
    if s.is_empty() {
        raw.trim().to_owned()
    } else {
        s
    }
}

struct ScannedVideo {
    file_path: String,
    stem: String,
    ext_label: String,
    top_subfolder: Option<String>,
    sub_index: usize,
}

struct ScannedTrackMeta {
    top_subfolder: Option<String>,
    year: u16,
    track: Track,
}

fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = std::fs::metadata(path).ok()?;
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    Some(FileStamp { size, mtime })
}

/// Recursively scan all active folders (read-only, never following symlinks outside roots).
#[cfg(test)]
pub fn scan_folders(folders: &mut [FolderEntry]) -> LibraryData {
    let cancel = AtomicBool::new(false);
    let empty = HashMap::new();
    scan_folders_incremental(folders, &empty, &cancel)
        .map(|(data, _)| data)
        .unwrap_or_else(|| LibraryData {
            folders: folders.to_vec(),
            films: Vec::new(),
            shows: Vec::new(),
            albums: Vec::new(),
            tracks: Vec::new(),
            playlists: Vec::new(),
        })
}

/// Incremental, cancellable recursive folder scan returning `(LibraryData, FileStamps)` or `None` if cancelled.
pub fn scan_folders_incremental(
    folders: &mut [FolderEntry],
    existing_stamps: &HashMap<String, FileStamp>,
    cancel: &AtomicBool,
) -> Option<(LibraryData, HashMap<String, FileStamp>)> {
    let mut new_stamps: HashMap<String, FileStamp> = HashMap::new();
    let mut films = Vec::new();
    let mut shows_map: BTreeMap<String, BTreeMap<u16, Vec<Episode>>> = BTreeMap::new();
    let mut tracks = Vec::new();
    let mut albums_map: BTreeMap<(String, String), (u16, String, Vec<u64>)> = BTreeMap::new();

    let mut next_film_id: u64 = 1;
    let mut next_ep_id: u64 = 1000;
    let mut next_track_id: u64 = 2000;

    for folder in folders.iter_mut() {
        if folder.excluded {
            continue;
        }
        let root = Path::new(&folder.path);
        if !root.exists() {
            folder.offline = true;
            continue;
        }
        folder.offline = false;
        let Ok(canonical_root) = std::fs::canonicalize(root) else {
            folder.offline = true;
            continue;
        };

        let mut count = 0usize;
        let mut raw_videos: Vec<ScannedVideo> = Vec::new();
        let mut raw_tracks: Vec<ScannedTrackMeta> = Vec::new();
        let mut subfolder_counts: BTreeMap<String, usize> = BTreeMap::new();

        for entry in WalkDir::new(&canonical_root)
            .sort_by_file_name()
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Ok(canonical_file) = std::fs::canonicalize(path) else {
                continue;
            };
            if !canonical_file.starts_with(&canonical_root) {
                continue;
            }

            let allow_video = matches!(folder.kind, FolderKind::Video | FolderKind::Mixed);
            let allow_audio = matches!(folder.kind, FolderKind::Music | FolderKind::Mixed);

            if allow_video && has_ext(path, VIDEO_EXTS) {
                count += 1;
                let file_path = path.to_string_lossy().into_owned();
                if let Some(st) = file_stamp(path) {
                    new_stamps.insert(file_path.clone(), st);
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Untitled")
                    .to_owned();
                let ext_label = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("VIDEO")
                    .to_ascii_uppercase();

                let rel = canonical_file.strip_prefix(&canonical_root).ok();
                let top_subfolder = rel.and_then(|r| {
                    let mut comps = r.components();
                    let first = comps.next()?;
                    comps.next()?;
                    Some(first.as_os_str().to_string_lossy().into_owned())
                });

                if let Some(ref sub) = top_subfolder {
                    *subfolder_counts.entry(sub.clone()).or_insert(0) += 1;
                }

                raw_videos.push(ScannedVideo {
                    file_path,
                    stem,
                    ext_label,
                    top_subfolder,
                    sub_index: count,
                });
            } else if allow_audio && has_ext(path, AUDIO_EXTS) {
                count += 1;
                let file_path = path.to_string_lossy().into_owned();
                let current_stamp = file_stamp(path);
                let unchanged = current_stamp
                    .as_ref()
                    .zip(existing_stamps.get(&file_path))
                    .map(|(cur, old)| cur.size == old.size && cur.mtime == old.mtime)
                    .unwrap_or(false);
                if let Some(st) = current_stamp {
                    new_stamps.insert(file_path.clone(), st);
                }
                let fallback_title = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Untitled")
                    .to_owned();
                let ext_label = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("AUDIO")
                    .to_ascii_uppercase();

                let mut title = fallback_title;
                let mut artist = "Unknown Artist".to_owned();
                let mut album = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown Album")
                    .to_owned();
                let mut genre = "Music".to_owned();
                let mut track_no = 1u16;
                let mut year = 2024u16;
                let mut duration_secs = 0u32;

                if !unchanged && let Ok(tagged) = lofty::read_from_path(path) {
                    duration_secs = tagged.properties().duration().as_secs() as u32;
                    if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
                        if let Some(t) = tag.title()
                            && !t.trim().is_empty()
                        {
                            title = t.into_owned();
                        }
                        if let Some(a) = tag.artist()
                            && !a.trim().is_empty()
                        {
                            artist = a.into_owned();
                        }
                        if let Some(al) = tag.album()
                            && !al.trim().is_empty()
                        {
                            album = al.into_owned();
                        }
                        if let Some(g) = tag.genre()
                            && !g.trim().is_empty()
                        {
                            genre = g.into_owned();
                        }
                        if let Some(tr) = tag.track() {
                            track_no = tr as u16;
                        }
                        if let Some(y) = tag.year() {
                            year = y as u16;
                        }
                    }
                }

                let cover_color = color_for_title(&album);
                let lrc_lines = parse_lrc_sidecar(path);
                let tid = next_track_id;
                next_track_id += 1;

                let rel = canonical_file.strip_prefix(&canonical_root).ok();
                let top_subfolder = rel.and_then(|r| {
                    let mut comps = r.components();
                    let first = comps.next()?;
                    comps.next()?;
                    Some(first.as_os_str().to_string_lossy().into_owned())
                });

                raw_tracks.push(ScannedTrackMeta {
                    top_subfolder,
                    year,
                    track: Track {
                        id: tid,
                        file_path,
                        title,
                        artist,
                        album,
                        track_no,
                        duration_secs,
                        format: ext_label,
                        genre,
                        cover_color,
                        liked: false,
                        replay_gain_db: 0.0,
                        lrc_lines,
                    },
                });
            }
        }

        // Classify videos: multi-video subfolders or S01E02 files -> Shows (by main folder name);
        // standalone single videos -> Films (clean metadata, no raw paths).
        for vid in raw_videos {
            if let Some((show_title, season_num, episode_num, ep_title)) =
                parse_episode_pattern(&vid.stem)
            {
                let ep = Episode {
                    id: next_ep_id,
                    file_path: vid.file_path,
                    season_num,
                    episode_num,
                    title: ep_title,
                    duration_mins: 45,
                    watched: false,
                    progress: None,
                    synopsis: String::new(),
                };
                next_ep_id += 1;
                shows_map
                    .entry(show_title)
                    .or_default()
                    .entry(season_num)
                    .or_default()
                    .push(ep);
            } else if let Some(ref sub) = vid.top_subfolder
                && subfolder_counts.get(sub).copied().unwrap_or(0) > 1
            {
                let show_title = clean_folder_title(sub);
                let ep_num = (vid.sub_index.min(u16::MAX as usize)) as u16;
                let ep = Episode {
                    id: next_ep_id,
                    file_path: vid.file_path,
                    season_num: 1,
                    episode_num: ep_num,
                    title: vid.stem.replace(['.', '_'], " "),
                    duration_mins: 0,
                    watched: false,
                    progress: None,
                    synopsis: String::new(),
                };
                next_ep_id += 1;
                shows_map
                    .entry(show_title)
                    .or_default()
                    .entry(1)
                    .or_default()
                    .push(ep);
            } else {
                let (title, year) = parse_title_year(&vid.stem);
                let cover_color = color_for_title(&title);
                films.push(Film {
                    id: next_film_id,
                    file_path: vid.file_path,
                    title,
                    year,
                    director: "Local Film".to_owned(),
                    duration_mins: 0,
                    resolution: vid.ext_label,
                    genre: "Film".to_owned(),
                    synopsis: String::new(),
                    cover_color,
                    progress: None,
                    liked: false,
                    offline: false,
                });
                next_film_id += 1;
            }
        }

        // Group music tracks: if a top-level subfolder has tracks from multiple albums/artists
        // (e.g., a DJ pack or compilation), group them under the main folder name.
        let mut sub_album_names: BTreeMap<String, std::collections::BTreeSet<String>> =
            BTreeMap::new();
        let mut sub_artist_names: BTreeMap<String, std::collections::BTreeSet<String>> =
            BTreeMap::new();
        for item in &raw_tracks {
            if let Some(ref sub) = item.top_subfolder {
                sub_album_names
                    .entry(sub.clone())
                    .or_default()
                    .insert(item.track.album.clone());
                sub_artist_names
                    .entry(sub.clone())
                    .or_default()
                    .insert(item.track.artist.clone());
            }
        }

        for mut item in raw_tracks {
            let (album_key, artist_key) = if let Some(ref sub) = item.top_subfolder
                && (sub_album_names.get(sub).map(|s| s.len()).unwrap_or(0) > 1
                    || sub_artist_names.get(sub).map(|s| s.len()).unwrap_or(0) > 1)
            {
                let folder_album = clean_folder_title(sub);
                let artist_set = sub_artist_names.get(sub);
                let folder_artist = if artist_set.map(|s| s.len()).unwrap_or(0) == 1 {
                    artist_set
                        .and_then(|s| s.iter().next())
                        .cloned()
                        .unwrap_or_else(|| "Various Artists".to_owned())
                } else {
                    "Various Artists".to_owned()
                };
                item.track.album = folder_album.clone();
                item.track.cover_color = color_for_title(&folder_album);
                (folder_album, folder_artist)
            } else {
                (item.track.album.clone(), item.track.artist.clone())
            };

            let tid = item.track.id;
            let genre = item.track.genre.clone();
            let year = item.year;
            tracks.push(item.track);
            let entry = albums_map
                .entry((album_key, artist_key))
                .or_insert_with(|| (year, genre, Vec::new()));
            entry.2.push(tid);
        }

        folder.item_count = count;
        folder.last_scan = "Just now".to_owned();
    }

    let mut shows = Vec::new();
    for (idx, (title, seasons_map)) in shows_map.into_iter().enumerate() {
        let mut seasons = Vec::new();
        for (snum, mut eps) in seasons_map {
            eps.sort_by_key(|e| e.episode_num);
            seasons.push(Season {
                number: snum,
                episodes: eps,
            });
        }
        let cover_color = color_for_title(&title);
        shows.push(Show {
            id: 100 + idx as u64,
            title,
            year: 2024,
            genre: "Series".to_owned(),
            synopsis: String::new(),
            cover_color,
            liked: false,
            seasons,
        });
    }

    let mut albums = Vec::new();
    for (idx, ((title, artist), (year, genre, track_ids))) in albums_map.into_iter().enumerate() {
        let cover_color = color_for_title(&title);
        albums.push(Album {
            id: 300 + idx as u64,
            title,
            artist,
            year,
            genre,
            cover_color,
            liked: false,
            track_ids,
        });
    }

    Some((
        LibraryData {
            folders: folders.to_vec(),
            films,
            shows,
            albums,
            tracks,
            playlists: Vec::new(),
        },
        new_stamps,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_subfolders_recursively() {
        let base = std::env::temp_dir().join("folio_scan_subfolder_test");
        let nested = base.join("Course").join("Module 1");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&nested).expect("create temp nested dir");
        std::fs::write(nested.join("Lesson (2024).mp4"), b"dummy").expect("write dummy video");

        let mut folders = vec![FolderEntry {
            path: base.to_string_lossy().into_owned(),
            kind: FolderKind::Video,
            excluded: false,
            item_count: 0,
            last_scan: "Never".to_owned(),
            offline: false,
        }];

        let lib = scan_folders(&mut folders);
        let _ = std::fs::remove_dir_all(&base);

        assert_eq!(folders[0].item_count, 1);
        assert_eq!(lib.films.len(), 1);
        assert_eq!(lib.films[0].title, "Lesson");
        assert_eq!(lib.films[0].year, 2024);
    }

    #[test]
    fn groups_multi_video_subfolder_into_one_show() {
        let base = std::env::temp_dir().join("folio_scan_series_folder_test");
        let nested = base
            .join("[ Example ] Game Physics Course")
            .join("Module 1");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&nested).expect("create nested dir");
        std::fs::write(nested.join("1. Intro.mp4"), b"dummy1").expect("write ep1");
        std::fs::write(nested.join("2. Vectors.mp4"), b"dummy2").expect("write ep2");

        let mut folders = vec![FolderEntry {
            path: base.to_string_lossy().into_owned(),
            kind: FolderKind::Video,
            excluded: false,
            item_count: 0,
            last_scan: "Never".to_owned(),
            offline: false,
        }];

        let lib = scan_folders(&mut folders);
        let _ = std::fs::remove_dir_all(&base);

        assert_eq!(folders[0].item_count, 2);
        assert!(lib.films.is_empty());
        assert_eq!(lib.shows.len(), 1);
        assert_eq!(lib.shows[0].title, "Game Physics Course");
        assert_eq!(lib.shows[0].seasons[0].episodes.len(), 2);
    }

    #[test]
    fn incremental_scan_supports_cancellation() {
        let base = std::env::temp_dir().join("folio_scan_cancel_test");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("create temp dir");
        std::fs::write(base.join("Movie (2024).mp4"), b"dummy").expect("write video");

        let mut folders = vec![FolderEntry {
            path: base.to_string_lossy().into_owned(),
            kind: FolderKind::Video,
            excluded: false,
            item_count: 0,
            last_scan: "Never".to_owned(),
            offline: false,
        }];
        let cancel = AtomicBool::new(true);
        let res = scan_folders_incremental(&mut folders, &HashMap::new(), &cancel);
        let _ = std::fs::remove_dir_all(&base);
        assert!(res.is_none());
    }
}
