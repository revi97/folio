use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::cards::paint_typographic_cover;
use crate::design::typography;
use crate::design::wash::paint_color_wash;
use crate::model::{LibraryData, MusicPlayerState, RepeatMode, format_duration_secs};
#[cfg(not(feature = "mock"))]
use crate::player::mpv_gl::MpvAudioPlayer;
use crate::theme::ThemeTokens;
use crate::ui::{Screen, UiAction};

pub fn render_music_player(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    mp: &mut MusicPlayerState,
    #[cfg(not(feature = "mock"))] audio_mpv: Option<&MpvAudioPlayer>,
    actions: &mut Vec<UiAction>,
) {
    let current_id = mp
        .queue_track_ids
        .get(mp.current_index)
        .copied()
        .or_else(|| lib.tracks.first().map(|tr| tr.id));
    let Some(track) = current_id.and_then(|id| lib.tracks.iter().find(|tr| tr.id == id)) else {
        ui.label("No track selected.");
        return;
    };

    let rect = ui.available_rect_before_wrap();
    paint_color_wash(ui, rect, track.cover_color, t);

    // Top bar
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("← Browse Library")
                        .font(typography::body(13.0))
                        .color(t.text),
                )
                .fill(t.card)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(8)),
            )
            .clicked()
        {
            actions.push(UiAction::Navigate(Screen::Music));
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Mini Window")
                            .font(typography::body(12.5))
                            .color(t.text),
                    )
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(8)),
                )
                .clicked()
            {
                actions.push(UiAction::ToggleMusicMiniWindow);
            }
            ui.toggle_value(&mut mp.show_eq, "10-Band EQ");
            ui.toggle_value(&mut mp.show_lyrics, "Synced Lyrics");
            if ui.toggle_value(&mut mp.gapless, "Gapless").changed() {
                #[cfg(not(feature = "mock"))]
                if let Some(audio) = audio_mpv {
                    audio.set_gapless(mp.gapless);
                }
            }
            if ui.toggle_value(&mut mp.replay_gain, "ReplayGain").changed() {
                #[cfg(not(feature = "mock"))]
                if let Some(audio) = audio_mpv {
                    audio.set_replay_gain(mp.replay_gain);
                }
            }
        });
    });

    ui.add_space(18.0);

    // Two-column record-sleeve layout
    ui.columns(2, |cols| {
        // Left: Large record sleeve + transport
        cols[0].vertical_centered(|ui| {
            let (sleeve_rect, _) =
                ui.allocate_exact_size(egui::vec2(260.0, 260.0), egui::Sense::hover());
            paint_typographic_cover(
                ui.painter(),
                sleeve_rect,
                CornerRadius::same(12),
                &track.album,
                track.cover_color,
                t,
            );
            ui.add_space(14.0);
            ui.label(
                RichText::new(&track.title)
                    .font(typography::display(24.0))
                    .color(t.text),
            );
            ui.label(
                RichText::new(format!("{} — {}", track.artist, track.album))
                    .font(typography::body(14.0))
                    .color(t.text_muted),
            );
            ui.label(
                RichText::new(format!(
                    "{} • ReplayGain {:+.1} dB",
                    track.format, track.replay_gain_db
                ))
                .font(typography::mono(11.5))
                .color(t.text_muted),
            );

            ui.add_space(10.0);
            let (wave_rect, _) =
                ui.allocate_exact_size(egui::vec2(280.0, 52.0), egui::Sense::hover());
            paint_audio_waves(ui, wave_rect, mp.playing, track.id, track.cover_color, t);

            ui.add_space(10.0);
            // Seek bar (tap-to-seek and drag-to-seek)
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format_duration_secs(mp.position_secs))
                        .font(typography::mono(12.0))
                        .color(t.text_muted),
                );
                if let Some(new_secs) = crate::ui::seekbar::tap_seek_bar(
                    ui,
                    220.0,
                    mp.position_secs,
                    track.duration_secs,
                    t.accent,
                    t.rule,
                ) {
                    mp.position_secs = new_secs;
                    #[cfg(not(feature = "mock"))]
                    if let Some(audio) = audio_mpv {
                        audio.seek_absolute(f64::from(new_secs));
                    }
                }
                ui.label(
                    RichText::new(format_duration_secs(track.duration_secs))
                        .font(typography::mono(12.0))
                        .color(t.text_muted),
                );
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.toggle_value(&mut mp.shuffle, "Shuffle");
                if ui.button("⏮").clicked() {
                    if mp.current_index > 0 {
                        mp.current_index -= 1;
                    } else {
                        mp.current_index = mp.queue_track_ids.len().saturating_sub(1);
                    }
                    mp.position_secs = 0;
                }
                let play_label = if mp.playing { "⏸ Pause" } else { "▶ Play" };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(play_label)
                                .font(typography::body(14.0))
                                .color(t.on_accent),
                        )
                        .fill(t.accent)
                        .corner_radius(CornerRadius::same(18)),
                    )
                    .clicked()
                {
                    mp.playing = !mp.playing;
                    #[cfg(not(feature = "mock"))]
                    if let Some(audio) = audio_mpv {
                        audio.set_paused(!mp.playing);
                    }
                }
                if ui.button("⏭").clicked() && !mp.queue_track_ids.is_empty() {
                    mp.current_index = (mp.current_index + 1) % mp.queue_track_ids.len();
                    mp.position_secs = 0;
                }
                if ui
                    .button(format!("Repeat: {}", mp.repeat.label()))
                    .clicked()
                {
                    mp.repeat = match mp.repeat {
                        RepeatMode::Off => RepeatMode::All,
                        RepeatMode::All => RepeatMode::One,
                        RepeatMode::One => RepeatMode::Off,
                    };
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Vol {}%", (mp.volume * 100.0).round() as u32))
                        .font(typography::mono(11.5))
                        .color(t.text_muted),
                );
                if ui
                    .add(egui::Slider::new(&mut mp.volume, 0.0..=1.0).show_value(false))
                    .changed()
                {
                    #[cfg(not(feature = "mock"))]
                    if let Some(audio) = audio_mpv {
                        audio.set_volume(f64::from(mp.volume));
                    }
                }
            });
        });

        // Right: Synced Lyrics / 10-Band EQ / Queue
        cols[1].vertical(|ui| {
            if mp.show_eq {
                egui::Frame::NONE
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("10-Band Equaliser")
                                .font(typography::display(16.0))
                                .color(t.text),
                        );
                        ui.add_space(6.0);
                        let freqs = [
                            "31Hz", "62Hz", "125Hz", "250Hz", "500Hz", "1k", "2k", "4k", "8k",
                            "16k",
                        ];
                        for (i, label) in freqs.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{label:<5}"))
                                        .font(typography::mono(11.0))
                                        .color(t.text_muted),
                                );
                                ui.add(
                                    egui::Slider::new(&mut mp.eq_bands[i], -12.0..=12.0)
                                        .suffix(" dB"),
                                );
                            });
                        }
                    });
                ui.add_space(12.0);
            }

            if mp.show_lyrics {
                egui::Frame::NONE
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Synced Lyrics (.lrc)")
                                .font(typography::display(16.0))
                                .color(t.text),
                        );
                        ui.add_space(6.0);
                        if track.lrc_lines.is_empty() {
                            ui.label(
                                RichText::new("No local .lrc file found for this track.")
                                    .font(typography::body(13.0))
                                    .color(t.text_muted),
                            );
                        } else {
                            for (idx, (ts, line)) in track.lrc_lines.iter().enumerate() {
                                let next_ts = track
                                    .lrc_lines
                                    .get(idx + 1)
                                    .map(|(t_next, _)| *t_next)
                                    .unwrap_or(u32::MAX);
                                let active = mp.position_secs >= *ts && mp.position_secs < next_ts;
                                ui.label(
                                    RichText::new(line)
                                        .font(typography::body(if active { 15.0 } else { 13.5 }))
                                        .color(if active { t.accent } else { t.text_muted }),
                                );
                            }
                        }
                    });
                ui.add_space(12.0);
            }

            // Up Next Queue
            egui::Frame::NONE
                .fill(t.card)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Up Next Queue")
                            .font(typography::display(16.0))
                            .color(t.text),
                    );
                    ui.add_space(6.0);
                    for (idx, tid) in mp.queue_track_ids.iter().enumerate() {
                        if let Some(qtrack) = lib.tracks.iter().find(|tr| tr.id == *tid) {
                            let is_current = idx == mp.current_index;
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(
                                        is_current,
                                        RichText::new(format!(
                                            "{} — {}",
                                            qtrack.title, qtrack.artist
                                        ))
                                        .font(typography::body(13.0))
                                        .color(if is_current { t.accent } else { t.text }),
                                    )
                                    .clicked()
                                {
                                    mp.current_index = idx;
                                    mp.position_secs = 0;
                                    mp.playing = true;
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new(format_duration_secs(
                                                qtrack.duration_secs,
                                            ))
                                            .font(typography::mono(11.5))
                                            .color(t.text_muted),
                                        );
                                    },
                                );
                            });
                        }
                    }
                });
        });
    });
}

/// Persistent bottom music bar shown while browsing the library.
pub fn render_bottom_music_bar(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    mp: &mut MusicPlayerState,
    actions: &mut Vec<UiAction>,
) {
    let current_id = mp
        .queue_track_ids
        .get(mp.current_index)
        .copied()
        .or_else(|| lib.tracks.first().map(|tr| tr.id));
    let Some(track) = current_id.and_then(|id| lib.tracks.iter().find(|tr| tr.id == id)) else {
        return;
    };

    ui.horizontal(|ui| {
        let (art_rect, resp) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::click());
        paint_typographic_cover(
            ui.painter(),
            art_rect,
            CornerRadius::same(6),
            &track.album,
            track.cover_color,
            t,
        );
        if resp.clicked() {
            actions.push(UiAction::Navigate(Screen::MusicPlayer));
        }

        ui.add_space(8.0);
        ui.vertical(|ui| {
            if ui
                .link(
                    RichText::new(&track.title)
                        .font(typography::body(13.5))
                        .color(t.text)
                        .strong(),
                )
                .clicked()
            {
                actions.push(UiAction::Navigate(Screen::MusicPlayer));
            }
            ui.label(
                RichText::new(format!("{} — {}", track.artist, track.album))
                    .font(typography::body(11.5))
                    .color(t.text_muted),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Mini")
                            .font(typography::body(12.0))
                            .color(t.text),
                    )
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                actions.push(UiAction::ToggleMusicMiniWindow);
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("Open Player")
                            .font(typography::body(12.0))
                            .color(t.text),
                    )
                    .fill(t.card)
                    .stroke(Stroke::new(1.0_f32, t.rule))
                    .corner_radius(CornerRadius::same(6)),
                )
                .clicked()
            {
                actions.push(UiAction::Navigate(Screen::MusicPlayer));
            }

            if ui.button("⏭").clicked() && !mp.queue_track_ids.is_empty() {
                mp.current_index = (mp.current_index + 1) % mp.queue_track_ids.len();
                mp.position_secs = 0;
            }
            let play_label = if mp.playing { "⏸" } else { "▶" };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(play_label)
                            .font(typography::body(13.0))
                            .color(t.on_accent),
                    )
                    .fill(t.accent)
                    .corner_radius(CornerRadius::same(14)),
                )
                .clicked()
            {
                mp.playing = !mp.playing;
            }
            if ui.button("⏮").clicked() && !mp.queue_track_ids.is_empty() {
                mp.current_index = mp
                    .current_index
                    .checked_sub(1)
                    .unwrap_or(mp.queue_track_ids.len() - 1);
                mp.position_secs = 0;
            }

            ui.label(
                RichText::new(format!(
                    "{} / {}",
                    format_duration_secs(mp.position_secs),
                    format_duration_secs(track.duration_secs)
                ))
                .font(typography::mono(11.5))
                .color(t.text_muted),
            );
        });
    });
}

/// Compact floating-style small window for the Music Player.
pub fn render_music_mini_window(
    ui: &mut Ui,
    t: &ThemeTokens,
    lib: &LibraryData,
    mp: &mut MusicPlayerState,
    #[cfg(not(feature = "mock"))] audio_mpv: Option<&MpvAudioPlayer>,
    actions: &mut Vec<UiAction>,
) {
    let current_id = mp
        .queue_track_ids
        .get(mp.current_index)
        .copied()
        .or_else(|| lib.tracks.first().map(|tr| tr.id));
    let Some(track) = current_id.and_then(|id| lib.tracks.iter().find(|tr| tr.id == id)) else {
        ui.horizontal(|ui| {
            ui.label("No track selected.");
            if ui.button("Expand").clicked() {
                actions.push(UiAction::ToggleMusicMiniWindow);
            }
        });
        return;
    };

    let rect = ui.available_rect_before_wrap();
    paint_color_wash(ui, rect, track.cover_color, t);

    ui.vertical(|ui| {
        // Header row: cover art + track info + Expand / Library buttons
        ui.horizontal(|ui| {
            let (art_rect, _) =
                ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
            paint_typographic_cover(
                ui.painter(),
                art_rect,
                CornerRadius::same(8),
                &track.album,
                track.cover_color,
                t,
            );
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(&track.title)
                        .font(typography::display(16.0))
                        .color(t.text),
                );
                ui.label(
                    RichText::new(format!("{} — {}", track.artist, track.album))
                        .font(typography::body(12.0))
                        .color(t.text_muted),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Expand")
                                .font(typography::body(11.5))
                                .color(t.text),
                        )
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    actions.push(UiAction::ToggleMusicMiniWindow);
                }
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Library")
                                .font(typography::body(11.5))
                                .color(t.text_muted),
                        )
                        .fill(t.card)
                        .stroke(Stroke::new(1.0_f32, t.rule))
                        .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    actions.push(UiAction::Navigate(Screen::Music));
                }
            });
        });

        ui.add_space(10.0);

        // Animated audio waves
        let wave_w = ui.available_width().max(180.0);
        let (wave_rect, _) = ui.allocate_exact_size(egui::vec2(wave_w, 54.0), egui::Sense::hover());
        paint_audio_waves(ui, wave_rect, mp.playing, track.id, track.cover_color, t);

        ui.add_space(10.0);

        // Seekbar row
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format_duration_secs(mp.position_secs))
                    .font(typography::mono(11.0))
                    .color(t.text_muted),
            );
            let bar_w = (ui.available_width() - 52.0).max(120.0);
            if let Some(new_secs) = crate::ui::seekbar::tap_seek_bar(
                ui,
                bar_w,
                mp.position_secs,
                track.duration_secs,
                t.accent,
                t.rule,
            ) {
                mp.position_secs = new_secs;
                #[cfg(not(feature = "mock"))]
                if let Some(audio) = audio_mpv {
                    audio.seek_absolute(f64::from(new_secs));
                }
            }
            ui.label(
                RichText::new(format_duration_secs(track.duration_secs))
                    .font(typography::mono(11.0))
                    .color(t.text_muted),
            );
        });

        ui.add_space(8.0);

        // Compact transport row
        ui.horizontal(|ui| {
            ui.toggle_value(&mut mp.shuffle, "Shuffle");
            if ui.button("⏮").clicked() && !mp.queue_track_ids.is_empty() {
                mp.current_index = mp
                    .current_index
                    .checked_sub(1)
                    .unwrap_or(mp.queue_track_ids.len() - 1);
                mp.position_secs = 0;
            }
            let play_label = if mp.playing { "⏸ Pause" } else { "▶ Play" };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(play_label)
                            .font(typography::body(13.0))
                            .color(t.on_accent),
                    )
                    .fill(t.accent)
                    .corner_radius(CornerRadius::same(16)),
                )
                .clicked()
            {
                mp.playing = !mp.playing;
                #[cfg(not(feature = "mock"))]
                if let Some(audio) = audio_mpv {
                    audio.set_paused(!mp.playing);
                }
            }
            if ui.button("⏭").clicked() && !mp.queue_track_ids.is_empty() {
                mp.current_index = (mp.current_index + 1) % mp.queue_track_ids.len();
                mp.position_secs = 0;
            }
            if ui
                .button(format!("Repeat: {}", mp.repeat.label()))
                .clicked()
            {
                mp.repeat = match mp.repeat {
                    RepeatMode::Off => RepeatMode::All,
                    RepeatMode::All => RepeatMode::One,
                    RepeatMode::One => RepeatMode::Off,
                };
            }
            ui.add_space(4.0);
            if ui
                .add_sized(
                    egui::vec2(64.0, 18.0),
                    egui::Slider::new(&mut mp.volume, 0.0..=1.0).show_value(false),
                )
                .changed()
            {
                #[cfg(not(feature = "mock"))]
                if let Some(audio) = audio_mpv {
                    audio.set_volume(f64::from(mp.volume));
                }
            }
        });
    });
}

/// Paints layered harmonic wave ribbons and symmetrical spectrum bars when music is playing.
pub fn paint_audio_waves(
    ui: &mut Ui,
    rect: egui::Rect,
    playing: bool,
    track_seed: u64,
    cover_color: egui::Color32,
    t: &ThemeTokens,
) {
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        CornerRadius::same(10),
        t.card,
        Stroke::new(1.0_f32, t.rule),
        egui::StrokeKind::Inside,
    );

    let time = if playing {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
        ui.ctx().input(|i| i.time)
    } else {
        0.0
    };

    let seed = (track_seed as f64) * 0.73;
    let inner = rect.shrink2(egui::vec2(10.0, 6.0));
    let mid_y = inner.center().y;
    let half_h = (inner.height() * 0.44).max(4.0);

    // 1. Symmetrical spectrum pill bars
    let bar_count = 30usize;
    let step = inner.width() / (bar_count as f32);
    let bar_w = (step * 0.46).clamp(2.0, 5.0);
    for i in 0..bar_count {
        let norm = (i as f64) / (bar_count as f64);
        let center_falloff = 1.0 - ((norm - 0.5) * 1.4).powi(2).min(0.85);
        let amp = if playing {
            let w1 = (time * 3.8 + norm * 11.0 + seed).sin();
            let w2 = (time * 6.3 - norm * 17.0 + seed * 1.7).cos();
            let w3 = (time * 2.1 + norm * 5.0).sin();
            let raw = (0.45 + 0.30 * w1 + 0.18 * w2 + 0.12 * w3).clamp(0.10, 1.0);
            raw * center_falloff
        } else {
            (0.14 + 0.06 * (norm * 8.0 + seed).sin().abs()) * center_falloff
        };
        let bh = (half_h * (amp as f32)).max(2.0);
        let x = inner.left() + step * (i as f32 + 0.5);
        let bar_rect =
            egui::Rect::from_center_size(egui::pos2(x, mid_y), egui::vec2(bar_w, bh * 2.0));
        let alpha = if playing {
            (110.0 + 115.0 * amp) as u8
        } else {
            65
        };
        let col = if i % 2 == 0 {
            egui::Color32::from_rgba_unmultiplied(t.accent.r(), t.accent.g(), t.accent.b(), alpha)
        } else {
            egui::Color32::from_rgba_unmultiplied(
                cover_color.r(),
                cover_color.g(),
                cover_color.b(),
                alpha,
            )
        };
        painter.rect_filled(bar_rect, CornerRadius::same(2), col);
    }

    // 2. Three layered harmonic sine/cosine ribbons
    let samples = 48usize;
    let ribbons: [(f64, f64, f32, egui::Color32, u8); 3] = [
        (3.2, 2.4, 1.8, t.accent, 210),
        (4.7, -3.1, 1.3, cover_color, 165),
        (2.1, 1.5, 1.0, t.text_muted, 110),
    ];
    for (idx, (freq, speed, stroke_w, base_col, alpha)) in ribbons.into_iter().enumerate() {
        let mut pts = Vec::with_capacity(samples + 1);
        let phase_shift = (idx as f64) * 1.15 + seed;
        let energy = if playing { 0.85 } else { 0.16 };
        for s in 0..=samples {
            let u = (s as f64) / (samples as f64);
            let x = inner.left() + (u as f32) * inner.width();
            let env = (u * std::f64::consts::PI).sin();
            let y_off = ((u * freq * std::f64::consts::TAU + time * speed + phase_shift).sin()
                * 0.65
                + (u * freq * 1.7 * std::f64::consts::TAU - time * speed * 0.7).cos() * 0.35)
                * env
                * energy;
            let y = mid_y + (y_off as f32) * half_h;
            pts.push(egui::pos2(x, y));
        }
        let col = egui::Color32::from_rgba_unmultiplied(
            base_col.r(),
            base_col.g(),
            base_col.b(),
            if playing { alpha } else { alpha / 2 },
        );
        painter.add(egui::Shape::line(pts, Stroke::new(stroke_w, col)));
    }
}
