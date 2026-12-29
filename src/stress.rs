use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use crate::db::Database;
use crate::model::{FolderEntry, FolderKind};
use crate::player::mpv_gl::MpvAudioPlayer;
use crate::scanner::scan_folders_incremental;

pub fn run_stress_suite() {
    let root = std::env::temp_dir().join("folio_phase4_stress");
    let _ = std::fs::remove_dir_all(&root);
    let media_dir = root.join("media_50k");
    let db_path = root.join("stress.db");
    let _ = std::fs::create_dir_all(&media_dir);

    println!("Generating 50,000 test media files...");
    for bucket in 0..50 {
        let dir = media_dir.join(format!("Series_{bucket:02}"));
        let _ = std::fs::create_dir_all(&dir);
        for item in 0..1000 {
            let p = dir.join(format!("Episode_{bucket:02}_{item:04}.mp4"));
            let _ = std::fs::write(p, b"");
        }
    }

    // Test 1: Scan 50,000 generated files
    let mut folders = vec![FolderEntry {
        path: media_dir.to_string_lossy().into_owned(),
        kind: FolderKind::Video,
        excluded: false,
        item_count: 0,
        last_scan: "Never".to_owned(),
        offline: false,
    }];
    let cancel = AtomicBool::new(false);
    let t0 = Instant::now();
    let (lib, stamps) =
        scan_folders_incremental(&mut folders, &HashMap::new(), &cancel).expect("scan 50k");
    let scan_walk_ms = t0.elapsed().as_millis();

    let mut db = Database::open(&db_path).expect("open stress db");
    let t_sync = Instant::now();
    db.sync_scanned_library(&lib, &stamps).expect("sync 50k");
    let sync_ms = t_sync.elapsed().as_millis();
    println!(
        "T1_SCAN_50K: items={} walk_ms={} db_sync_ms={} total_ms={}",
        folders[0].item_count,
        scan_walk_ms,
        sync_ms,
        scan_walk_ms + sync_ms
    );

    // Test 2: Rescan with no changes
    let existing_stamps = db.file_stamps().expect("stamps");
    let t_rescan = Instant::now();
    let _ = scan_folders_incremental(&mut folders, &existing_stamps, &cancel).expect("rescan");
    let rescan_ms = t_rescan.elapsed().as_millis();
    println!("T2_RESCAN_NOOP_MS: {rescan_ms}");

    // Test 4: Search 50k library via FTS5
    let t_search = Instant::now();
    let hits = db.search_fts("Episode_25").expect("search");
    let search_ms = t_search.elapsed().as_millis();
    println!("T4_SEARCH_50K_MS: {search_ms} hits={}", hits.len());

    // Test 5: Cold start load_library from SQLite
    drop(db);
    let t_cold = Instant::now();
    let db2 = Database::open(&db_path).expect("reopen stress db");
    let loaded = db2.load_library().expect("load 50k library");
    let cold_ms = t_cold.elapsed().as_millis();
    println!(
        "T5_COLD_START_MS: {cold_ms} shows={} films={}",
        loaded.shows.len(),
        loaded.films.len()
    );

    // Test 9: Corrupt, zero-byte, Unicode, and very long paths
    let edge_dir = root.join("edge_cases");
    let _ = std::fs::create_dir_all(&edge_dir);
    let _ = std::fs::write(
        edge_dir.join("corrupt_track.mp3"),
        b"NOT_AN_MP3_HEADER_0000",
    );
    let _ = std::fs::write(edge_dir.join("zero_byte.flac"), b"");
    let _ = std::fs::write(edge_dir.join("日本語_映画_🎬 (2024).mkv"), b"dummy");
    let long_name = format!("{}.mp4", "a".repeat(210));
    let _ = std::fs::write(edge_dir.join(long_name), b"dummy");
    let mut edge_folders = vec![FolderEntry {
        path: edge_dir.to_string_lossy().into_owned(),
        kind: FolderKind::Mixed,
        excluded: false,
        item_count: 0,
        last_scan: "Never".to_owned(),
        offline: false,
    }];
    let (edge_lib, _) =
        scan_folders_incremental(&mut edge_folders, &HashMap::new(), &cancel).expect("edge scan");
    println!(
        "T9_EDGE_PATHS: scanned={} films={} tracks={}",
        edge_folders[0].item_count,
        edge_lib.films.len(),
        edge_lib.tracks.len()
    );

    // Test 10: Disconnected drive during scan
    let mut missing_folders = vec![FolderEntry {
        path: root.join("unplugged_drive").to_string_lossy().into_owned(),
        kind: FolderKind::Video,
        excluded: false,
        item_count: 42,
        last_scan: "Yesterday".to_owned(),
        offline: false,
    }];
    let _ = scan_folders_incremental(&mut missing_folders, &HashMap::new(), &cancel);
    println!("T10_OFFLINE_DRIVE: offline={}", missing_folders[0].offline);

    // Test 11: Cancelled/aborted scan keeps DB intact
    let cancel_flag = AtomicBool::new(true);
    let aborted = scan_folders_incremental(&mut folders, &existing_stamps, &cancel_flag);
    let intact = db2.load_library().expect("db intact after abort");
    println!(
        "T11_ABORT_SCAN: aborted={} intact_shows={}",
        aborted.is_none(),
        intact.shows.len()
    );

    // Test 6 & 8: Switch files 500 times & seek rapidly 1,000 times on MpvAudioPlayer
    let sample_mp4 = media_dir.join("Series_00").join("Episode_00_0000.mp4");
    if let Ok(audio) = MpvAudioPlayer::new() {
        let p_str = sample_mp4.to_string_lossy().into_owned();
        let t_switch = Instant::now();
        for _ in 0..500 {
            let _ = audio.load_file(&p_str);
        }
        println!("T6_SWITCH_500_MS: {}", t_switch.elapsed().as_millis());

        let t_seek = Instant::now();
        for i in 0..1000 {
            audio.seek_absolute(f64::from(i % 10));
        }
        println!("T8_SEEK_1000_MS: {}", t_seek.elapsed().as_millis());
    }

    let _ = std::fs::remove_dir_all(&root);
}
