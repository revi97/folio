use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::shelves::{horizontal_shelf, shelf_header};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::design::wash::paint_color_wash;
use crate::model::LibraryData;
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

pub fn render_home(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    actions: &mut Vec<UiAction>,
) {
    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "Welcome to Folio",
            "Add your local video or music folders to build a private, offline library.",
            Some("Add folders in Settings"),
        ) {
            actions.push(UiAction::Navigate(Screen::Settings));
        }
        return;
    }

    // Featured hero item
    if let Some(featured) = lib.films.first() {
        let hero_rect = ui.available_rect_before_wrap();
        paint_color_wash(ui, hero_rect, featured.cover_color, t);

        egui::Frame::NONE
            .fill(t.card)
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::symmetric(24, 20))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (art_rect, _) =
                        ui.allocate_exact_size(egui::vec2(126.0, 182.0), egui::Sense::hover());
                    paint_typographic_cover(
                        ui.painter(),
                        art_rect,
                        CornerRadius::same(8),
                        &featured.title,
                        featured.cover_color,
                        t,
                    );
                    ui.add_space(20.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("FEATURED TONIGHT")
                                .font(typography::body(11.0))
                                .color(t.accent)
                                .strong(),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&featured.title)
                                .font(typography::display(28.0))
                                .color(t.text),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} • {} • {} min • {}",
                                featured.director,
                                featured.year,
                                featured.duration_mins,
                                featured.resolution
                            ))
                            .font(typography::body(13.0))
                            .color(t.text_muted),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(&featured.synopsis)
                                .font(typography::body(14.0))
                                .color(t.text),
                        );
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            let play_btn = egui::Button::new(
                                RichText::new("▶  Resume Film")
                                    .font(typography::body(13.5))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8));
                            if ui.add(play_btn).clicked() {
                                actions.push(UiAction::PlayFilm(featured.id));
                            }

                            let info_btn = egui::Button::new(
                                RichText::new("Details")
                                    .font(typography::body(13.5))
                                    .color(t.text),
                            )
                            .fill(t.surface)
                            .stroke(Stroke::new(1.0_f32, t.rule))
                            .corner_radius(CornerRadius::same(8));
                            if ui.add(info_btn).clicked() {
                                actions.push(UiAction::OpenDetail(DetailTarget::Film(featured.id)));
                            }
                        });
                    });
                });
            });
    }

    ui.add_space(26.0);

    // Shelf 1: Continue Watching
    if shelf_header(ui, t, "Continue Watching", Some("All Films")) {
        actions.push(UiAction::Navigate(Screen::Films));
    }
    horizontal_shelf(ui, "shelf_continue", |ui| {
        for film in lib.films.iter().filter(|f| f.progress.is_some()) {
            let sub = format!("{} • {} min", film.year, film.duration_mins);
            let resp = media_card(
                ui,
                t,
                220.0,
                CardSpec {
                    title: &film.title,
                    subtitle: &sub,
                    badge: Some(&film.resolution),
                    cover_color: film.cover_color,
                    progress: film.progress,
                    liked: film.liked,
                    offline: film.offline,
                    aspect: CardAspect::Wide,
                },
            );
            if resp.clicked() {
                actions.push(UiAction::PlayFilm(film.id));
            }
        }
    });

    ui.add_space(22.0);

    // Shelf 2: Shows & Series
    if !lib.shows.is_empty() {
        if shelf_header(ui, t, "Shows & Series", Some("All Shows")) {
            actions.push(UiAction::Navigate(Screen::Shows));
        }
        horizontal_shelf(ui, "shelf_shows", |ui| {
            for show in &lib.shows {
                let total_eps: usize = show.seasons.iter().map(|s| s.episodes.len()).sum();
                let sub = format!("{} seasons • {} episodes", show.seasons.len(), total_eps);
                let resp = media_card(
                    ui,
                    t,
                    148.0,
                    CardSpec {
                        title: &show.title,
                        subtitle: &sub,
                        badge: Some(&show.genre),
                        cover_color: show.cover_color,
                        progress: None,
                        liked: show.liked,
                        offline: false,
                        aspect: CardAspect::Poster,
                    },
                );
                if resp.clicked() {
                    actions.push(UiAction::OpenDetail(DetailTarget::Show(show.id)));
                }
            }
        });
        ui.add_space(22.0);
    }

    // Shelf 3: Recently Added Films
    if !lib.films.is_empty() {
        if shelf_header(ui, t, "Recently Added Films", Some("See all")) {
            actions.push(UiAction::Navigate(Screen::Films));
        }
        horizontal_shelf(ui, "shelf_recent_films", |ui| {
            for film in &lib.films {
                let sub = format!("{} • {}", film.director, film.year);
                let badge = if film.offline {
                    Some("OFFLINE")
                } else {
                    Some(film.resolution.as_str())
                };
                let resp = media_card(
                    ui,
                    t,
                    148.0,
                    CardSpec {
                        title: &film.title,
                        subtitle: &sub,
                        badge,
                        cover_color: film.cover_color,
                        progress: film.progress,
                        liked: film.liked,
                        offline: film.offline,
                        aspect: CardAspect::Poster,
                    },
                );
                if resp.clicked() {
                    actions.push(UiAction::OpenDetail(DetailTarget::Film(film.id)));
                }
            }
        });
        ui.add_space(22.0);
    }

    // Shelf 3: Jump Back In — Music
    if shelf_header(ui, t, "Jump Back In — Music", Some("Open Music")) {
        actions.push(UiAction::Navigate(Screen::Music));
    }
    horizontal_shelf(ui, "shelf_albums", |ui| {
        for album in &lib.albums {
            let sub = format!("{} • {}", album.artist, album.year);
            let resp = media_card(
                ui,
                t,
                156.0,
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
            );
            if resp.clicked() {
                actions.push(UiAction::OpenDetail(DetailTarget::Album(album.id)));
            }
        }
    });
}
