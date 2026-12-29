use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::model::{LibraryData, format_duration_secs};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

pub fn render_search(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    query: &mut String,
    fts_matches: Option<&std::collections::HashSet<String>>,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Search")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(10.0);

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(query)
                .hint_text("Search films, shows, albums, artists, tracks...")
                .desired_width(420.0),
        );
        if !query.is_empty() && ui.button("Clear").clicked() {
            query.clear();
        }
    });
    ui.add_space(16.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "Search unavailable",
            "Index is not ready yet. Check your library folders in Settings.",
            Some("Open Settings"),
        ) {
            actions.push(UiAction::Navigate(Screen::Settings));
        }
        return;
    }

    let q = query.trim().to_lowercase();
    let films: Vec<_> = lib
        .films
        .iter()
        .filter(|f| {
            if let Some(hits) = fts_matches
                && !q.is_empty()
            {
                return hits.contains(&f.file_path);
            }
            q.is_empty()
                || f.title.to_lowercase().contains(&q)
                || f.director.to_lowercase().contains(&q)
                || f.genre.to_lowercase().contains(&q)
        })
        .collect();
    let albums: Vec<_> = lib
        .albums
        .iter()
        .filter(|a| {
            q.is_empty()
                || a.title.to_lowercase().contains(&q)
                || a.artist.to_lowercase().contains(&q)
        })
        .collect();
    let tracks: Vec<_> = lib
        .tracks
        .iter()
        .filter(|tr| {
            if let Some(hits) = fts_matches
                && !q.is_empty()
            {
                return hits.contains(&tr.file_path);
            }
            q.is_empty()
                || tr.title.to_lowercase().contains(&q)
                || tr.artist.to_lowercase().contains(&q)
                || tr.album.to_lowercase().contains(&q)
        })
        .collect();

    if films.is_empty() && albums.is_empty() && tracks.is_empty() {
        render_state_card(
            ui,
            t,
            ScreenState::Empty,
            "No matching items",
            "Try another title, director, artist, or genre.",
            None,
        );
        return;
    }

    if !films.is_empty() {
        ui.label(
            RichText::new(format!("Films ({})", films.len()))
                .font(typography::display(18.0))
                .color(t.text),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(16.0, 12.0);
            for film in films {
                let sub = format!("{} • {}", film.director, film.year);
                if media_card(
                    ui,
                    t,
                    142.0,
                    CardSpec {
                        title: &film.title,
                        subtitle: &sub,
                        badge: Some(&film.resolution),
                        cover_color: film.cover_color,
                        progress: film.progress,
                        liked: film.liked,
                        offline: film.offline,
                        aspect: CardAspect::Poster,
                    },
                )
                .clicked()
                {
                    actions.push(UiAction::OpenDetail(DetailTarget::Film(film.id)));
                }
            }
        });
        ui.add_space(18.0);
    }

    if !albums.is_empty() {
        ui.label(
            RichText::new(format!("Albums ({})", albums.len()))
                .font(typography::display(18.0))
                .color(t.text),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(16.0, 12.0);
            for album in albums {
                let sub = format!("{} • {}", album.artist, album.year);
                if media_card(
                    ui,
                    t,
                    148.0,
                    CardSpec {
                        title: &album.title,
                        subtitle: &sub,
                        badge: Some(&album.genre),
                        cover_color: album.cover_color,
                        progress: None,
                        liked: album.liked,
                        offline: false,
                        aspect: CardAspect::Square,
                    },
                )
                .clicked()
                {
                    actions.push(UiAction::OpenDetail(DetailTarget::Album(album.id)));
                }
            }
        });
        ui.add_space(18.0);
    }

    if !tracks.is_empty() {
        ui.label(
            RichText::new(format!("Tracks ({})", tracks.len()))
                .font(typography::display(18.0))
                .color(t.text),
        );
        ui.add_space(8.0);
        for track in tracks {
            egui::Frame::NONE
                .fill(t.card)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("▶")
                                        .font(typography::body(11.5))
                                        .color(t.on_accent),
                                )
                                .fill(t.accent)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            actions.push(UiAction::PlayTrack(track.id));
                        }
                        ui.label(
                            RichText::new(format!("{} — {}", track.title, track.artist))
                                .font(typography::body(13.5))
                                .color(t.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format_duration_secs(track.duration_secs))
                                    .font(typography::mono(12.0))
                                    .color(t.text_muted),
                            );
                        });
                    });
                });
            ui.add_space(6.0);
        }
    }
}
