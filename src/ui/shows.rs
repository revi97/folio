use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::design::wash::paint_color_wash;
use crate::model::{LibraryData, Show};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

pub fn render_shows(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Shows")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(12.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "No series found",
            "Episodes matching S01E02 patterns will be grouped into shows and seasons automatically.",
            Some("Configure Folders"),
        ) {
            actions.push(UiAction::Navigate(Screen::Settings));
        }
        return;
    }

    let card_w = 160.0;
    let cols = ((ui.available_width() + 18.0) / (card_w + 18.0))
        .floor()
        .max(2.0) as usize;

    for row in lib.shows.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            for show in row {
                let total_eps: usize = show.seasons.iter().map(|s| s.episodes.len()).sum();
                let sub = format!(
                    "{} • {} seasons • {} eps",
                    show.year,
                    show.seasons.len(),
                    total_eps
                );
                let resp = media_card(
                    ui,
                    t,
                    card_w,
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
        ui.add_space(14.0);
    }
}

pub fn render_show_detail(
    ui: &mut Ui,
    t: &ThemeTokens,
    show: &Show,
    selected_season: &mut u16,
    actions: &mut Vec<UiAction>,
) {
    let rect = ui.available_rect_before_wrap();
    paint_color_wash(ui, rect, show.cover_color, t);

    if ui
        .add(
            egui::Button::new(
                RichText::new("← Back to Shows")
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
        let (art_rect, _) = ui.allocate_exact_size(egui::vec2(170.0, 246.0), egui::Sense::hover());
        paint_typographic_cover(
            ui.painter(),
            art_rect,
            CornerRadius::same(10),
            &show.title,
            show.cover_color,
            t,
        );
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(show.genre.to_uppercase())
                    .font(typography::body(11.0))
                    .color(t.accent)
                    .strong(),
            );
            ui.label(
                RichText::new(&show.title)
                    .font(typography::display(30.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new(format!("{} • {} seasons", show.year, show.seasons.len()))
                    .font(typography::body(13.5))
                    .color(t.text_muted),
            );
            ui.add_space(10.0);
            ui.label(
                RichText::new(&show.synopsis)
                    .font(typography::body(14.0))
                    .color(t.text),
            );
            ui.add_space(12.0);
            let like_label = if show.liked {
                "♥  Liked"
            } else {
                "♡  Like"
            };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(like_label)
                            .font(typography::body(13.5))
                            .color(if show.liked { t.accent } else { t.text }),
                    )
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(8)),
                )
                .clicked()
            {
                actions.push(UiAction::ToggleLikeShow(show.id));
            }
        });
    });

    ui.add_space(20.0);
    // Season tabs
    ui.horizontal(|ui| {
        for season in &show.seasons {
            let active = *selected_season == season.number;
            let btn = egui::Button::new(
                RichText::new(format!("Season {}", season.number))
                    .font(typography::body(13.5))
                    .color(if active { t.on_accent } else { t.text }),
            )
            .fill(if active { t.accent } else { t.card })
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(8));
            if ui.add(btn).clicked() {
                *selected_season = season.number;
            }
        }
    });
    ui.add_space(12.0);

    let season = show
        .seasons
        .iter()
        .find(|s| s.number == *selected_season)
        .or_else(|| show.seasons.first());

    if let Some(season) = season {
        for ep in &season.episodes {
            egui::Frame::NONE
                .fill(t.card)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "S{:02}E{:02}  •  {}",
                                    ep.season_num, ep.episode_num, ep.title
                                ))
                                .font(typography::body(14.5))
                                .color(t.text)
                                .strong(),
                            );
                            ui.label(
                                RichText::new(&ep.synopsis)
                                    .font(typography::body(12.5))
                                    .color(t.text_muted),
                            );
                            if let Some(p) = ep.progress {
                                ui.add_space(4.0);
                                ui.add(
                                    egui::ProgressBar::new(p)
                                        .fill(t.accent)
                                        .desired_width(220.0),
                                );
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("▶ Play")
                                            .font(typography::body(12.5))
                                            .color(t.on_accent),
                                    )
                                    .fill(t.accent)
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                actions.push(UiAction::PlayEpisode {
                                    show_id: show.id,
                                    episode_id: ep.id,
                                });
                            }

                            let watched_label = if ep.watched {
                                "✓ Watched"
                            } else {
                                "Mark watched"
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(watched_label)
                                            .font(typography::body(12.0))
                                            .color(if ep.watched {
                                                t.success
                                            } else {
                                                t.text_muted
                                            }),
                                    )
                                    .fill(t.surface)
                                    .stroke(Stroke::new(1.0_f32, t.rule))
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                actions.push(UiAction::ToggleEpisodeWatched {
                                    show_id: show.id,
                                    episode_id: ep.id,
                                });
                            }

                            ui.label(
                                RichText::new(format!("{} min", ep.duration_mins))
                                    .font(typography::body(12.5))
                                    .color(t.text_muted),
                            );
                        });
                    });
                });
            ui.add_space(8.0);
        }
    }
}
