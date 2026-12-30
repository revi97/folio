use egui::{Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Stroke, Ui};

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
    let stage_bg = Color32::from_rgb(10, 11, 14);
    painter.rect_filled(available, CornerRadius::ZERO, stage_bg);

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
        let _ = Pos2::ZERO;
    }

    #[cfg(feature = "mock")]
    {
        let aspect_w = (available.width() * 0.94).min(available.height() * 1.66);
        let aspect_h = aspect_w / 1.66;
        let video_rect = Rect::from_center_size(available.center(), egui::vec2(aspect_w, aspect_h));
        painter.rect_filled(
            video_rect,
            CornerRadius::same(4),
            Color32::from_rgb(22, 19, 17),
        );
        painter.rect_stroke(
            video_rect,
            CornerRadius::same(4),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
            egui::StrokeKind::Inside,
        );

        painter.text(
            video_rect.center() - egui::vec2(0.0, 14.0),
            Align2::CENTER_CENTER,
            &vp.title,
            typography::display(28.0),
            Color32::from_rgba_unmultiplied(244, 239, 230, 210),
        );
        painter.text(
            video_rect.center() + egui::vec2(0.0, 16.0),
            Align2::CENTER_CENTER,
            &vp.subtitle,
            typography::body(13.0),
            Color32::from_rgba_unmultiplied(232, 227, 216, 140),
        );

        if vp.subtitle_tracks[vp.subtitle_track] != "Off" {
            let frac = (vp.subtitle_pos.clamp(0, 100) as f32) / 100.0;
            let raw_y = video_rect.top() + 36.0 + (video_rect.height() - 72.0).max(0.0) * frac;
            let max_y = if vp.show_controls {
                video_rect.bottom() - 136.0
            } else {
                video_rect.bottom() - 36.0
            };
            let sub_y = raw_y.min(max_y.max(video_rect.top() + 36.0));
            painter.text(
                Pos2::new(video_rect.center().x, sub_y),
                Align2::CENTER_CENTER,
                "\"He remembers those vanished years.\"",
                typography::body(17.0),
                Color32::from_rgb(252, 248, 238),
            );
        }
    }

    // Stage interaction: double-click toggles fullscreen, single-click toggles play/pause, scroll adjusts volume
    let stage_resp = ui.interact(available, ui.id().with("vp_stage"), egui::Sense::click());
    if stage_resp.double_clicked() {
        let is_fs = ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(!is_fs));
    } else if stage_resp.clicked() {
        vp.playing = !vp.playing;
        #[cfg(not(feature = "mock"))]
        if let Some(player) = mpv {
            player.set_paused(!vp.playing);
        }
    }
    let scroll_y = ui.ctx().input(|i| i.smooth_scroll_delta.y);
    if scroll_y.abs() > 0.5 && !ui.ctx().memory(|m| m.any_popup_open()) {
        let delta = if scroll_y > 0.0 { 0.05 } else { -0.05 };
        vp.volume = (vp.volume + delta).clamp(0.0, 1.0);
        if vp.volume > 0.0 {
            vp.muted = false;
        }
        #[cfg(not(feature = "mock"))]
        if let Some(player) = mpv {
            player.set_volume(f64::from(vp.volume));
            player.set_muted(vp.muted);
        }
    }

    let hud_bg = Color32::from_rgba_unmultiplied(15, 16, 20, 210);
    let hud_border = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 28));
    let ghost_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
    let hud_muted = Color32::from_rgb(188, 184, 176);

    // Minimal top bar with translucent scrim so text is readable over any video
    let top_rect = Rect::from_min_size(
        available.min + egui::vec2(20.0, 16.0),
        egui::vec2((available.width() - 40.0).max(200.0), 42.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(top_rect), |ui| {
        egui::Frame::NONE
            .fill(hud_bg)
            .stroke(hud_border)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("← Back")
                                    .font(typography::body(12.5))
                                    .color(Color32::WHITE),
                            )
                            .fill(ghost_fill)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        actions.push(UiAction::Navigate(Screen::Home));
                    }

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&vp.title)
                            .font(typography::display(15.5))
                            .color(Color32::WHITE),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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
                                        .color(hud_muted),
                                )
                                .fill(ghost_fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            vp.show_controls = !vp.show_controls;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("↺ Restart")
                                        .font(typography::body(12.0))
                                        .color(Color32::WHITE),
                                )
                                .fill(ghost_fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            actions.push(UiAction::RestartVideo);
                        }
                        if vp.pip {
                            ui.label(
                                RichText::new("PiP")
                                    .font(typography::body(11.5))
                                    .color(t.accent),
                            );
                        }
                    });
                });
            });
    });

    if !vp.show_controls {
        if vp.playing {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
        }
        return;
    }

    // Minimal, centered floating bottom control bar
    let bar_width = (available.width() - 48.0).clamp(320.0, 780.0);
    let bar_height = 84.0;
    let bar_left = available.center().x - bar_width * 0.5;
    let bar_rect = Rect::from_min_size(
        Pos2::new(bar_left, available.bottom() - bar_height - 18.0),
        egui::vec2(bar_width, bar_height),
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
        let mut visuals = egui::Visuals::dark();
        visuals.override_text_color = Some(Color32::from_rgb(240, 238, 234));
        visuals.window_fill = Color32::from_rgb(24, 26, 32);
        visuals.window_stroke = hud_border;
        visuals.widgets.inactive.bg_fill = ghost_fill;
        visuals.widgets.inactive.weak_bg_fill = ghost_fill;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 38);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 38);
        visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.bg_fill = t.accent;
        visuals.widgets.active.weak_bg_fill = t.accent;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.on_accent);
        visuals.selection.bg_fill = t.accent;
        visuals.selection.stroke = Stroke::new(1.0_f32, t.on_accent);
        ui.style_mut().visuals = visuals;
        ui.style_mut().spacing.interact_size.y = 28.0;
        ui.style_mut().spacing.button_padding = egui::vec2(10.0, 4.0);

        egui::Frame::NONE
            .fill(hud_bg)
            .stroke(hud_border)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(18, 12))
            .show(ui, |ui| {
                // Row 1: aligned timeline + timestamps
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 24.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(format_duration_secs(vp.position_secs))
                                .font(typography::mono(11.5))
                                .color(Color32::WHITE),
                        );
                        let slider_w = (ui.available_width() - 56.0).max(120.0);
                        if let Some(new_secs) = crate::ui::seekbar::tap_seek_bar(
                            ui,
                            slider_w,
                            vp.position_secs,
                            vp.duration_secs,
                            t.accent,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 55),
                        ) {
                            vp.position_secs = new_secs;
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.seek_absolute(f64::from(new_secs));
                            }
                        }
                        ui.label(
                            RichText::new(format_duration_secs(vp.duration_secs))
                                .font(typography::mono(11.5))
                                .color(hud_muted),
                        );
                    },
                );

                ui.add_space(6.0);

                // Row 2: uniform-height aligned transport on left, selectors + overflow on right
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 28.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let play_label = if vp.playing { "⏸" } else { "▶" };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(play_label)
                                        .font(typography::body(13.5))
                                        .color(t.on_accent),
                                )
                                .fill(t.accent)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(14))
                                .min_size(egui::vec2(34.0, 28.0)),
                            )
                            .clicked()
                        {
                            vp.playing = !vp.playing;
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.set_paused(!vp.playing);
                            }
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("-10s")
                                        .font(typography::body(12.0))
                                        .color(Color32::WHITE),
                                )
                                .fill(ghost_fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6))
                                .min_size(egui::vec2(44.0, 28.0)),
                            )
                            .clicked()
                        {
                            vp.position_secs = vp.position_secs.saturating_sub(10);
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.seek_absolute(f64::from(vp.position_secs));
                            }
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("+10s")
                                        .font(typography::body(12.0))
                                        .color(Color32::WHITE),
                                )
                                .fill(ghost_fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6))
                                .min_size(egui::vec2(44.0, 28.0)),
                            )
                            .clicked()
                        {
                            vp.position_secs = (vp.position_secs + 10).min(vp.duration_secs);
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.seek_absolute(f64::from(vp.position_secs));
                            }
                        }

                        ui.add_space(6.0);
                        let mute_label = if vp.muted || vp.volume <= 0.001 {
                            "Mute"
                        } else {
                            "Vol"
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(mute_label)
                                        .font(typography::body(11.5))
                                        .color(if vp.muted { t.accent } else { Color32::WHITE }),
                                )
                                .fill(ghost_fill)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6))
                                .min_size(egui::vec2(40.0, 28.0)),
                            )
                            .clicked()
                        {
                            vp.muted = !vp.muted;
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.set_muted(vp.muted);
                            }
                        }
                        if ui
                            .add_sized(
                                egui::vec2(72.0, 20.0),
                                egui::Slider::new(&mut vp.volume, 0.0..=1.0).show_value(false),
                            )
                            .changed()
                        {
                            if vp.volume > 0.0 {
                                vp.muted = false;
                            }
                            #[cfg(not(feature = "mock"))]
                            if let Some(player) = mpv {
                                player.set_volume(f64::from(vp.volume));
                                player.set_muted(vp.muted);
                            }
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            // Overflow menu using ASCII "..." (renders cleanly in Inter)
                            ui.menu_button(
                                RichText::new("...")
                                    .font(typography::body(13.0))
                                    .color(Color32::WHITE)
                                    .strong(),
                                |ui| {
                                    if ui
                                        .button(
                                            RichText::new("Frame step (+1)").color(Color32::WHITE),
                                        )
                                        .clicked()
                                    {
                                        vp.playing = false;
                                        vp.frame_step_count += 1;
                                        #[cfg(not(feature = "mock"))]
                                        if let Some(player) = mpv {
                                            player.frame_step();
                                        }
                                        vp.last_action_note =
                                            Some(format!("Stepped frame #{}", vp.frame_step_count));
                                        ui.close_menu();
                                    }
                                    let ab_label = match vp.ab_loop {
                                        AbLoopState::Off => "Set A-B Loop (Point A)",
                                        AbLoopState::PointA(_) => "Set A-B Loop (Point B)",
                                        AbLoopState::Active(_, _) => "Clear A-B Loop",
                                    };
                                    if ui
                                        .button(RichText::new(ab_label).color(Color32::WHITE))
                                        .clicked()
                                    {
                                        vp.ab_loop = match vp.ab_loop {
                                            AbLoopState::Off => {
                                                #[cfg(not(feature = "mock"))]
                                                if let Some(player) = mpv {
                                                    player.set_ab_loop(
                                                        Some(f64::from(vp.position_secs)),
                                                        None,
                                                    );
                                                }
                                                AbLoopState::PointA(vp.position_secs)
                                            }
                                            AbLoopState::PointA(a) => {
                                                #[cfg(not(feature = "mock"))]
                                                if let Some(player) = mpv {
                                                    player.set_ab_loop(
                                                        Some(f64::from(a)),
                                                        Some(f64::from(vp.position_secs)),
                                                    );
                                                }
                                                AbLoopState::Active(a, vp.position_secs)
                                            }
                                            AbLoopState::Active(_, _) => {
                                                #[cfg(not(feature = "mock"))]
                                                if let Some(player) = mpv {
                                                    player.set_ab_loop(None, None);
                                                }
                                                AbLoopState::Off
                                            }
                                        };
                                        ui.close_menu();
                                    }
                                    if ui
                                        .button(
                                            RichText::new("Save screenshot").color(Color32::WHITE),
                                        )
                                        .clicked()
                                    {
                                        #[cfg(not(feature = "mock"))]
                                        if let Some(player) = mpv
                                            && let Some(path) = rfd::FileDialog::new()
                                                .set_file_name("folio_screenshot.png")
                                                .save_file()
                                        {
                                            let _ =
                                                player.screenshot_to_file(&path.to_string_lossy());
                                        }
                                        vp.last_action_note =
                                            Some("Saved frame screenshot.".to_owned());
                                        ui.close_menu();
                                    }
                                    if ui
                                        .button(
                                            RichText::new(if vp.pip {
                                                "Exit PiP"
                                            } else {
                                                "Picture-in-Picture"
                                            })
                                            .color(Color32::WHITE),
                                        )
                                        .clicked()
                                    {
                                        vp.pip = !vp.pip;
                                        ui.close_menu();
                                    }
                                    if ui
                                        .checkbox(
                                            &mut vp.hw_decode,
                                            RichText::new("Hardware decoding")
                                                .color(Color32::WHITE),
                                        )
                                        .changed()
                                    {
                                        #[cfg(not(feature = "mock"))]
                                        if let Some(player) = mpv {
                                            player.set_hwdec(vp.hw_decode);
                                        }
                                    }
                                    ui.separator();
                                    ui.label(
                                        RichText::new(format!(
                                            "Subtitle position: {}% (0 top / 100 bottom)",
                                            vp.subtitle_pos
                                        ))
                                        .font(typography::body(12.0))
                                        .color(Color32::WHITE),
                                    );
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut vp.subtitle_pos, 0..=100)
                                                .suffix("%"),
                                        )
                                        .changed()
                                    {
                                        #[cfg(not(feature = "mock"))]
                                        if let Some(player) = mpv {
                                            player.set_sub_pos(vp.subtitle_pos);
                                        }
                                    }
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(RichText::new("Up (R)").color(Color32::WHITE))
                                            .clicked()
                                        {
                                            vp.subtitle_pos = (vp.subtitle_pos - 5).clamp(0, 100);
                                            #[cfg(not(feature = "mock"))]
                                            if let Some(player) = mpv {
                                                player.set_sub_pos(vp.subtitle_pos);
                                            }
                                        }
                                        if ui
                                            .button(RichText::new("Down (T)").color(Color32::WHITE))
                                            .clicked()
                                        {
                                            vp.subtitle_pos = (vp.subtitle_pos + 5).clamp(0, 100);
                                            #[cfg(not(feature = "mock"))]
                                            if let Some(player) = mpv {
                                                player.set_sub_pos(vp.subtitle_pos);
                                            }
                                        }
                                        if ui
                                            .button(RichText::new("Reset").color(Color32::WHITE))
                                            .clicked()
                                        {
                                            vp.subtitle_pos = 95;
                                            #[cfg(not(feature = "mock"))]
                                            if let Some(player) = mpv {
                                                player.set_sub_pos(vp.subtitle_pos);
                                            }
                                        }
                                    });
                                },
                            );

                            // Subtitle track
                            egui::ComboBox::from_id_salt("vp_sub")
                                .selected_text(
                                    RichText::new(format!(
                                        "Sub: {}",
                                        vp.subtitle_tracks[vp.subtitle_track]
                                    ))
                                    .font(typography::body(12.0))
                                    .color(Color32::WHITE),
                                )
                                .width(114.0)
                                .show_ui(ui, |ui| {
                                    for (i, label) in vp.subtitle_tracks.iter().enumerate() {
                                        let text = RichText::new(label).color(Color32::WHITE);
                                        ui.selectable_value(&mut vp.subtitle_track, i, text);
                                    }
                                });

                            // Audio track
                            egui::ComboBox::from_id_salt("vp_audio")
                                .selected_text(
                                    RichText::new("Audio")
                                        .font(typography::body(12.0))
                                        .color(Color32::WHITE),
                                )
                                .width(72.0)
                                .show_ui(ui, |ui| {
                                    for (i, label) in vp.audio_tracks.iter().enumerate() {
                                        let text = RichText::new(label).color(Color32::WHITE);
                                        ui.selectable_value(&mut vp.audio_track, i, text);
                                    }
                                });

                            // Speed
                            egui::ComboBox::from_id_salt("vp_speed")
                                .selected_text(
                                    RichText::new(format!("{:.2}x", vp.speed))
                                        .font(typography::mono(11.5))
                                        .color(Color32::WHITE),
                                )
                                .width(64.0)
                                .show_ui(ui, |ui| {
                                    for s in [0.25, 0.5, 1.0, 1.25, 1.5, 2.0, 4.0] {
                                        let text =
                                            RichText::new(format!("{s:.2}x")).color(Color32::WHITE);
                                        if ui.selectable_value(&mut vp.speed, s, text).clicked() {
                                            #[cfg(not(feature = "mock"))]
                                            if let Some(player) = mpv {
                                                player.set_speed(f64::from(s));
                                            }
                                        }
                                    }
                                });
                        });
                    },
                );
            });
    });
}
