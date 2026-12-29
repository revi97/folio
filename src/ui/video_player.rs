use egui::{Align2, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Ui};

use crate::design::typography;
use crate::model::{AbLoopState, VideoPlayerState, format_duration_secs};
#[cfg(not(feature = "mock"))]
use crate::player::mpv_gl::MpvGlPlayer;
use crate::theme::ThemeTokens;
use crate::ui::{Screen, UiAction};

pub fn render_video_player(
    ui: &mut Ui,
    t: &ThemeTokens,
    vp: &mut VideoPlayerState,
    #[cfg(not(feature = "mock"))] mpv: Option<&MpvGlPlayer>,
    #[cfg(not(feature = "mock"))] mpv_error: Option<&str>,
    actions: &mut Vec<UiAction>,
) {
    let available = ui.available_rect_before_wrap();
    let painter = ui.painter();

    // Full-bleed cinema stage
    let stage_bg = Color32::from_rgb(12, 13, 16);
    painter.rect_filled(available, CornerRadius::same(10), stage_bg);

    #[cfg(not(feature = "mock"))]
    {
        if let Some(player) = mpv {
            let (pos, dur) = player.position_and_duration();
            if dur > 0.0 {
                vp.position_secs = pos.round() as u32;
                vp.duration_secs = dur.round() as u32;
            }
            let player_cb = player.clone();
            let cb = egui_glow::CallbackFn::new(move |info, glow_painter| {
                let fbo = glow_painter
                    .intermediate_fbo()
                    .map(|f| f.0.get() as std::ffi::c_int)
                    .unwrap_or(0);
                let [w, h] = info.screen_size_px;
                player_cb.render_into_fbo(fbo, w as std::ffi::c_int, h as std::ffi::c_int);
            });
            painter.add(egui::PaintCallback {
                rect: available,
                callback: std::sync::Arc::new(cb),
            });
        } else {
            let msg = mpv_error.unwrap_or("libmpv OpenGL context unavailable");
            painter.text(
                available.center(),
                Align2::CENTER_CENTER,
                msg,
                typography::body(15.0),
                t.error,
            );
        }
        let _ = (Pos2::ZERO, Rect::NOTHING);
    }

    #[cfg(feature = "mock")]
    {
        // Subtle widescreen frame simulation (16:9 / 1.66:1)
        let aspect_w = (available.width() * 0.92).min(available.height() * 1.66);
        let aspect_h = aspect_w / 1.66;
        let video_rect = Rect::from_center_size(available.center(), egui::vec2(aspect_w, aspect_h));
        painter.rect_filled(
            video_rect,
            CornerRadius::same(4),
            Color32::from_rgb(24, 20, 18),
        );
        painter.rect_stroke(
            video_rect,
            CornerRadius::same(4),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
            egui::StrokeKind::Inside,
        );

        // Mock cinema frame content + subtitle preview
        painter.text(
            video_rect.center() - egui::vec2(0.0, 18.0),
            Align2::CENTER_CENTER,
            &vp.title,
            typography::display(28.0),
            Color32::from_rgba_unmultiplied(244, 239, 230, 210),
        );
        painter.text(
            video_rect.center() + egui::vec2(0.0, 14.0),
            Align2::CENTER_CENTER,
            format!(
                "Mock Video Surface ({}) • {}",
                vp.aspect_ratio,
                if vp.hw_decode {
                    "HW Decode"
                } else {
                    "SW Decode"
                }
            ),
            typography::body(13.0),
            Color32::from_rgba_unmultiplied(232, 227, 216, 140),
        );

        if vp.subtitle_tracks[vp.subtitle_track] != "Off" {
            let sub_y = if vp.show_controls {
                video_rect.bottom() - 156.0
            } else {
                video_rect.bottom() - 36.0
            };
            painter.text(
                Pos2::new(video_rect.center().x, sub_y),
                Align2::CENTER_CENTER,
                "\"He remembers those vanished years.\"",
                typography::body(17.0),
                Color32::from_rgb(252, 248, 238),
            );
        }
    }

    // Top HUD bar
    let top_bar = Rect::from_min_size(
        available.min + egui::vec2(16.0, 14.0),
        egui::vec2(available.width() - 32.0, 40.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(top_bar), |ui| {
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new("← Back to Library")
                            .font(typography::body(13.0))
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgba_unmultiplied(20, 20, 24, 200))
                    .corner_radius(CornerRadius::same(8)),
                )
                .clicked()
            {
                actions.push(UiAction::Navigate(Screen::Home));
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(&vp.title)
                        .font(typography::display(16.0))
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new(&vp.subtitle)
                        .font(typography::body(11.5))
                        .color(Color32::from_rgb(195, 190, 182)),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let hud_label = if vp.show_controls {
                    "Hide HUD"
                } else {
                    "Show HUD"
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(hud_label)
                                .font(typography::body(12.0))
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgba_unmultiplied(20, 20, 24, 200))
                        .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    vp.show_controls = !vp.show_controls;
                }
                if vp.pip {
                    ui.label(
                        RichText::new("PiP Active")
                            .font(typography::body(12.0))
                            .color(t.accent),
                    );
                }
            });
        });
    });

    if !vp.show_controls {
        return;
    }

    // Bottom overlay controls
    let ctrl_height = 128.0;
    let ctrl_rect = Rect::from_min_size(
        Pos2::new(
            available.left() + 16.0,
            available.bottom() - ctrl_height - 14.0,
        ),
        egui::vec2(available.width() - 32.0, ctrl_height),
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(ctrl_rect), |ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(18, 19, 23, 228))
            .stroke(Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(255, 255, 255, 34),
            ))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(18, 12))
            .show(ui, |ui| {
                // Seek bar with chapter markers
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format_duration_secs(vp.position_secs))
                            .font(typography::mono(12.0))
                            .color(Color32::WHITE),
                    );
                    let mut pos = vp.position_secs as f32;
                    ui.spacing_mut().slider_width = (ui.available_width() - 78.0).max(120.0);
                    let slider = egui::Slider::new(&mut pos, 0.0..=(vp.duration_secs as f32))
                        .show_value(false);
                    let resp = ui.add(slider);
                    if resp.changed() {
                        vp.position_secs = pos.round() as u32;
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = mpv {
                            player.seek_absolute(f64::from(pos));
                        }
                    }
                    if resp.hovered() {
                        resp.on_hover_text(format!(
                            "Preview @ {}",
                            format_duration_secs(vp.position_secs)
                        ));
                    }
                    ui.label(
                        RichText::new(format_duration_secs(vp.duration_secs))
                            .font(typography::mono(12.0))
                            .color(Color32::from_rgb(190, 185, 178)),
                    );
                });

                ui.add_space(6.0);
                // Main transport & track controls
                ui.horizontal_wrapped(|ui| {
                    let play_label = if vp.playing { "⏸ Pause" } else { "▶ Play" };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(play_label)
                                    .font(typography::body(13.0))
                                    .color(t.on_accent),
                            )
                            .fill(t.accent)
                            .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        vp.playing = !vp.playing;
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = mpv {
                            player.set_paused(!vp.playing);
                        }
                    }

                    if ui.button("⏮ -10s").clicked() {
                        vp.position_secs = vp.position_secs.saturating_sub(10);
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = mpv {
                            player.seek_absolute(f64::from(vp.position_secs));
                        }
                    }
                    if ui.button("+10s ⏭").clicked() {
                        vp.position_secs = (vp.position_secs + 10).min(vp.duration_secs);
                        #[cfg(not(feature = "mock"))]
                        if let Some(player) = mpv {
                            player.seek_absolute(f64::from(vp.position_secs));
                        }
                    }
                    if ui.button("Frame +1").clicked() {
                        vp.playing = false;
                        vp.frame_step_count += 1;
                        vp.last_action_note =
                            Some(format!("Stepped frame #{}", vp.frame_step_count));
                    }

                    // Speed
                    egui::ComboBox::from_id_salt("vp_speed")
                        .selected_text(format!("{:.2}x", vp.speed))
                        .width(72.0)
                        .show_ui(ui, |ui| {
                            for s in [0.25, 0.5, 1.0, 1.25, 1.5, 2.0, 4.0] {
                                if ui
                                    .selectable_value(&mut vp.speed, s, format!("{s:.2}x"))
                                    .clicked()
                                {
                                    #[cfg(not(feature = "mock"))]
                                    if let Some(player) = mpv {
                                        player.set_speed(f64::from(s));
                                    }
                                }
                            }
                        });

                    // Audio track
                    egui::ComboBox::from_id_salt("vp_audio")
                        .selected_text(format!("Audio: {}", vp.audio_tracks[vp.audio_track]))
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (i, label) in vp.audio_tracks.iter().enumerate() {
                                ui.selectable_value(&mut vp.audio_track, i, label);
                            }
                        });

                    // Subtitle track
                    egui::ComboBox::from_id_salt("vp_sub")
                        .selected_text(format!("Sub: {}", vp.subtitle_tracks[vp.subtitle_track]))
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for (i, label) in vp.subtitle_tracks.iter().enumerate() {
                                ui.selectable_value(&mut vp.subtitle_track, i, label);
                            }
                        });

                    // A-B loop
                    let ab_label = match vp.ab_loop {
                        AbLoopState::Off => "A-B Loop",
                        AbLoopState::PointA(_) => "Set B",
                        AbLoopState::Active(_, _) => "Clear A-B",
                    };
                    if ui.button(ab_label).clicked() {
                        vp.ab_loop = match vp.ab_loop {
                            AbLoopState::Off => AbLoopState::PointA(vp.position_secs),
                            AbLoopState::PointA(a) => AbLoopState::Active(a, vp.position_secs),
                            AbLoopState::Active(_, _) => AbLoopState::Off,
                        };
                    }

                    if ui.button("Screenshot").clicked() {
                        vp.last_action_note = Some("Saved frame screenshot (mock).".to_owned());
                    }
                    if ui.button("PiP").clicked() {
                        vp.pip = !vp.pip;
                    }
                });

                if let Some(note) = &vp.last_action_note {
                    ui.label(
                        RichText::new(note)
                            .font(typography::body(11.5))
                            .color(t.accent),
                    );
                }
            });
    });
}
