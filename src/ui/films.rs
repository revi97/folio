use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::design::wash::paint_color_wash;
use crate::model::{Film, LibraryData};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilmSort {
    Title,
    YearDesc,
    Duration,
}

impl FilmSort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Title (A–Z)",
            Self::YearDesc => "Year (Newest)",
            Self::Duration => "Duration",
        }
    }
}

pub fn render_films(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    genre_filter: &mut String,
    sort: &mut FilmSort,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Films")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(6.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "No films available",
            "Add a Video or Mixed folder in Settings to populate your film shelf.",
            Some("Open Settings"),
        ) {
            actions.push(UiAction::Navigate(Screen::Settings));
        }
        return;
    }

    // Filter & sort bar
    ui.horizontal_wrapped(|ui| {
        for genre in ["All", "Drama", "Sci-Fi", "Animation", "Romance", "Musical"] {
            let active = genre_filter == genre;
            let btn = egui::Button::new(
                RichText::new(genre)
                    .font(typography::body(12.5))
                    .color(if active { t.on_accent } else { t.text_muted }),
            )
            .fill(if active { t.accent } else { t.card })
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(14));
            if ui.add(btn).clicked() {
                *genre_filter = genre.to_owned();
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::ComboBox::from_id_salt("film_sort")
                .selected_text(sort.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(sort, FilmSort::Title, FilmSort::Title.label());
                    ui.selectable_value(sort, FilmSort::YearDesc, FilmSort::YearDesc.label());
                    ui.selectable_value(sort, FilmSort::Duration, FilmSort::Duration.label());
                });
        });
    });
    ui.add_space(16.0);

    let mut films: Vec<&Film> = lib
        .films
        .iter()
        .filter(|f| genre_filter == "All" || f.genre == *genre_filter)
        .collect();
    match sort {
        FilmSort::Title => films.sort_by(|a, b| a.title.cmp(&b.title)),
        FilmSort::YearDesc => films.sort_by_key(|a| std::cmp::Reverse(a.year)),
        FilmSort::Duration => films.sort_by_key(|a| std::cmp::Reverse(a.duration_mins)),
    }

    let card_w = 156.0;
    let cols = ((ui.available_width() + 18.0) / (card_w + 18.0))
        .floor()
        .max(2.0) as usize;

    for row in films.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            for film in row {
                let sub = format!("{} • {}", film.director, film.year);
                let badge = if film.offline {
                    Some("OFFLINE")
                } else {
                    Some(film.resolution.as_str())
                };
                let resp = media_card(
                    ui,
                    t,
                    card_w,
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
        ui.add_space(14.0);
    }
}

pub fn render_film_detail(ui: &mut Ui, t: &ThemeTokens, film: &Film, actions: &mut Vec<UiAction>) {
    let rect = ui.available_rect_before_wrap();
    paint_color_wash(ui, rect, film.cover_color, t);

    if ui
        .add(
            egui::Button::new(
                RichText::new("← Back to Films")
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

    ui.add_space(18.0);
    ui.horizontal(|ui| {
        let (art_rect, _) =
            ui.allocate_exact_size(egui::vec2(200.0, 290.0), egui::Sense::hover());
        paint_typographic_cover(
            ui.painter(),
            art_rect,
            CornerRadius::same(10),
            &film.title,
            film.cover_color,
            t,
        );
        ui.add_space(26.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(film.genre.to_uppercase())
                    .font(typography::body(11.0))
                    .color(t.accent)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(&film.title)
                    .font(typography::display(32.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new(format!(
                    "Directed by {} • {} • {} min • {}",
                    film.director, film.year, film.duration_mins, film.resolution
                ))
                .font(typography::body(14.0))
                .color(t.text_muted),
            );
            ui.add_space(14.0);
            ui.label(
                RichText::new(&film.synopsis)
                    .font(typography::body(14.5))
                    .color(t.text),
            );
            ui.add_space(18.0);

            ui.horizontal(|ui| {
                let play_label = if film.progress.is_some() {
                    "▶  Resume"
                } else {
                    "▶  Play Film"
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(play_label)
                                .font(typography::body(14.0))
                                .color(t.on_accent),
                        )
                        .fill(t.accent)
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                {
                    actions.push(UiAction::PlayFilm(film.id));
                }

                let like_label = if film.liked { "♥  Liked" } else { "♡  Like" };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(like_label)
                                .font(typography::body(14.0))
                                .color(if film.liked { t.accent } else { t.text }),
                        )
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                {
                    actions.push(UiAction::ToggleLikeFilm(film.id));
                }
            });

            if film.offline {
                ui.add_space(12.0);
                ui.label(
                    RichText::new("Drive disconnected — file is currently offline. History and metadata preserved.")
                        .font(typography::body(12.5))
                        .color(t.warning),
                );
            }
        });
    });
}
