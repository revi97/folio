//! Windows-only file logger and panic hook (`%LOCALAPPDATA%\folio\logs\folio.log`).
//! On non-Windows platforms all functions compile to no-ops.

#[cfg(target_os = "windows")]
mod imp {
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    static LOG_FILE: OnceLock<Mutex<File>> = OnceLock::new();
    static START_TIME: OnceLock<Instant> = OnceLock::new();

    pub fn log_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("folio").join("logs").join("folio.log")
    }

    pub fn init() {
        let _ = START_TIME.get_or_init(Instant::now);
        let path = log_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Rotate if log exceeds 2 MB
        if let Ok(meta) = std::fs::metadata(&path)
            && meta.len() > 2 * 1024 * 1024
        {
            let _ = std::fs::rename(&path, path.with_extension("log.old"));
        }
        if let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = LOG_FILE.set(Mutex::new(file));
        }

        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            log(&format!("PANIC: {info}"));
            prev_hook(info);
        }));

        log("=== Folio Windows session started ===");
    }

    pub fn log(msg: &str) {
        let Some(mutex) = LOG_FILE.get() else {
            return;
        };
        let elapsed = START_TIME
            .get()
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0);
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut file) = mutex.lock() {
            let _ = writeln!(file, "[{epoch} +{elapsed:.3}s] {msg}");
            let _ = file.flush();
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    #[allow(dead_code)]
    pub fn init() {}

    #[allow(dead_code)]
    pub fn log(_msg: &str) {}
}

pub use imp::{init, log};
