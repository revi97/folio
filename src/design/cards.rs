use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::design::typography;
use crate::theme::ThemeTokens;

#[derive(Debug, Clone, Copy)]
pub struct CardSpec<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    pub badge: Option<&'a str>,
    pub cover_color: Color32,
    pub progress: Option<f32>,
    pub liked: bool,
    pub offline: bool,
    pub aspect: CardAspect,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardAspect {
    Poster, // 2:3
    Square, // 1:1
    Wide,   // 16:9
}

impl CardAspect {
    pub fn size(self, width: f32) -> Vec2 {
        match self {
            Self::Poster => Vec2::new(width, (width * 1.45).round()),
            Self::Square => Vec2::new(width, width),
            Self::Wide => Vec2::new(width, (width * 0.5625).round()),
        }
    }
}

/// Renders an editorial media card and returns its click `Response`.
pub fn media_card(ui: &mut Ui, t: &ThemeTokens, width: f32, spec: CardSpec<'_>) -> Response {
    let art_size = spec.aspect.size(width);
    let total_size = Vec2::new(width, art_size.y + 52.0);
    let (rect, response) = ui.allocate_exact_size(total_size, Sense::click());

    if !ui.is_rect_visible(rect) {
        return response;
    }

    let hovered = response.hovered();
    let art_rect = Rect::from_min_size(rect.min, art_size);
    let painter = ui.painter();

    // Soft editorial shadow
    let shadow_rect = art_rect.translate(Vec2::new(0.0, if hovered { 4.0 } else { 2.0 }));
    painter.rect_filled(shadow_rect, CornerRadius::same(10), t.shadow);

    // Artwork surface (fetched thumbnail if available, otherwise generated typographic paper cover)
    let rounding = CornerRadius::same(8);
    #[cfg(not(feature = "mock"))]
    let drew_art = if let Some(tex_id) = crate::artwork::lookup_texture(ui.ctx(), spec.title) {
        painter.image(
            tex_id,
            art_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        true
    } else {
        false
    };
    #[cfg(feature = "mock")]
    let drew_art = false;
    if !drew_art {
        paint_typographic_cover(painter, art_rect, rounding, spec.title, spec.cover_color, t);
    }

    // Thin border (accent on hover)
    let border_stroke = if hovered {
        Stroke::new(1.5_f32, t.accent)
    } else {
        Stroke::new(1.0_f32, t.rule)
    };
    painter.rect_stroke(art_rect, rounding, border_stroke, egui::StrokeKind::Inside);

    // Top-right badge (e.g. "4K", "EP 4", "OFFLINE")
    if let Some(badge) = spec.badge {
        let badge_pos = Pos2::new(art_rect.right() - 8.0, art_rect.top() + 8.0);
        let galley = painter.layout_no_wrap(badge.to_owned(), typography::body(10.5), t.on_accent);
        let pill_size = galley.size() + Vec2::new(12.0, 5.0);
        let pill_rect =
            Rect::from_min_size(Pos2::new(badge_pos.x - pill_size.x, badge_pos.y), pill_size);
        let pill_fill = if spec.offline {
            t.warning
        } else {
            Color32::from_rgba_unmultiplied(t.text.r(), t.text.g(), t.text.b(), 205)
        };
        let pill_text = if spec.offline { t.on_accent } else { t.bg };
        painter.rect_filled(pill_rect, CornerRadius::same(5), pill_fill);
        painter.galley(
            pill_rect.min + Vec2::new(6.0, 2.5),
            painter.layout_no_wrap(badge.to_owned(), typography::body(10.5), pill_text),
            pill_text,
        );
    }

    // Liked indicator
    if spec.liked {
        painter.text(
            Pos2::new(art_rect.left() + 10.0, art_rect.top() + 10.0),
            Align2::LEFT_TOP,
            "♥",
            typography::body(13.0),
            t.accent,
        );
    }

    // Hover play pill
    if hovered {
        let center = art_rect.center();
        painter.circle_filled(center, 20.0, t.accent);
        painter.text(
            center + Vec2::new(1.5, 0.0),
            Align2::CENTER_CENTER,
            "▶",
            typography::body(15.0),
            t.on_accent,
        );
    }

    // Resume progress bar
    if let Some(progress) = spec.progress {
        let bar_rect = Rect::from_min_max(
            Pos2::new(art_rect.left() + 8.0, art_rect.bottom() - 10.0),
            Pos2::new(art_rect.right() - 8.0, art_rect.bottom() - 6.0),
        );
        painter.rect_filled(
            bar_rect,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(0, 0, 0, 90),
        );
        let fill_w = (bar_rect.width() * progress.clamp(0.0, 1.0)).max(4.0);
        let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height()));
        painter.rect_filled(fill_rect, CornerRadius::same(2), t.accent);
    }

    // Title + subtitle below artwork (clipped to single line each so they never collide)
    let text_top = art_rect.bottom() + 8.0;
    let title_clip = Rect::from_min_size(Pos2::new(rect.left(), text_top), Vec2::new(width, 18.0));
    let title_galley = painter.layout_no_wrap(
        spec.title.to_owned(),
        typography::body(13.5),
        if hovered { t.accent } else { t.text },
    );
    painter
        .with_clip_rect(title_clip)
        .galley(title_clip.min, title_galley, t.text);

    let sub_clip = Rect::from_min_size(
        Pos2::new(rect.left(), text_top + 20.0),
        Vec2::new(width, 16.0),
    );
    let sub_galley = painter.layout_no_wrap(
        spec.subtitle.to_owned(),
        typography::body(12.0),
        t.text_muted,
    );
    painter
        .with_clip_rect(sub_clip)
        .galley(sub_clip.min, sub_galley, t.text_muted);

    response
}

/// Paints a tactile typographic cover (used as artwork placeholder / generated paper cover).
pub fn paint_typographic_cover(
    painter: &egui::Painter,
    rect: Rect,
    rounding: CornerRadius,
    title: &str,
    cover_color: Color32,
    t: &ThemeTokens,
) {
    painter.rect_filled(rect, rounding, cover_color);

    let contrast_ink = if is_light(cover_color) {
        Color32::from_rgba_unmultiplied(30, 26, 22, 215)
    } else {
        Color32::from_rgba_unmultiplied(245, 240, 232, 230)
    };

    if rect.width() < 70.0 {
        let initial = title.chars().next().unwrap_or('F').to_string();
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            initial,
            typography::display((rect.width() * 0.44).clamp(14.0, 22.0)),
            contrast_ink,
        );
        let _ = t;
        return;
    }

    // Subtle inner paper frame
    let inset = rect.shrink(8.0);
    let subtle_rule = if is_light(cover_color) {
        Color32::from_rgba_unmultiplied(30, 26, 22, 48)
    } else {
        Color32::from_rgba_unmultiplied(245, 240, 232, 48)
    };

    painter.rect_stroke(
        inset,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, subtle_rule),
        egui::StrokeKind::Inside,
    );

    // Decorative editorial band near top
    let band_y = inset.top() + 18.0;
    painter.line_segment(
        [
            Pos2::new(inset.left() + 8.0, band_y),
            Pos2::new(inset.right() - 8.0, band_y),
        ],
        Stroke::new(1.0_f32, subtle_rule),
    );

    // Serif cover title centered in artwork
    let title_galley = painter.layout(
        title.to_owned(),
        typography::display((rect.width() * 0.11).clamp(13.0, 20.0)),
        contrast_ink,
        (inset.width() - 16.0).max(40.0),
    );
    let text_pos = Pos2::new(
        inset.left() + 8.0,
        (inset.center().y - title_galley.size().y * 0.5).max(band_y + 8.0),
    );
    painter.galley(text_pos, title_galley, contrast_ink);

    let _ = t;
}

fn is_light(c: Color32) -> bool {
    let lum = 0.2126 * f32::from(c.r()) + 0.7152 * f32::from(c.g()) + 0.0722 * f32::from(c.b());
    lum > 150.0
}
