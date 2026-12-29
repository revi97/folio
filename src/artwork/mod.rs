use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{ColorImage, TextureHandle, TextureId, TextureOptions};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtworkKind {
    Video,
    Music,
}

impl ArtworkKind {
    fn tag(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Music => "music",
        }
    }
}

/// Returns the local disk cache directory for fetched thumbnails.
pub fn cache_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Caches")
            .join("folio")
            .join("artwork");
    }
    #[cfg(target_os = "windows")]
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("folio").join("artwork");
    }
    std::env::temp_dir().join("folio_artwork")
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

pub fn cached_path(kind: ArtworkKind, title: &str) -> PathBuf {
    let key = format!("{}_{}.img", kind.tag(), fnv1a_hex(&title.to_lowercase()));
    cache_dir().join(key)
}

fn miss_path(kind: ArtworkKind, title: &str) -> PathBuf {
    let key = format!("{}_{}.miss", kind.tag(), fnv1a_hex(&title.to_lowercase()));
    cache_dir().join(key)
}

/// Check if a cached thumbnail already exists on disk (instant, offline).
pub fn get_cached(kind: ArtworkKind, title: &str) -> Option<PathBuf> {
    let path = cached_path(kind, title);
    if path.is_file()
        && std::fs::metadata(&path)
            .map(|m| m.len() > 0)
            .unwrap_or(false)
    {
        Some(path)
    } else {
        None
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn clean_search_query(raw: &str) -> String {
    // Strip parenthetical years like "(2025)" or "(MAANG)" for cleaner search hits
    let mut out = String::new();
    let mut depth = 0usize;
    for ch in raw.chars() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(2))
        .user_agent("Folio/0.1 (local-media-player; keyless-artwork)")
        .build()
}

fn download_image_bytes(agent: &ureq::Agent, url: &str) -> Option<Vec<u8>> {
    let resp = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(4 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .ok()?;
    // Verify it is a valid PNG or JPEG before caching
    image::load_from_memory(&bytes).ok()?;
    Some(bytes)
}

fn fetch_tvmaze(agent: &ureq::Agent, query: &str) -> Option<String> {
    let url = format!(
        "https://api.tvmaze.com/singlesearch/shows?q={}",
        url_encode(query)
    );
    let text = agent.get(&url).call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    json.get("image")
        .and_then(|img| img.get("medium").or_else(|| img.get("original")))
        .and_then(|v| v.as_str())
        .map(ToOwned::to_owned)
}

fn fetch_cover_art_archive(agent: &ureq::Agent, query: &str) -> Option<String> {
    let mb_url = format!(
        "https://musicbrainz.org/ws/2/release-group/?query={}&limit=1&fmt=json",
        url_encode(query)
    );
    let text = agent.get(&mb_url).call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mbid = json
        .get("release-groups")?
        .as_array()?
        .first()?
        .get("id")?
        .as_str()?;
    Some(format!(
        "https://coverartarchive.org/release-group/{mbid}/front-500"
    ))
}

fn fetch_wikimedia_commons(agent: &ureq::Agent, query: &str) -> Option<String> {
    let url = format!(
        "https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrnamespace=6&gsrlimit=3&gsrsearch={}&prop=imageinfo&iiprop=url&iiurlwidth=400&format=json",
        url_encode(query)
    );
    let text = agent.get(&url).call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let pages = json.get("query")?.get("pages")?.as_object()?;
    for page in pages.values() {
        if let Some(thumb) = page
            .get("imageinfo")
            .and_then(|arr| arr.as_array())
            .and_then(|arr| arr.first())
            .and_then(|info| info.get("thumburl").or_else(|| info.get("url")))
            .and_then(|u| u.as_str())
        {
            let lower = thumb.to_ascii_lowercase();
            if lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".png")
                || lower.contains("/thumb/")
            {
                return Some(thumb.to_owned());
            }
        }
    }
    None
}

fn extract_embedded_audio_art(audio_path: &Path, out_path: &Path) -> Option<PathBuf> {
    use lofty::prelude::TaggedFileExt;
    let tagged = lofty::read_from_path(audio_path).ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let pic = tag.pictures().first()?;
    let data = pic.data();
    image::load_from_memory(data).ok()?;
    if std::fs::write(out_path, data).is_ok() {
        Some(out_path.to_path_buf())
    } else {
        None
    }
}

fn find_local_sidecar(media_path: &Path) -> Option<PathBuf> {
    let dir = if media_path.is_dir() {
        media_path
    } else {
        media_path.parent()?
    };
    for name in [
        "poster.jpg",
        "poster.png",
        "cover.jpg",
        "cover.png",
        "folder.jpg",
        "folder.png",
        "thumbnail.jpg",
        "thumbnail.png",
    ] {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn find_ffmpeg() -> &'static str {
    for candidate in [
        "/opt/homebrew/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "ffmpeg",
    ] {
        if candidate == "ffmpeg" || Path::new(candidate).is_file() {
            return candidate;
        }
    }
    "ffmpeg"
}

fn grab_video_frame(video_path: &Path, out_path: &Path) -> Option<PathBuf> {
    let ffmpeg = find_ffmpeg();
    for ts in ["00:00:02", "00:00:00"] {
        let status = std::process::Command::new(ffmpeg)
            .args([
                "-y",
                "-ss",
                ts,
                "-i",
                &video_path.to_string_lossy(),
                "-vframes",
                "1",
                "-vf",
                "scale=480:-1",
                "-c:v",
                "mjpeg",
                "-f",
                "image2",
                &out_path.to_string_lossy(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .ok()?;
        if status.success()
            && out_path.is_file()
            && std::fs::metadata(out_path)
                .map(|m| m.len() > 0)
                .unwrap_or(false)
        {
            return Some(out_path.to_path_buf());
        }
    }
    None
}

/// Fetch artwork for `title` from keyless online sources first (when enabled),
/// falling back to embedded/sidecar art or a video frame grab only if online lookup fails.
pub fn fetch_and_cache(
    kind: ArtworkKind,
    title: &str,
    artist: Option<&str>,
    media_path: Option<&str>,
    allow_online: bool,
) -> Option<PathBuf> {
    if let Some(existing) = get_cached(kind, title) {
        return Some(existing);
    }

    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let out = cached_path(kind, title);

    // 1. Try keyless online sources first (TVmaze, Cover Art Archive, Wikimedia Commons)
    if allow_online && !miss_path(kind, title).is_file() {
        let clean = clean_search_query(title);
        let query = match artist {
            Some(a) if a != "Various Artists" && a != "Unknown Artist" => format!("{clean} {a}"),
            _ => clean.clone(),
        };
        if !query.trim().is_empty() {
            let agent = http_agent();
            std::thread::sleep(Duration::from_millis(350));

            let short_query = clean
                .split(['-', ':'])
                .next()
                .map(str::trim)
                .filter(|s| s.len() >= 3 && *s != clean)
                .map(ToOwned::to_owned);

            let img_url = match kind {
                ArtworkKind::Video => fetch_tvmaze(&agent, &query)
                    .or_else(|| fetch_wikimedia_commons(&agent, &query))
                    .or_else(|| {
                        short_query
                            .as_deref()
                            .and_then(|sq| fetch_wikimedia_commons(&agent, sq))
                    }),
                ArtworkKind::Music => fetch_cover_art_archive(&agent, &query)
                    .or_else(|| fetch_wikimedia_commons(&agent, &query)),
            };

            if let Some(url) = img_url
                && let Some(bytes) = download_image_bytes(&agent, &url)
                && std::fs::write(&out, &bytes).is_ok()
            {
                return Some(out);
            }
            let _ = std::fs::write(miss_path(kind, title), b"0");
        }
    }

    // 2. Fallback: embedded audio cover art (lofty) for music files
    if kind == ArtworkKind::Music
        && let Some(mp) = media_path
        && let Some(embedded) = extract_embedded_audio_art(Path::new(mp), &out)
    {
        return Some(embedded);
    }

    // 3. Fallback: local sidecar image (poster.jpg, cover.jpg, folder.jpg)
    if let Some(mp) = media_path
        && let Some(sidecar) = find_local_sidecar(Path::new(mp))
        && std::fs::copy(&sidecar, &out).is_ok()
    {
        return Some(out);
    }

    // 4. Fallback: video frame grab from first video file (only if online failed)
    if kind == ArtworkKind::Video
        && let Some(mp) = media_path
        && let Some(grabbed) = grab_video_frame(Path::new(mp), &out)
    {
        return Some(grabbed);
    }

    None
}

#[derive(Clone, Default)]
struct SharedArtworkMap(Arc<Mutex<HashMap<String, TextureHandle>>>);

/// Decode an image file into an `egui::ColorImage` (safe to run on a background thread).
pub fn decode_color_image(path: &Path) -> Option<ColorImage> {
    let bytes = std::fs::read(path).ok()?;
    let dyn_img = image::load_from_memory(&bytes).ok()?;
    let rgba = dyn_img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// Upload a pre-decoded `ColorImage` to `egui` and register it under `title`.
pub fn register_color_image(ctx: &egui::Context, title: &str, color_img: ColorImage) {
    let tex = ctx.load_texture(format!("art_{title}"), color_img, TextureOptions::LINEAR);
    let map = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<SharedArtworkMap>(egui::Id::new("folio_artwork_map"))
            .clone()
    });
    if let Ok(mut guard) = map.0.lock() {
        guard.insert(title.to_owned(), tex);
    }
}

/// Load an image file from disk and register it in egui's context cache under `title`.
#[allow(dead_code)]
pub fn register_texture_from_path(ctx: &egui::Context, title: &str, path: &Path) {
    if let Some(img) = decode_color_image(path) {
        register_color_image(ctx, title, img);
    }
}

/// Look up a pre-loaded thumbnail texture for `title`.
pub fn lookup_texture(ctx: &egui::Context, title: &str) -> Option<TextureId> {
    let map = ctx.data(|d| d.get_temp::<SharedArtworkMap>(egui::Id::new("folio_artwork_map")))?;
    let guard = map.0.lock().ok()?;
    guard.get(title).map(TextureHandle::id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grabs_video_frame_for_local_course_when_online_misses() {
        let dir = std::env::temp_dir().join("folio_art_frame_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let out = dir.join("frame.img");
        let sample = Path::new(
            "/Users/revanth/Downloads/videos/[ WebToolTip.com ] Udemy - Music Production - Ableton Techno and Trance Mixing/~Get Your Files Here !/6. Lesson 5.mp4",
        );
        if sample.is_file() {
            let res = grab_video_frame(sample, &out);
            assert!(res.is_some(), "ffmpeg failed to grab frame");
            assert!(out.is_file());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
