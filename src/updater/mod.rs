//! Opt-in GitHub Releases update checker and downloader.
//! Network requests are only performed when explicitly requested by the user.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const GITHUB_LATEST_URL: &str = "https://api.github.com/repos/revi97/folio/releases/latest";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub html_url: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_size_bytes: u64,
    pub checksums_url: Option<String>,
}

/// Parses a semantic version string (`v0.1.9`, `0.1.10-rc1`) into `(major, minor, patch)`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw
        .trim()
        .strip_prefix('v')
        .or_else(|| raw.trim().strip_prefix('V'))
        .unwrap_or(raw.trim());
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` if `latest` is strictly newer than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn preferred_asset_names() -> &'static [&'static str] {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        &["Folio-macos-arm64.dmg"]
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        &["Folio-macos-x86_64.dmg"]
    }
    #[cfg(target_os = "windows")]
    {
        &[
            "Folio-Setup-x86_64.exe",
            "Folio-windows-x86_64.msi",
            "Folio-windows-x86_64-portable.zip",
        ]
    }
    #[cfg(target_os = "linux")]
    {
        &["amd64.deb", "Folio-linux-x86_64.tar.gz"]
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        &[]
    }
}

/// Picks the best release asset matching the current OS and architecture.
pub fn select_platform_asset(assets: &[serde_json::Value]) -> Option<(String, String, u64)> {
    for pref in preferred_asset_names() {
        for asset in assets {
            let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = asset
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let size = asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            if !name.is_empty() && !url.is_empty() && (name == *pref || name.ends_with(pref)) {
                return Some((name.to_owned(), url.to_owned(), size));
            }
        }
    }
    None
}

/// Extracts the expected lowercase SHA-256 hex digest for `target_name` from `SHA256SUMS.txt`.
pub fn parse_sha256sums(contents: &str, target_name: &str) -> Option<String> {
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == target_name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Checks GitHub Releases for a newer version of Folio (only called on explicit user request).
pub fn check_for_updates() -> Result<Option<ReleaseInfo>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    let resp = agent
        .get(GITHUB_LATEST_URL)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", &format!("folio/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Could not reach GitHub: {e}"))?;

    let body = resp
        .into_string()
        .map_err(|e| format!("Invalid response from GitHub: {e}"))?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("Could not parse release JSON: {e}"))?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Release tag missing from GitHub response.".to_owned())?
        .to_owned();
    let version = tag.trim_start_matches(['v', 'V']).to_owned();

    if !is_newer(&version, CURRENT_VERSION) {
        return Ok(None);
    }

    let html_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("https://github.com/revi97/folio/releases")
        .to_owned();
    let raw_notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let notes = if raw_notes.chars().count() > 600 {
        let truncated: String = raw_notes.chars().take(600).collect();
        format!("{truncated}...")
    } else {
        raw_notes.to_owned()
    };

    let assets = json
        .get("assets")
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let (asset_name, asset_url, asset_size_bytes) = match select_platform_asset(assets) {
        Some((n, u, s)) => (Some(n), Some(u), s),
        None => (None, None, 0),
    };
    let checksums_url = assets.iter().find_map(|a| {
        let name = a.get("name").and_then(|v| v.as_str())?;
        if name == "SHA256SUMS.txt" {
            a.get("browser_download_url")
                .and_then(|v| v.as_str())
                .map(str::to_owned)
        } else {
            None
        }
    });

    Ok(Some(ReleaseInfo {
        version,
        tag,
        html_url,
        notes,
        asset_name,
        asset_url,
        asset_size_bytes,
        checksums_url,
    }))
}

fn download_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("folio").join("updates"))
            .unwrap_or_else(std::env::temp_dir)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|p| p.join("Downloads"))
            .filter(|p| p.exists())
            .unwrap_or_else(std::env::temp_dir)
    }
}

/// Downloads the approved release asset and verifies its SHA-256 against `SHA256SUMS.txt` when present.
/// Returns `(saved_path, checksum_verified)`.
pub fn download_update(info: &ReleaseInfo) -> Result<(PathBuf, bool), String> {
    let name = info
        .asset_name
        .as_deref()
        .ok_or_else(|| "No compatible installer found for this platform.".to_owned())?;
    let url = info
        .asset_url
        .as_deref()
        .ok_or_else(|| "Download URL missing from release.".to_owned())?;

    let dir = download_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create download folder: {e}"))?;
    let final_path = dir.join(name);
    let part_path = dir.join(format!("{name}.part"));

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(120))
        .build();

    let resp = agent
        .get(url)
        .set("User-Agent", &format!("folio/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&part_path)
        .map_err(|e| format!("Could not create temp file: {e}"))?;
    let mut buf = [0u8; 65536];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Download interrupted: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Disk write error: {e}"))?;
    }
    file.flush().map_err(|e| format!("Disk flush error: {e}"))?;
    drop(file);

    let mut checksum_ok = false;
    if let Some(sums_url) = info.checksums_url.as_deref()
        && let Ok(sums_resp) = agent
            .get(sums_url)
            .set("User-Agent", &format!("folio/{CURRENT_VERSION}"))
            .call()
        && let Ok(sums_text) = sums_resp.into_string()
        && let Some(expected) = parse_sha256sums(&sums_text, name)
    {
        let actual =
            sha256_file_hex(&part_path).map_err(|e| format!("Checksum read failed: {e}"))?;
        if actual != expected {
            let _ = std::fs::remove_file(&part_path);
            return Err(format!(
                "SHA-256 verification failed (expected {expected}, got {actual}). Download removed."
            ));
        }
        checksum_ok = true;
    }

    if final_path.exists() {
        let _ = std::fs::remove_file(&final_path);
    }
    std::fs::rename(&part_path, &final_path)
        .map_err(|e| format!("Could not finalize downloaded file: {e}"))?;

    Ok((final_path, checksum_ok))
}

/// Launches the downloaded installer/DMG (or opens the containing folder on Linux).
pub fn launch_installer(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        // NSIS setup requires admin rights; CreateProcess fails with os error 740.
        // Start-Process -Verb RunAs triggers the standard Windows UAC prompt via ShellExecute.
        let escaped = path.to_string_lossy().replace('\'', "''");
        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Start-Process -FilePath '{escaped}' -Verb RunAs"),
            ])
            .spawn()
            .map_err(|e| format!("Failed to start installer: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Failed to open DMG: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        let target = path.parent().unwrap_or(path);
        std::process::Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to open download folder: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = path;
        Err("Unsupported platform for installer launch.".to_owned())
    }
}

/// Opens a URL in the user's default browser.
pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

// --- Pure safe Rust SHA-256 (FIPS 180-4) ---

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            h: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let b = i * 4;
            *word = u32::from_be_bytes([block[b], block[b + 1], block[b + 2], block[b + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len += data.len() as u64;
        while !data.is_empty() {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
    }

    fn finalize_hex(mut self) -> String {
        let bit_len = self.total_len * 8;
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0x00]);
        }
        // Adjust total_len back (already updated inside update calls above isn't used below)
        let len_bytes = bit_len.to_be_bytes();
        self.buf[56..64].copy_from_slice(&len_bytes);
        let block = self.buf;
        self.compress(&block);
        let mut out = String::with_capacity(64);
        for word in self.h {
            out.push_str(&format!("{word:08x}"));
        }
        out
    }
}

pub fn sha256_file_hex(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize_hex())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_multi_digit_patch() {
        assert_eq!(parse_semver("v0.1.10"), Some((0, 1, 10)));
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(!is_newer("v0.1.9", "0.1.9"));
        assert!(!is_newer("v0.1.8", "0.1.9"));
        assert!(is_newer("1.0.0", "0.9.99"));
    }

    #[test]
    fn parses_sha256sums_correctly() {
        let sums = "0301826f2828800d5ca31b6806bbac1aef09d4cfbe3a171b069d3126d5901f57  Folio-Setup-x86_64.exe\n\
                    debbff4b7485b5e32b03400ae53a9df246f7c7b2ef5a6564b19602570a0f5faa *Folio-macos-arm64.dmg\n";
        assert_eq!(
            parse_sha256sums(sums, "Folio-macos-arm64.dmg").as_deref(),
            Some("debbff4b7485b5e32b03400ae53a9df246f7c7b2ef5a6564b19602570a0f5faa")
        );
        assert_eq!(parse_sha256sums(sums, "missing.dmg"), None);
    }

    #[test]
    fn sha256_matches_nist_abc_vector() {
        let mut h = Sha256::new();
        h.update(b"abc");
        assert_eq!(
            h.finalize_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
