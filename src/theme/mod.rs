pub mod tokens;

pub use tokens::{ThemeId, ThemeTokens};

/// User theme preference: either follow OS light/dark or pin a specific theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    FollowSystem,
    Fixed(ThemeId),
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::Fixed(ThemeId::Paper)
    }
}

impl ThemeMode {
    pub fn resolve(self, ctx: &egui::Context) -> ThemeTokens {
        match self {
            Self::Fixed(id) => id.tokens(),
            Self::FollowSystem => {
                let system_dark = ctx.style().visuals.dark_mode;
                if system_dark {
                    ThemeId::Ink.tokens()
                } else {
                    ThemeId::Paper.tokens()
                }
            }
        }
    }
}

/// Apply the resolved theme tokens to egui's global visuals.
pub fn apply_to_egui(ctx: &egui::Context, t: &ThemeTokens) {
    let mut visuals = if t.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = t.bg;
    visuals.window_fill = t.card;
    visuals.faint_bg_color = t.surface;
    visuals.extreme_bg_color = t.surface;
    visuals.override_text_color = Some(t.text);

    visuals.widgets.noninteractive.bg_fill = t.surface;
    visuals.widgets.noninteractive.weak_bg_fill = t.surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, t.rule);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, t.text);

    visuals.widgets.inactive.bg_fill = t.card;
    visuals.widgets.inactive.weak_bg_fill = t.card;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, t.rule);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, t.text);

    visuals.widgets.hovered.bg_fill = t.card_hover;
    visuals.widgets.hovered.weak_bg_fill = t.card_hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, t.accent);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, t.text);

    visuals.widgets.active.bg_fill = t.accent_soft;
    visuals.widgets.active.weak_bg_fill = t.accent_soft;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, t.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, t.text);

    visuals.selection.bg_fill = t.accent_soft;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, t.accent);

    visuals.window_stroke = egui::Stroke::new(1.0_f32, t.rule);
    visuals.window_corner_radius = egui::CornerRadius::same(10);

    ctx.set_visuals(visuals);
}
