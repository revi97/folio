use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::model::{LibraryData, Playlist, PlaylistEntry};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

pub fn parse_m3u(contents: &str) -> Vec<PlaylistEntry> {
    let mut items = Vec::new();
    let mut pending_title: Option<String> = None;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "#EXTM3U" {
            continue;
        }
        if let Some(info) = trimmed.strip_prefix("#EXTINF:") {
            let title = info
                .split_once(',')
                .map(|(_, t)| t.trim().to_owned())
                .unwrap_or_else(|| info.to_owned());
            pending_title = Some(title);
        } else if !trimmed.starts_with('#') {
            let path = std::path::Path::new(trimmed);
            let fallback = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_owned();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let is_video = matches!(
                ext.as_str(),
                "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "ts" | "wmv"
            );
            items.push(PlaylistEntry {
                title: pending_title.take().unwrap_or(fallback),
                subtitle: trimmed.to_owned(),
                duration_label: String::new(),
                is_video,
            });
        }
    }
    items
}

pub fn format_m3u(playlist: &Playlist) -> String {
    let mut out = String::from("#EXTM3U\n");
    for item in &playlist.items {
        out.push_str(&format!("#EXTINF:-1,{}\n{}\n", item.title, item.subtitle));
    }
    out
}

pub fn render_playlists(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &mut LibraryData,
    screen_state: ScreenState,
    new_playlist_name: &mut String,
    status_note: &mut Option<String>,
    actions: &mut Vec<UiAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Playlists")
                .font(typography::display(28.0))
                .color(t.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Import M3U")
                            .font(typography::body(12.5))
                            .color(t.text),
                    )
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(8)),
                )
                .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("M3U Playlist", &["m3u", "m3u8"])
                    .pick_file()
            {
                match std::fs::read_to_string(&path) {
                    Ok(content) => {
                        let items = parse_m3u(&content);
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Imported Playlist")
                            .to_owned();
                        let next_id = lib.playlists.iter().map(|p| p.id).max().unwrap_or(400) + 1;
                        let count = items.len();
                        lib.playlists.push(Playlist {
                            id: next_id,
                            name: name.clone(),
                            description: format!("Imported from {}", path.display()),
                            cover_color: t.accent,
                            items,
                        });
                        *status_note = Some(format!("Imported '{name}' ({count} items)."));
                    }
                    Err(e) => {
                        *status_note = Some(format!("Failed to read M3U: {e}"));
                    }
                }
            }
        });
    });
    ui.add_space(8.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "No playlists yet",
            "Create a playlist or import an .m3u file from your library.",
            Some("Back to Home"),
        ) {
            actions.push(UiAction::Navigate(Screen::Home));
        }
        return;
    }

    // Create new playlist row
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(new_playlist_name)
                .hint_text("New playlist name...")
                .desired_width(240.0),
        );
        if ui
            .add(
                egui::Button::new(
                    RichText::new("+ Create")
                        .font(typography::body(13.0))
                        .color(t.on_accent),
                )
                .fill(t.accent)
                .corner_radius(CornerRadius::same(8)),
            )
            .clicked()
            && !new_playlist_name.trim().is_empty()
        {
            let next_id = lib.playlists.iter().map(|p| p.id).max().unwrap_or(400) + 1;
            lib.playlists.push(Playlist {
                id: next_id,
                name: new_playlist_name.trim().to_owned(),
                description: "Custom local playlist.".to_owned(),
                cover_color: t.accent,
                items: vec![],
            });
            new_playlist_name.clear();
        }
    });

    if let Some(note) = status_note {
        ui.add_space(6.0);
        ui.label(
            RichText::new(note.as_str())
                .font(typography::body(12.5))
                .color(t.accent),
        );
    }

    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(18.0, 14.0);
        for pl in &lib.playlists {
            let sub = format!("{} items", pl.items.len());
            let resp = media_card(
                ui,
                t,
                168.0,
                CardSpec {
                    title: &pl.name,
                    subtitle: &sub,
                    badge: Some("M3U"),
                    cover_color: pl.cover_color,
                    progress: None,
                    liked: false,
                    offline: false,
                    aspect: CardAspect::Square,
                },
            );
            if resp.clicked() {
                actions.push(UiAction::OpenDetail(DetailTarget::Playlist(pl.id)));
            }
        }
    });
}

pub fn render_playlist_detail(
    ui: &mut Ui,
    t: &ThemeTokens,
    playlist: &mut Playlist,
    status_note: &mut Option<String>,
    actions: &mut Vec<UiAction>,
) {
    if ui
        .add(
            egui::Button::new(
                RichText::new("← Back to Playlists")
                    .font(typography::body(13.0))
                    .color(t.text),
            )
            .fill(t.card)
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(8)),
        )
        .clicked()
    {
        actions.push(UiAction::CloseDetail);
    }

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        let (art_rect, _) = ui.allocate_exact_size(egui::vec2(150.0, 150.0), egui::Sense::hover());
        paint_typographic_cover(
            ui.painter(),
            art_rect,
            CornerRadius::same(10),
            &playlist.name,
            playlist.cover_color,
            t,
        );
        ui.add_space(20.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new("PLAYLIST")
                    .font(typography::body(11.0))
                    .color(t.accent)
                    .strong(),
            );
            ui.label(
                RichText::new(&playlist.name)
                    .font(typography::display(28.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new(&playlist.description)
                    .font(typography::body(14.0))
                    .color(t.text_muted),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if let Some(first) = playlist.items.first()
                    && ui
                        .add(
                            egui::Button::new(
                                RichText::new("▶ Play First")
                                    .font(typography::body(13.0))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                {
                    actions.push(UiAction::OpenMediaFile(std::path::PathBuf::from(
                        &first.subtitle,
                    )));
                }
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Export M3U")
                                .font(typography::body(13.0))
                                .color(t.text),
                        )
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}.m3u", playlist.name))
                        .save_file()
                {
                    match std::fs::write(&path, format_m3u(playlist)) {
                        Ok(()) => {
                            *status_note = Some(format!("Exported '{}'.", path.display()));
                        }
                        Err(e) => {
                            *status_note = Some(format!("Export failed: {e}"));
                        }
                    }
                }
            });
        });
    });

    ui.add_space(18.0);
    let len = playlist.items.len();
    let mut swap_indices: Option<(usize, usize)> = None;
    for (idx, item) in playlist.items.iter().enumerate() {
        egui::Frame::NONE
            .fill(t.card)
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{:02}", idx + 1))
                            .font(typography::mono(12.5))
                            .color(t.text_muted),
                    );
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&item.title)
                                .font(typography::body(14.0))
                                .color(t.text)
                                .strong(),
                        );
                        ui.label(
                            RichText::new(&item.subtitle)
                                .font(typography::body(12.0))
                                .color(t.text_muted),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("▶ Play")
                                        .font(typography::body(12.0))
                                        .color(t.on_accent),
                                )
                                .fill(t.accent)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            actions.push(UiAction::OpenMediaFile(std::path::PathBuf::from(
                                &item.subtitle,
                            )));
                        }
                        if idx + 1 < len && ui.small_button("↓").clicked() {
                            swap_indices = Some((idx, idx + 1));
                        }
                        if idx > 0 && ui.small_button("↑").clicked() {
                            swap_indices = Some((idx, idx - 1));
                        }
                        ui.label(
                            RichText::new(&item.duration_label)
                                .font(typography::mono(12.0))
                                .color(t.text_muted),
                        );
                    });
                });
            });
        ui.add_space(6.0);
    }
    if let Some((a, b)) = swap_indices {
        playlist.items.swap(a, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3u_roundtrip_works() {
        let pl = Playlist {
            id: 1,
            name: "Mix".to_owned(),
            description: String::new(),
            cover_color: egui::Color32::BLACK,
            items: vec![PlaylistEntry {
                title: "Blue in Green".to_owned(),
                subtitle: "/music/blue.flac".to_owned(),
                duration_label: "5:27".to_owned(),
                is_video: false,
            }],
        };
        let m3u = format_m3u(&pl);
        let parsed = parse_m3u(&m3u);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Blue in Green");
        assert_eq!(parsed[0].subtitle, "/music/blue.flac");
    }
}
