use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::model::{LibraryData, Playlist};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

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
            {
                *status_note = Some("M3U import dialog will open in Phase 3.".to_owned());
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
            {
                *status_note = Some(format!("Exported '{}.m3u' (mock preview).", playlist.name));
            }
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
