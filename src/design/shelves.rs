use egui::{CornerRadius, RichText, Stroke, Ui};

use crate::design::typography;
use crate::theme::ThemeTokens;

/// Spotify-style horizontal shelf header with serif title and optional "See all" button.
pub fn shelf_header(ui: &mut Ui, t: &ThemeTokens, title: &str, action_label: Option<&str>) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .font(typography::display(20.0))
                .color(t.text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(label) = action_label {
                let btn = egui::Button::new(
                    RichText::new(label)
                        .font(typography::body(12.5))
                        .color(t.text_muted),
                )
                .fill(egui::Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0_f32, t.rule))
                .corner_radius(CornerRadius::same(14));
                if ui.add(btn).clicked() {
                    clicked = true;
                }
            }
        });
    });
    ui.add_space(8.0);
    clicked
}

/// Renders a horizontal scrollable shelf of cards.
pub fn horizontal_shelf(ui: &mut Ui, id_salt: &str, add_contents: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::horizontal()
        .id_salt(id_salt)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                add_contents(ui);
            });
            ui.add_space(6.0);
        });
}
