use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::typography;
use crate::theme::{ThemeId, ThemeMode, ThemeTokens};
use crate::ui::{Screen, UiAction};

pub fn render_sidebar(
    ui: &mut Ui,
    t: &ThemeTokens,
    active_screen: Screen,
    theme_mode: &mut ThemeMode,
    actions: &mut Vec<UiAction>,
) {
    ui.add_space(16.0);

    // Folio wordmark + collapse button
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.label(
            RichText::new("Folio")
                .font(typography::display(24.0))
                .color(t.text),
        );
        ui.label(
            RichText::new("LOCAL")
                .font(typography::body(9.5))
                .color(t.accent)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let toggle = egui::Button::new(
                RichText::new("◧")
                    .font(typography::body(14.0))
                    .color(t.text_muted),
            )
            .fill(egui::Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, t.rule))
            .corner_radius(CornerRadius::same(6));
            if ui
                .add(toggle)
                .on_hover_text("Hide sidebar (Cmd+B / Ctrl+B)")
                .clicked()
            {
                actions.push(UiAction::ToggleSidebar);
            }
        });
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(8.0);

    // Library navigation
    for screen in Screen::NAV_ITEMS {
        let selected = active_screen == screen;
        let fill = if selected {
            t.card
        } else {
            egui::Color32::TRANSPARENT
        };
        let text_color = if selected { t.accent } else { t.text };
        let stroke = if selected {
            Stroke::new(1.5_f32, t.accent)
        } else {
            Stroke::NONE
        };

        let btn = egui::Button::new(
            RichText::new(screen.label())
                .font(typography::body(14.0))
                .color(text_color),
        )
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(egui::vec2(ui.available_width(), 34.0));

        if ui.add(btn).clicked() {
            actions.push(UiAction::Navigate(screen));
        }
    }

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(10.0);

    ui.label(
        RichText::new("PLAYERS")
            .font(typography::body(10.5))
            .color(t.text_muted)
            .strong(),
    );
    ui.add_space(4.0);

    for player_screen in [Screen::VideoPlayer, Screen::MusicPlayer] {
        let selected = active_screen == player_screen;
        let btn = egui::Button::new(
            RichText::new(player_screen.label())
                .font(typography::body(13.5))
                .color(if selected { t.accent } else { t.text }),
        )
        .fill(if selected {
            t.accent_soft
        } else {
            egui::Color32::TRANSPARENT
        })
        .corner_radius(CornerRadius::same(8))
        .min_size(egui::vec2(ui.available_width(), 32.0));

        if ui.add(btn).clicked() {
            actions.push(UiAction::Navigate(player_screen));
        }
    }

    // Bottom theme dropdown showing all available themes
    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.add_space(10.0);
        let selected_label = match *theme_mode {
            ThemeMode::FollowSystem => "Follow System".to_owned(),
            ThemeMode::Fixed(id) => id.tokens().name.to_owned(),
        };
        egui::ComboBox::from_id_salt("sidebar_theme_dropdown")
            .selected_text(selected_label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(theme_mode, ThemeMode::FollowSystem, "Follow System");
                for id in ThemeId::ALL {
                    ui.selectable_value(theme_mode, ThemeMode::Fixed(id), id.tokens().name);
                }
            });
        ui.add_space(4.0);
        ui.label(
            RichText::new("THEME")
                .font(typography::body(10.5))
                .color(t.text_muted)
                .strong(),
        );
    });
}
