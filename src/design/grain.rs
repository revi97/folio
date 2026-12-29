use egui::{Color32, ColorImage, Rect, TextureHandle, TextureOptions, Ui};

use crate::theme::ThemeTokens;

/// Cached subtle paper grain texture.
#[derive(Default)]
pub struct PaperGrain {
    texture: Option<TextureHandle>,
}

impl PaperGrain {
    pub fn paint(&mut self, ui: &Ui, rect: Rect, t: &ThemeTokens) {
        if t.grain_alpha == 0 {
            return;
        }
        let tex = self.texture.get_or_insert_with(|| {
            let size = 128usize;
            let mut pixels = Vec::with_capacity(size * size);
            let mut seed: u32 = 0x9E37_79B9;
            for _ in 0..(size * size) {
                // Deterministic xorshift32 noise for fine paper fiber
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let n = (seed & 0xFF) as u8;
                let v = if n > 128 { 255 } else { 0 };
                let a = (n % 14).saturating_add(2);
                pixels.push(Color32::from_rgba_unmultiplied(v, v, v, a));
            }
            let image = ColorImage {
                size: [size, size],
                pixels,
            };
            ui.ctx()
                .load_texture("folio_paper_grain", image, TextureOptions::LINEAR_REPEAT)
        });

        let uv = Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(rect.width() / 128.0, rect.height() / 128.0),
        );
        let tint = Color32::from_rgba_unmultiplied(255, 255, 255, t.grain_alpha * 2);
        ui.painter().image(tex.id(), rect, uv, tint);
    }
}
