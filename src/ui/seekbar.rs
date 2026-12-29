use egui::{Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Interactive seekbar supporting both instant tap-to-seek and smooth drag-to-seek.
/// Returns `Some(new_secs)` when the user taps or drags to a new position.
pub fn tap_seek_bar(
    ui: &mut Ui,
    width: f32,
    position_secs: u32,
    duration_secs: u32,
    accent: Color32,
    track_bg: Color32,
) -> Option<u32> {
    let dur = duration_secs.max(1);
    let desired = Vec2::new(width.max(80.0), 20.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    let mut new_pos = None;
    if (resp.clicked() || resp.dragged())
        && let Some(pointer) = resp.interact_pointer_pos()
    {
        let frac = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        new_pos = Some((frac * dur as f32).round() as u32);
    }

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let display_pos = new_pos.unwrap_or(position_secs).min(dur);
        let frac = (display_pos as f32 / dur as f32).clamp(0.0, 1.0);

        let track_h = if resp.hovered() || resp.dragged() {
            6.0
        } else {
            4.0
        };
        let track_rect = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), track_h));
        painter.rect_filled(track_rect, CornerRadius::same(3), track_bg);

        let fill_w = (track_rect.width() * frac).max(0.0);
        let fill_rect = Rect::from_min_size(track_rect.min, Vec2::new(fill_w, track_h));
        painter.rect_filled(fill_rect, CornerRadius::same(3), accent);

        let thumb_x = track_rect.left() + fill_w;
        let thumb_r = if resp.hovered() || resp.dragged() {
            7.0
        } else {
            5.5
        };
        painter.circle(
            Pos2::new(thumb_x, track_rect.center().y),
            thumb_r,
            Color32::WHITE,
            Stroke::new(1.5_f32, accent),
        );
    }

    new_pos
}
