use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use egui::Color32;
use rusqlite::{Connection, OptionalExtension, params};

use crate::model::{
    Album, Episode, Film, FolderEntry, FolderKind, LibraryData, Playlist, PlaylistEntry, Season,
    Show, Track,
};

pub struct Database {
    conn: Connection,
}

#[derive(Debug, Clone)]
pub struct FileStamp {
    pub size: u64,
    pub mtime: i64,
}

pub fn default_db_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("folio")
            .join("library.db");
    }
    #[cfg(target_os = "windows")]
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("folio").join("library.db");
    }
    std::env::temp_dir().join("folio_library.db")
}

type ShowGroupMap = BTreeMap<String, (Color32, u16, String, BTreeMap<u16, Vec<Episode>>)>;
type AlbumGroupMap = BTreeMap<(String, String), (u16, String, Color32, Vec<u64>)>;

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Create DB dir failed: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("Open SQLite failed: {e}"))?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| format!("Set WAL failed: {e}"))?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| format!("Enable foreign_keys failed: {e}"))?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| format!("Open in-memory DB: {e}"))?;
        let mut db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&mut self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (
                    version INTEGER PRIMARY KEY
                );",
            )
            .map_err(|e| format!("Create schema_migrations failed: {e}"))?;

        let current: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if current < 1 {
            self.conn
                .execute_batch(
                    "BEGIN;
                    CREATE TABLE folders (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        path TEXT NOT NULL UNIQUE,
                        kind TEXT NOT NULL,
                        excluded INTEGER NOT NULL DEFAULT 0,
                        item_count INTEGER NOT NULL DEFAULT 0,
                        last_scan TEXT NOT NULL DEFAULT 'Never',
                        last_scan_epoch INTEGER NOT NULL DEFAULT 0,
                        offline INTEGER NOT NULL DEFAULT 0
                    );

                    CREATE TABLE media_items (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        kind TEXT NOT NULL, -- 'film' | 'episode' | 'track'
                        file_path TEXT NOT NULL UNIQUE,
                        file_size INTEGER NOT NULL DEFAULT 0,
                        mtime INTEGER NOT NULL DEFAULT 0,
                        title TEXT NOT NULL,
                        year INTEGER NOT NULL DEFAULT 2024,
                        creator TEXT NOT NULL DEFAULT '',
                        album_or_show TEXT NOT NULL DEFAULT '',
                        genre TEXT NOT NULL DEFAULT '',
                        season_num INTEGER NOT NULL DEFAULT 1,
                        episode_or_track_num INTEGER NOT NULL DEFAULT 1,
                        duration_secs INTEGER NOT NULL DEFAULT 0,
                        format_label TEXT NOT NULL DEFAULT '',
                        synopsis TEXT NOT NULL DEFAULT '',
                        cover_r INTEGER NOT NULL DEFAULT 60,
                        cover_g INTEGER NOT NULL DEFAULT 70,
                        cover_b INTEGER NOT NULL DEFAULT 80,
                        progress REAL,
                        watched INTEGER NOT NULL DEFAULT 0,
                        liked INTEGER NOT NULL DEFAULT 0,
                        offline INTEGER NOT NULL DEFAULT 0,
                        replay_gain_db REAL NOT NULL DEFAULT 0.0
                    );

                    CREATE TABLE playlists (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        name TEXT NOT NULL,
                        description TEXT NOT NULL DEFAULT '',
                        cover_r INTEGER NOT NULL DEFAULT 60,
                        cover_g INTEGER NOT NULL DEFAULT 70,
                        cover_b INTEGER NOT NULL DEFAULT 80
                    );

                    CREATE TABLE playlist_items (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
                        position INTEGER NOT NULL,
                        title TEXT NOT NULL,
                        subtitle TEXT NOT NULL DEFAULT '',
                        duration_label TEXT NOT NULL DEFAULT '',
                        is_video INTEGER NOT NULL DEFAULT 0,
                        file_path TEXT NOT NULL DEFAULT ''
                    );

                    CREATE TABLE settings (
                        key TEXT PRIMARY KEY,
                        value TEXT NOT NULL
                    );

                    CREATE VIRTUAL TABLE media_fts USING fts5(
                        title,
                        creator,
                        album_or_show,
                        genre,
                        content='media_items',
                        content_rowid='id'
                    );

                    CREATE TRIGGER media_ai AFTER INSERT ON media_items BEGIN
                        INSERT INTO media_fts(rowid, title, creator, album_or_show, genre)
                        VALUES (new.id, new.title, new.creator, new.album_or_show, new.genre);
                    END;
                    CREATE TRIGGER media_ad AFTER DELETE ON media_items BEGIN
                        INSERT INTO media_fts(media_fts, rowid, title, creator, album_or_show, genre)
                        VALUES ('delete', old.id, old.title, old.creator, old.album_or_show, old.genre);
                    END;
                    CREATE TRIGGER media_au AFTER UPDATE ON media_items BEGIN
                        INSERT INTO media_fts(media_fts, rowid, title, creator, album_or_show, genre)
                        VALUES ('delete', old.id, old.title, old.creator, old.album_or_show, old.genre);
                        INSERT INTO media_fts(rowid, title, creator, album_or_show, genre)
                        VALUES (new.id, new.title, new.creator, new.album_or_show, new.genre);
                    END;

                    INSERT INTO schema_migrations(version) VALUES (1);
                    COMMIT;",
                )
                .map_err(|e| format!("Migration v1 failed: {e}"))?;
        }
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    #[allow(dead_code)]
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO settings(key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|e| format!("Save setting failed: {e}"))?;
        Ok(())
    }

    pub fn last_successful_scan_epoch(&self) -> i64 {
        self.get_setting("last_scan_epoch")
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0)
    }

    pub fn set_last_successful_scan_epoch(&self, epoch: i64) -> Result<(), String> {
        self.set_setting("last_scan_epoch", &epoch.to_string())
    }

    pub fn save_folders(&mut self, folders: &[FolderEntry]) -> Result<(), String> {
        let tx = self
            .conn
            .transaction()
            .map_err(|e| format!("Begin folder tx failed: {e}"))?;
        tx.execute("DELETE FROM folders", [])
            .map_err(|e| format!("Clear folders failed: {e}"))?;
        for f in folders {
            tx.execute(
                "INSERT INTO folders(path, kind, excluded, item_count, last_scan, offline)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    f.path,
                    f.kind.label(),
                    i32::from(f.excluded),
                    f.item_count as i64,
                    f.last_scan,
                    i32::from(f.offline),
                ],
            )
            .map_err(|e| format!("Insert folder failed: {e}"))?;
        }
        tx.commit()
            .map_err(|e| format!("Commit folders failed: {e}"))?;
        Ok(())
    }

    pub fn load_folders(&self) -> Result<Vec<FolderEntry>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT path, kind, excluded, item_count, last_scan, offline FROM folders ORDER BY id",
            )
            .map_err(|e| format!("Prepare load_folders failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                let kind_str: String = r.get(1)?;
                let kind = match kind_str.as_str() {
                    "Video" => FolderKind::Video,
                    "Music" => FolderKind::Music,
                    _ => FolderKind::Mixed,
                };
                Ok(FolderEntry {
                    path: r.get(0)?,
                    kind,
                    excluded: r.get::<_, i32>(2)? != 0,
                    item_count: r.get::<_, i64>(3)?.max(0) as usize,
                    last_scan: r.get(4)?,
                    offline: r.get::<_, i32>(5)? != 0,
                })
            })
            .map_err(|e| format!("Query folders failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("Row error: {e}"))?);
        }
        Ok(out)
    }

    /// Returns existing `(file_size, mtime)` stamps keyed by `file_path` for incremental scanning.
    pub fn file_stamps(&self) -> Result<HashMap<String, FileStamp>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT file_path, file_size, mtime FROM media_items")
            .map_err(|e| format!("Prepare file_stamps failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    FileStamp {
                        size: r.get::<_, i64>(1)?.max(0) as u64,
                        mtime: r.get::<_, i64>(2)?,
                    },
                ))
            })
            .map_err(|e| format!("Query file_stamps failed: {e}"))?;
        let mut map = HashMap::new();
        for row in rows {
            let (p, st) = row.map_err(|e| format!("Stamp row error: {e}"))?;
            map.insert(p, st);
        }
        Ok(map)
    }

    /// Upsert scanned library items while preserving user-edited liked, watched, progress, and custom metadata.
    pub fn sync_scanned_library(
        &mut self,
        lib: &LibraryData,
        stamps: &HashMap<String, FileStamp>,
    ) -> Result<(), String> {
        self.save_folders(&lib.folders)?;
        let tx = self
            .conn
            .transaction()
            .map_err(|e| format!("Begin sync tx failed: {e}"))?;

        let upsert_sql = "INSERT INTO media_items(
                kind, file_path, file_size, mtime, title, year, creator, album_or_show,
                genre, season_num, episode_or_track_num, duration_secs, format_label,
                synopsis, cover_r, cover_g, cover_b, offline, replay_gain_db
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
            ON CONFLICT(file_path) DO UPDATE SET
                file_size = excluded.file_size,
                mtime = excluded.mtime,
                offline = excluded.offline,
                format_label = excluded.format_label,
                duration_secs = CASE WHEN excluded.duration_secs > 0 THEN excluded.duration_secs ELSE media_items.duration_secs END";

        for film in &lib.films {
            let st = stamps.get(&film.file_path);
            tx.execute(
                upsert_sql,
                params![
                    "film",
                    film.file_path,
                    st.map(|s| s.size as i64).unwrap_or(0),
                    st.map(|s| s.mtime).unwrap_or(0),
                    film.title,
                    i64::from(film.year),
                    film.director,
                    "",
                    film.genre,
                    1i64,
                    1i64,
                    i64::from(film.duration_mins) * 60,
                    film.resolution,
                    film.synopsis,
                    i64::from(film.cover_color.r()),
                    i64::from(film.cover_color.g()),
                    i64::from(film.cover_color.b()),
                    i32::from(film.offline),
                    0.0_f64,
                ],
            )
            .map_err(|e| format!("Upsert film failed: {e}"))?;
        }

        for show in &lib.shows {
            for season in &show.seasons {
                for ep in &season.episodes {
                    let st = stamps.get(&ep.file_path);
                    tx.execute(
                        upsert_sql,
                        params![
                            "episode",
                            ep.file_path,
                            st.map(|s| s.size as i64).unwrap_or(0),
                            st.map(|s| s.mtime).unwrap_or(0),
                            ep.title,
                            i64::from(show.year),
                            "",
                            show.title,
                            show.genre,
                            i64::from(ep.season_num),
                            i64::from(ep.episode_num),
                            i64::from(ep.duration_mins) * 60,
                            "VIDEO",
                            ep.synopsis,
                            i64::from(show.cover_color.r()),
                            i64::from(show.cover_color.g()),
                            i64::from(show.cover_color.b()),
                            0i32,
                            0.0_f64,
                        ],
                    )
                    .map_err(|e| format!("Upsert episode failed: {e}"))?;
                }
            }
        }

        for track in &lib.tracks {
            let st = stamps.get(&track.file_path);
            tx.execute(
                upsert_sql,
                params![
                    "track",
                    track.file_path,
                    st.map(|s| s.size as i64).unwrap_or(0),
                    st.map(|s| s.mtime).unwrap_or(0),
                    track.title,
                    2024i64,
                    track.artist,
                    track.album,
                    track.genre,
                    1i64,
                    i64::from(track.track_no),
                    i64::from(track.duration_secs),
                    track.format,
                    "",
                    i64::from(track.cover_color.r()),
                    i64::from(track.cover_color.g()),
                    i64::from(track.cover_color.b()),
                    0i32,
                    f64::from(track.replay_gain_db),
                ],
            )
            .map_err(|e| format!("Upsert track failed: {e}"))?;
        }

        tx.commit()
            .map_err(|e| format!("Commit sync failed: {e}"))?;
        Ok(())
    }

    pub fn load_library(&self) -> Result<LibraryData, String> {
        let folders = self.load_folders()?;
        let mut films = Vec::new();
        let mut shows_map: ShowGroupMap = BTreeMap::new();
        let mut tracks = Vec::new();
        let mut albums_map: AlbumGroupMap = BTreeMap::new();

        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, file_path, title, year, creator, album_or_show, genre,
                        season_num, episode_or_track_num, duration_secs, format_label,
                        synopsis, cover_r, cover_g, cover_b, progress, watched, liked, offline, replay_gain_db
                 FROM media_items
                 ORDER BY id",
            )
            .map_err(|e| format!("Prepare load_library failed: {e}"))?;

        let rows = stmt
            .query_map([], |r| {
                let id: i64 = r.get(0)?;
                let kind: String = r.get(1)?;
                let file_path: String = r.get(2)?;
                let title: String = r.get(3)?;
                let year: i64 = r.get(4)?;
                let creator: String = r.get(5)?;
                let album_or_show: String = r.get(6)?;
                let genre: String = r.get(7)?;
                let season_num: i64 = r.get(8)?;
                let ep_or_track: i64 = r.get(9)?;
                let duration_secs: i64 = r.get(10)?;
                let format_label: String = r.get(11)?;
                let synopsis: String = r.get(12)?;
                let cr: i64 = r.get(13)?;
                let cg: i64 = r.get(14)?;
                let cb: i64 = r.get(15)?;
                let progress: Option<f64> = r.get(16)?;
                let watched: i32 = r.get(17)?;
                let liked: i32 = r.get(18)?;
                let offline: i32 = r.get(19)?;
                let rg: f64 = r.get(20)?;
                Ok((
                    id as u64,
                    kind,
                    file_path,
                    title,
                    year as u16,
                    creator,
                    album_or_show,
                    genre,
                    season_num as u16,
                    ep_or_track as u16,
                    duration_secs.max(0) as u32,
                    format_label,
                    synopsis,
                    Color32::from_rgb(cr as u8, cg as u8, cb as u8),
                    progress.map(|p| p as f32),
                    watched != 0,
                    liked != 0,
                    offline != 0,
                    rg as f32,
                ))
            })
            .map_err(|e| format!("Query media_items failed: {e}"))?;

        for row in rows {
            let (
                id,
                kind,
                file_path,
                title,
                year,
                creator,
                album_or_show,
                genre,
                season_num,
                ep_or_track,
                duration_secs,
                format_label,
                synopsis,
                cover_color,
                progress,
                watched,
                liked,
                offline,
                replay_gain_db,
            ) = row.map_err(|e| format!("Media row error: {e}"))?;

            match kind.as_str() {
                "film" => films.push(Film {
                    id,
                    file_path,
                    title,
                    year,
                    director: creator,
                    duration_mins: (duration_secs / 60) as u16,
                    resolution: format_label,
                    genre,
                    synopsis,
                    cover_color,
                    progress,
                    liked,
                    offline,
                }),
                "episode" => {
                    let entry = shows_map
                        .entry(album_or_show)
                        .or_insert_with(|| (cover_color, year, genre, BTreeMap::new()));
                    entry.3.entry(season_num).or_default().push(Episode {
                        id,
                        file_path,
                        season_num,
                        episode_num: ep_or_track,
                        title,
                        duration_mins: (duration_secs / 60) as u16,
                        watched,
                        progress,
                        synopsis,
                    });
                }
                _ => {
                    let album_key = (album_or_show.clone(), creator.clone());
                    let entry = albums_map
                        .entry(album_key)
                        .or_insert_with(|| (year, genre.clone(), cover_color, Vec::new()));
                    entry.3.push(id);
                    tracks.push(Track {
                        id,
                        file_path,
                        title,
                        artist: creator,
                        album: album_or_show,
                        track_no: ep_or_track,
                        duration_secs,
                        format: format_label,
                        genre,
                        cover_color,
                        liked,
                        replay_gain_db,
                        lrc_lines: Vec::new(),
                    });
                }
            }
        }

        let shows = shows_map
            .into_iter()
            .enumerate()
            .map(|(idx, (title, (cover_color, year, genre, seasons_map)))| {
                let seasons = seasons_map
                    .into_iter()
                    .map(|(number, mut episodes)| {
                        episodes.sort_by_key(|e| e.episode_num);
                        Season { number, episodes }
                    })
                    .collect();
                Show {
                    id: 100 + idx as u64,
                    title,
                    year,
                    genre,
                    synopsis: String::new(),
                    cover_color,
                    liked: false,
                    seasons,
                }
            })
            .collect();

        let albums = albums_map
            .into_iter()
            .enumerate()
            .map(
                |(idx, ((title, artist), (year, genre, cover_color, track_ids)))| Album {
                    id: 300 + idx as u64,
                    title,
                    artist,
                    year,
                    genre,
                    cover_color,
                    liked: false,
                    track_ids,
                },
            )
            .collect();

        let playlists = self.load_playlists()?;

        Ok(LibraryData {
            folders,
            films,
            shows,
            albums,
            tracks,
            playlists,
        })
    }

    pub fn load_playlists(&self) -> Result<Vec<Playlist>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, description, cover_r, cover_g, cover_b FROM playlists ORDER BY id")
            .map_err(|e| format!("Prepare playlists failed: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)? as u64,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    Color32::from_rgb(
                        r.get::<_, i64>(3)? as u8,
                        r.get::<_, i64>(4)? as u8,
                        r.get::<_, i64>(5)? as u8,
                    ),
                ))
            })
            .map_err(|e| format!("Query playlists failed: {e}"))?;

        let mut out = Vec::new();
        for row in rows {
            let (id, name, description, cover_color) =
                row.map_err(|e| format!("Playlist row error: {e}"))?;
            let mut item_stmt = self
                .conn
                .prepare(
                    "SELECT title, subtitle, duration_label, is_video
                     FROM playlist_items WHERE playlist_id = ?1 ORDER BY position",
                )
                .map_err(|e| format!("Prepare playlist_items failed: {e}"))?;
            let item_rows = item_stmt
                .query_map(params![id as i64], |r| {
                    Ok(PlaylistEntry {
                        title: r.get(0)?,
                        subtitle: r.get(1)?,
                        duration_label: r.get(2)?,
                        is_video: r.get::<_, i32>(3)? != 0,
                    })
                })
                .map_err(|e| format!("Query playlist_items failed: {e}"))?;
            let mut items = Vec::new();
            for ir in item_rows {
                items.push(ir.map_err(|e| format!("Item row error: {e}"))?);
            }
            out.push(Playlist {
                id,
                name,
                description,
                cover_color,
                items,
            });
        }
        Ok(out)
    }

    pub fn set_liked(&self, file_path: &str, liked: bool) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE media_items SET liked = ?1 WHERE file_path = ?2",
                params![i32::from(liked), file_path],
            )
            .map_err(|e| format!("Update liked failed: {e}"))?;
        Ok(())
    }

    pub fn set_watched(&self, file_path: &str, watched: bool) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE media_items SET watched = ?1 WHERE file_path = ?2",
                params![i32::from(watched), file_path],
            )
            .map_err(|e| format!("Update watched failed: {e}"))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn set_progress(&self, file_path: &str, progress: Option<f32>) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE media_items SET progress = ?1 WHERE file_path = ?2",
                params![progress.map(f64::from), file_path],
            )
            .map_err(|e| format!("Update progress failed: {e}"))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn update_metadata(
        &self,
        file_path: &str,
        title: &str,
        creator: &str,
        year: u16,
        genre: &str,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE media_items SET title = ?1, creator = ?2, year = ?3, genre = ?4 WHERE file_path = ?5",
                params![title, creator, i64::from(year), genre, file_path],
            )
            .map_err(|e| format!("Update metadata failed: {e}"))?;
        Ok(())
    }

    /// Instant FTS5 search returning matching `file_path`s ranked by BM25.
    #[allow(dead_code)]
    pub fn search_fts(&self, query: &str) -> Result<Vec<String>, String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        // Prefix-match each token safely by stripping FTS5 operators
        let tokens: Vec<String> = trimmed
            .split_whitespace()
            .map(|t| {
                let clean: String = t.chars().filter(|c| c.is_alphanumeric()).collect();
                if clean.is_empty() {
                    String::new()
                } else {
                    format!("{clean}*")
                }
            })
            .filter(|s| !s.is_empty())
            .collect();
        if tokens.is_empty() {
            return Ok(Vec::new());
        }
        let fts_query = tokens.join(" ");
        let mut stmt = self
            .conn
            .prepare(
                "SELECT m.file_path
                 FROM media_fts f
                 JOIN media_items m ON m.id = f.rowid
                 WHERE media_fts MATCH ?1
                 ORDER BY bm25(media_fts)
                 LIMIT 200",
            )
            .map_err(|e| format!("Prepare FTS search failed: {e}"))?;
        let rows = stmt
            .query_map(params![fts_query], |r| r.get::<_, String>(0))
            .map_err(|e| format!("Run FTS search failed: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("FTS row error: {e}"))?);
        }
        Ok(out)
    }

    #[allow(dead_code)]
    pub fn create_playlist(&mut self, name: &str, color: Color32) -> Result<u64, String> {
        self.conn
            .execute(
                "INSERT INTO playlists(name, description, cover_r, cover_g, cover_b)
                 VALUES (?1, 'Custom local playlist.', ?2, ?3, ?4)",
                params![
                    name,
                    i64::from(color.r()),
                    i64::from(color.g()),
                    i64::from(color.b()),
                ],
            )
            .map_err(|e| format!("Create playlist failed: {e}"))?;
        Ok(self.conn.last_insert_rowid() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_and_fts_search_work() {
        let mut db = Database::open_in_memory().expect("open in-memory db");
        let lib = LibraryData {
            folders: vec![FolderEntry {
                path: "/tmp/cinema".to_owned(),
                kind: FolderKind::Video,
                excluded: false,
                item_count: 1,
                last_scan: "Now".to_owned(),
                offline: false,
            }],
            films: vec![Film {
                id: 1,
                file_path: "/tmp/cinema/In the Mood for Love (2000).mkv".to_owned(),
                title: "In the Mood for Love".to_owned(),
                year: 2000,
                director: "Wong Kar-wai".to_owned(),
                duration_mins: 98,
                resolution: "MKV".to_owned(),
                genre: "Drama".to_owned(),
                synopsis: String::new(),
                cover_color: Color32::from_rgb(132, 42, 38),
                progress: None,
                liked: false,
                offline: false,
            }],
            shows: vec![],
            albums: vec![],
            tracks: vec![],
            playlists: vec![],
        };
        let mut stamps = HashMap::new();
        stamps.insert(
            "/tmp/cinema/In the Mood for Love (2000).mkv".to_owned(),
            FileStamp {
                size: 1024,
                mtime: 1_700_000_000,
            },
        );
        db.sync_scanned_library(&lib, &stamps).expect("sync");
        db.set_liked("/tmp/cinema/In the Mood for Love (2000).mkv", true)
            .expect("like");
        db.set_progress("/tmp/cinema/In the Mood for Love (2000).mkv", Some(0.5))
            .expect("progress");

        let loaded = db.load_library().expect("load");
        assert_eq!(loaded.films.len(), 1);
        assert!(loaded.films[0].liked);
        assert_eq!(loaded.films[0].progress, Some(0.5));

        let hits = db.search_fts("Mood").expect("fts");
        assert_eq!(hits.len(), 1);
    }
}
