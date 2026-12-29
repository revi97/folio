use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::typography;
use crate::theme::ThemeTokens;

/// Standard screen data state so every view renders empty, loading, scanning, and error states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    Ready,
    Empty,
    Loading,
    Scanning,
    Error,
}

impl ScreenState {
    pub const ALL: [ScreenState; 5] = [
        ScreenState::Ready,
        ScreenState::Empty,
        ScreenState::Loading,
        ScreenState::Scanning,
        ScreenState::Error,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ScreenState::Ready => "Ready",
            ScreenState::Empty => "Empty",
            ScreenState::Loading => "Loading",
            ScreenState::Scanning => "Scanning",
            ScreenState::Error => "Error",
        }
    }
}

pub fn render_state_card(
    ui: &mut Ui,
    t: &ThemeTokens,
    state: ScreenState,
    title: &str,
    message: &str,
    action_label: Option<&str>,
) -> bool {
    let mut action_clicked = false;
    let (badge, badge_color) = match state {
        ScreenState::Ready => return false,
        ScreenState::Empty => ("Empty library", t.text_muted),
        ScreenState::Loading => ("Loading", t.accent),
        ScreenState::Scanning => ("Scanning folders", t.accent),
        ScreenState::Error => ("Attention needed", t.error),
    };

    ui.add_space(24.0);
    egui::Frame::NONE
        .fill(t.card)
        .stroke(Stroke::new(1.0_f32, t.rule))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(28, 24))
        .show(ui, |ui| {
            ui.set_max_width(520.0);
            ui.label(
                RichText::new(badge.to_uppercase())
                    .font(typography::body(11.0))
                    .color(badge_color)
                    .strong(),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(title)
                    .font(typography::display(22.0))
                    .color(t.text),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(message)
                    .font(typography::body(14.0))
                    .color(t.text_muted),
            );

            if state == ScreenState::Loading || state == ScreenState::Scanning {
                ui.add_space(12.0);
                let progress = if state == ScreenState::Scanning {
                    0.62
                } else {
                    0.38
                };
                ui.add(
                    egui::ProgressBar::new(progress)
                        .fill(t.accent)
                        .desired_width(360.0),
                );
            }

            if let Some(label) = action_label {
                ui.add_space(14.0);
                let btn = egui::Button::new(
                    RichText::new(label)
                        .font(typography::body(13.5))
                        .color(t.on_accent),
                )
                .fill(t.accent)
                .corner_radius(CornerRadius::same(8));
                if ui.add(btn).clicked() {
                    action_clicked = true;
                }
            }
        });

    action_clicked
}
