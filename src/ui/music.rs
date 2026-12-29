use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::{CardAspect, CardSpec, media_card, paint_typographic_cover};
use crate::design::states::{ScreenState, render_state_card};
use crate::design::typography;
use crate::design::wash::paint_color_wash;
use crate::model::{Album, LibraryData, format_duration_secs};
use crate::theme::ThemeTokens;
use crate::ui::{DetailTarget, Screen, UiAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTab {
    Albums,
    Artists,
    Songs,
    Genres,
    Folders,
}

impl MusicTab {
    pub const ALL: [MusicTab; 5] = [
        MusicTab::Albums,
        MusicTab::Artists,
        MusicTab::Songs,
        MusicTab::Genres,
        MusicTab::Folders,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Albums => "Albums",
            Self::Artists => "Artists",
            Self::Songs => "Songs",
            Self::Genres => "Genres",
            Self::Folders => "Folders",
        }
    }
}

pub fn render_music(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    screen_state: ScreenState,
    tab: &mut MusicTab,
    actions: &mut Vec<UiAction>,
) {
    ui.label(
        RichText::new("Music")
            .font(typography::display(28.0))
            .color(t.text),
    );
    ui.add_space(8.0);

    if screen_state != ScreenState::Ready {
        if render_state_card(
            ui,
            t,
            screen_state,
            "No music in library",
            "Add a Music or Mixed folder in Settings to browse albums, artists, and lossless tracks.",
            Some("Add Music Folder"),
        ) {
            actions.push(UiAction::Navigate(Screen::Settings));
        }
        return;
    }

    // Sub-tabs: Albums, Artists, Songs, Genres
    ui.horizontal(|ui| {
        for item in MusicTab::ALL {
            let active = *tab == item;
            let btn = egui::Button::new(
                RichText::new(item.label())
                    .font(typography::body(13.5))
                    .color(if active { t.on_accent } else { t.text_muted }),
            )
            .fill(if active { t.accent } else { t.card })
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(14));
            if ui.add(btn).clicked() {
                *tab = item;
            }
        }
    });
    ui.add_space(16.0);

    match tab {
        MusicTab::Albums => {
            let card_w = 160.0;
            let cols = ((ui.available_width() + 18.0) / (card_w + 18.0))
                .floor()
                .max(2.0) as usize;
            for row in lib.albums.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    for album in row {
                        let sub = format!("{} • {}", album.artist, album.year);
                        let resp = media_card(
                            ui,
                            t,
                            card_w,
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
                ui.add_space(14.0);
            }
        }
        MusicTab::Artists => {
            let mut artists: Vec<(&str, usize)> = Vec::new();
            for album in &lib.albums {
                if let Some(entry) = artists.iter_mut().find(|(a, _)| *a == album.artist) {
                    entry.1 += 1;
                } else {
                    artists.push((&album.artist, 1));
                }
            }
            for (artist, count) in artists {
                egui::Frame::NONE
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(artist)
                                    .font(typography::display(18.0))
                                    .color(t.text),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{count} album(s)"))
                                            .font(typography::body(13.0))
                                            .color(t.text_muted),
                                    );
                                },
                            );
                        });
                    });
                ui.add_space(8.0);
            }
        }
        MusicTab::Songs => {
            for track in &lib.tracks {
                egui::Frame::NONE
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("▶")
                                            .font(typography::body(12.0))
                                            .color(t.on_accent),
                                    )
                                    .fill(t.accent)
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                actions.push(UiAction::PlayTrack(track.id));
                            }
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&track.title)
                                        .font(typography::body(14.0))
                                        .color(t.text)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} — {} • {}",
                                        track.artist, track.album, track.format
                                    ))
                                    .font(typography::body(12.0))
                                    .color(t.text_muted),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format_duration_secs(track.duration_secs))
                                            .font(typography::mono(12.0))
                                            .color(t.text_muted),
                                    );
                                    if ui
                                        .button(
                                            RichText::new(if track.liked { "♥" } else { "♡" })
                                                .color(if track.liked {
                                                    t.accent
                                                } else {
                                                    t.text_muted
                                                }),
                                        )
                                        .clicked()
                                    {
                                        actions.push(UiAction::ToggleLikeTrack(track.id));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(6.0);
            }
        }
        MusicTab::Genres => {
            for genre in ["Jazz", "Ambient", "Contemporary Classical", "Electronic"] {
                let count = lib.albums.iter().filter(|a| a.genre == genre).count();
                egui::Frame::NONE
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(18, 14))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(genre)
                                    .font(typography::display(18.0))
                                    .color(t.text),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{count} album(s)"))
                                            .font(typography::body(13.0))
                                            .color(t.text_muted),
                                    );
                                },
                            );
                        });
                    });
                ui.add_space(8.0);
            }
        }
        MusicTab::Folders => {
            use std::collections::BTreeMap;
            use std::path::Path;

            let mut by_folder: BTreeMap<String, Vec<&crate::model::Track>> = BTreeMap::new();
            for track in &lib.tracks {
                let folder_name = Path::new(&track.file_path)
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Music Root")
                    .to_owned();
                by_folder.entry(folder_name).or_default().push(track);
            }

            if by_folder.is_empty() {
                ui.label(
                    RichText::new("No music folders scanned yet.")
                        .font(typography::body(13.5))
                        .color(t.text_muted),
                );
            } else {
                for (folder_name, folder_tracks) in by_folder {
                    egui::Frame::NONE
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&folder_name)
                                            .font(typography::display(17.0))
                                            .color(t.text),
                                    );
                                    ui.label(
                                        RichText::new(format!("{} track(s)", folder_tracks.len()))
                                            .font(typography::body(12.0))
                                            .color(t.text_muted),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(first) = folder_tracks.first()
                                            && ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("▶ Play Folder")
                                                            .font(typography::body(12.5))
                                                            .color(t.on_accent),
                                                    )
                                                    .fill(t.accent)
                                                    .corner_radius(CornerRadius::same(6)),
                                                )
                                                .clicked()
                                        {
                                            actions.push(UiAction::PlayTrack(first.id));
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
            }
        }
    }
}

pub fn render_album_detail(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    album: &Album,
    actions: &mut Vec<UiAction>,
) {
    let rect = ui.available_rect_before_wrap();
    paint_color_wash(ui, rect, album.cover_color, t);

    if ui
        .add(
            egui::Button::new(
                RichText::new("← Back to Music")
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
        let (art_rect, _) = ui.allocate_exact_size(egui::vec2(190.0, 190.0), egui::Sense::hover());
        paint_typographic_cover(
            ui.painter(),
            art_rect,
            CornerRadius::same(10),
            &album.title,
            album.cover_color,
            t,
        );
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(album.genre.to_uppercase())
                    .font(typography::body(11.0))
                    .color(t.accent)
                    .strong(),
            );
            ui.label(
                RichText::new(&album.title)
                    .font(typography::display(30.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new(format!("{} • {}", album.artist, album.year))
                    .font(typography::body(14.5))
                    .color(t.text_muted),
            );
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if let Some(&first_id) = album.track_ids.first()
                    && ui
                        .add(
                            egui::Button::new(
                                RichText::new("▶  Play Album")
                                    .font(typography::body(13.5))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                {
                    actions.push(UiAction::PlayTrack(first_id));
                }
                let like_label = if album.liked {
                    "♥  Liked"
                } else {
                    "♡  Like"
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(like_label)
                                .font(typography::body(13.5))
                                .color(if album.liked { t.accent } else { t.text }),
                        )
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                {
                    actions.push(UiAction::ToggleLikeAlbum(album.id));
                }
            });
        });
    });

    ui.add_space(20.0);
    for tid in &album.track_ids {
        if let Some(track) = lib.tracks.iter().find(|tr| tr.id == *tid) {
            egui::Frame::NONE
                .fill(t.card)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{:02}", track.track_no))
                                .font(typography::mono(12.5))
                                .color(t.text_muted),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(&track.title)
                                .font(typography::body(14.0))
                                .color(t.text)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("▶")
                                            .font(typography::body(12.0))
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
