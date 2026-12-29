use egui::{Color32, Mesh, Pos2, Rect, Ui, epaint::Vertex};

use crate::theme::ThemeTokens;

/// Paints a soft vertical color wash from `art_color` into `t.bg` across the top of a detail page.
pub fn paint_color_wash(ui: &Ui, rect: Rect, art_color: Color32, t: &ThemeTokens) {
    let wash_height = (rect.height() * 0.48).clamp(180.0, 320.0);
    let wash_rect = Rect::from_min_size(rect.min, egui::vec2(rect.width(), wash_height));

    let top_color = blend(art_color, t.bg, if t.is_dark { 0.34 } else { 0.24 });
    let bottom_color = Color32::TRANSPARENT;

    let mut mesh = Mesh::default();
    let idx = mesh.vertices.len() as u32;
    let corners = [
        (wash_rect.left_top(), top_color),
        (wash_rect.right_top(), top_color),
        (wash_rect.right_bottom(), bottom_color),
        (wash_rect.left_bottom(), bottom_color),
    ];
    for (pos, color) in corners {
        mesh.vertices.push(Vertex {
            pos,
            uv: Pos2::ZERO,
            color,
        });
    }
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx, idx + 2, idx + 3);
    ui.painter().add(mesh);
}

fn blend(fg: Color32, bg: Color32, alpha: f32) -> Color32 {
    let inv = 1.0 - alpha;
    let r = (f32::from(fg.r()) * alpha + f32::from(bg.r()) * inv).round() as u8;
    let g = (f32::from(fg.g()) * alpha + f32::from(bg.g()) * inv).round() as u8;
    let b = (f32::from(fg.b()) * alpha + f32::from(bg.b()) * inv).round() as u8;
    Color32::from_rgb(r, g, b)
}
