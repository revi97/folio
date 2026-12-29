use egui::Color32;

/// Semantic design tokens for a Folio theme.
/// Adding a new theme only requires adding a `ThemeTokens` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeTokens {
    pub id: ThemeId,
    pub name: &'static str,
    pub is_dark: bool,
    /// Primary canvas background
    pub bg: Color32,
    /// Slightly elevated surface (sidebar, bottom music bar)
    pub surface: Color32,
    /// Card / popover / input surface
    pub card: Color32,
    /// Hovered card or row surface
    pub card_hover: Color32,
    /// Primary ink / body text
    pub text: Color32,
    /// Secondary / metadata text (must still meet WCAG AA >= 4.5:1 on bg)
    pub text_muted: Color32,
    /// Primary accent (terracotta, crimson, warm amber, etc.)
    pub accent: Color32,
    /// Subtle tinted accent fill for active pills / badges
    pub accent_soft: Color32,
    /// Text/icon color rendered on top of `accent`
    pub on_accent: Color32,
    /// Thin editorial hairline rule
    pub rule: Color32,
    /// Subtle paper grain overlay alpha (0..255)
    pub grain_alpha: u8,
    /// Soft card shadow color
    pub shadow: Color32,
    /// Status colors
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeId {
    Paper,
    Newsprint,
    Sepia,
    Wire,
    Ink,
    Midnight,
    Forest,
}

impl ThemeId {
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Paper,
        ThemeId::Newsprint,
        ThemeId::Sepia,
        ThemeId::Wire,
        ThemeId::Ink,
        ThemeId::Midnight,
        ThemeId::Forest,
    ];

    pub fn tokens(self) -> ThemeTokens {
        match self {
            ThemeId::Paper => PAPER,
            ThemeId::Newsprint => NEWSPRINT,
            ThemeId::Sepia => SEPIA,
            ThemeId::Wire => WIRE,
            ThemeId::Ink => INK,
            ThemeId::Midnight => MIDNIGHT,
            ThemeId::Forest => FOREST,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            ThemeId::Paper => "paper",
            ThemeId::Newsprint => "newsprint",
            ThemeId::Sepia => "sepia",
            ThemeId::Wire => "wire",
            ThemeId::Ink => "ink",
            ThemeId::Midnight => "midnight",
            ThemeId::Forest => "forest",
        }
    }
}

pub const PAPER: ThemeTokens = ThemeTokens {
    id: ThemeId::Paper,
    name: "Paper",
    is_dark: false,
    bg: Color32::from_rgb(0xF4, 0xEF, 0xE6),
    surface: Color32::from_rgb(0xEC, 0xE5, 0xD9),
    card: Color32::from_rgb(0xFA, 0xF7, 0xF2),
    card_hover: Color32::from_rgb(0xFF, 0xFD, 0xF9),
    text: Color32::from_rgb(0x26, 0x22, 0x1C),
    text_muted: Color32::from_rgb(0x63, 0x5B, 0x50),
    accent: Color32::from_rgb(0xB4, 0x53, 0x2A),
    accent_soft: Color32::from_rgba_premultiplied(0xB4, 0x53, 0x2A, 28),
    on_accent: Color32::from_rgb(0xFF, 0xFB, 0xF7),
    rule: Color32::from_rgb(0xD9, 0xD0, 0xC1),
    grain_alpha: 10,
    shadow: Color32::from_rgba_premultiplied(0x26, 0x22, 0x1C, 18),
    success: Color32::from_rgb(0x2E, 0x6F, 0x40),
    warning: Color32::from_rgb(0x9A, 0x5B, 0x13),
    error: Color32::from_rgb(0xA3, 0x26, 0x2A),
};

pub const NEWSPRINT: ThemeTokens = ThemeTokens {
    id: ThemeId::Newsprint,
    name: "Newsprint",
    is_dark: false,
    bg: Color32::from_rgb(0xE9, 0xE7, 0xE1),
    surface: Color32::from_rgb(0xDF, 0xDD, 0xD6),
    card: Color32::from_rgb(0xF3, 0xF2, 0xEE),
    card_hover: Color32::from_rgb(0xFA, 0xF9, 0xF6),
    text: Color32::from_rgb(0x1B, 0x1B, 0x1B),
    text_muted: Color32::from_rgb(0x55, 0x55, 0x52),
    accent: Color32::from_rgb(0xA3, 0x26, 0x2A),
    accent_soft: Color32::from_rgba_premultiplied(0xA3, 0x26, 0x2A, 26),
    on_accent: Color32::from_rgb(0xFF, 0xFA, 0xFA),
    rule: Color32::from_rgb(0xC9, 0xC6, 0xBE),
    grain_alpha: 12,
    shadow: Color32::from_rgba_premultiplied(0x1B, 0x1B, 0x1B, 18),
    success: Color32::from_rgb(0x27, 0x67, 0x38),
    warning: Color32::from_rgb(0x94, 0x54, 0x10),
    error: Color32::from_rgb(0xA3, 0x26, 0x2A),
};

pub const SEPIA: ThemeTokens = ThemeTokens {
    id: ThemeId::Sepia,
    name: "Sepia",
    is_dark: false,
    bg: Color32::from_rgb(0xEA, 0xDC, 0xC3),
    surface: Color32::from_rgb(0xE1, 0xD1, 0xB4),
    card: Color32::from_rgb(0xF3, 0xE8, 0xD3),
    card_hover: Color32::from_rgb(0xF9, 0xF0, 0xDF),
    text: Color32::from_rgb(0x3B, 0x2F, 0x20),
    text_muted: Color32::from_rgb(0x64, 0x52, 0x3C),
    accent: Color32::from_rgb(0x8A, 0x5A, 0x2B),
    accent_soft: Color32::from_rgba_premultiplied(0x8A, 0x5A, 0x2B, 28),
    on_accent: Color32::from_rgb(0xFF, 0xFA, 0xF2),
    rule: Color32::from_rgb(0xCB, 0xB8, 0x99),
    grain_alpha: 11,
    shadow: Color32::from_rgba_premultiplied(0x3B, 0x2F, 0x20, 20),
    success: Color32::from_rgb(0x34, 0x66, 0x35),
    warning: Color32::from_rgb(0x8A, 0x52, 0x10),
    error: Color32::from_rgb(0x99, 0x2B, 0x26),
};

pub const WIRE: ThemeTokens = ThemeTokens {
    id: ThemeId::Wire,
    name: "Wire",
    is_dark: false,
    bg: Color32::from_rgb(0xF7, 0xF8, 0xFA),
    surface: Color32::from_rgb(0xEE, 0xF0, 0xF4),
    card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    card_hover: Color32::from_rgb(0xF2, 0xF4, 0xF8),
    text: Color32::from_rgb(0x14, 0x18, 0x1F),
    text_muted: Color32::from_rgb(0x4E, 0x56, 0x66),
    accent: Color32::from_rgb(0x24, 0x57, 0xA6),
    accent_soft: Color32::from_rgba_premultiplied(0x24, 0x57, 0xA6, 24),
    on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    rule: Color32::from_rgb(0xC9, 0xD0, 0xDC),
    grain_alpha: 0,
    shadow: Color32::from_rgba_premultiplied(0x14, 0x18, 0x1F, 12),
    success: Color32::from_rgb(0x1F, 0x6E, 0x43),
    warning: Color32::from_rgb(0x9A, 0x5B, 0x13),
    error: Color32::from_rgb(0xB3, 0x26, 0x1E),
};

pub const INK: ThemeTokens = ThemeTokens {
    id: ThemeId::Ink,
    name: "Ink",
    is_dark: true,
    bg: Color32::from_rgb(0x15, 0x17, 0x1A),
    surface: Color32::from_rgb(0x1C, 0x1F, 0x24),
    card: Color32::from_rgb(0x22, 0x26, 0x2C),
    card_hover: Color32::from_rgb(0x2A, 0x2F, 0x36),
    text: Color32::from_rgb(0xE8, 0xE3, 0xD8),
    text_muted: Color32::from_rgb(0xA8, 0xA2, 0x96),
    accent: Color32::from_rgb(0xD9, 0x8E, 0x5F),
    accent_soft: Color32::from_rgba_premultiplied(0xD9, 0x8E, 0x5F, 34),
    on_accent: Color32::from_rgb(0x15, 0x17, 0x1A),
    rule: Color32::from_rgb(0x32, 0x37, 0x40),
    grain_alpha: 6,
    shadow: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 64),
    success: Color32::from_rgb(0x7A, 0xC4, 0x8B),
    warning: Color32::from_rgb(0xE3, 0xAE, 0x5B),
    error: Color32::from_rgb(0xE0, 0x70, 0x70),
};

pub const MIDNIGHT: ThemeTokens = ThemeTokens {
    id: ThemeId::Midnight,
    name: "Midnight",
    is_dark: true,
    bg: Color32::from_rgb(0x0D, 0x10, 0x20),
    surface: Color32::from_rgb(0x13, 0x17, 0x2B),
    card: Color32::from_rgb(0x1A, 0x20, 0x38),
    card_hover: Color32::from_rgb(0x22, 0x29, 0x46),
    text: Color32::from_rgb(0xE4, 0xE7, 0xF5),
    text_muted: Color32::from_rgb(0x9E, 0xA5, 0xC4),
    accent: Color32::from_rgb(0x8C, 0x9E, 0xFF),
    accent_soft: Color32::from_rgba_premultiplied(0x8C, 0x9E, 0xFF, 34),
    on_accent: Color32::from_rgb(0x0D, 0x10, 0x20),
    rule: Color32::from_rgb(0x29, 0x30, 0x50),
    grain_alpha: 5,
    shadow: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 72),
    success: Color32::from_rgb(0x79, 0xC9, 0x9E),
    warning: Color32::from_rgb(0xE8, 0xB8, 0x6B),
    error: Color32::from_rgb(0xEB, 0x78, 0x82),
};

pub const FOREST: ThemeTokens = ThemeTokens {
    id: ThemeId::Forest,
    name: "Forest",
    is_dark: true,
    bg: Color32::from_rgb(0x14, 0x20, 0x19),
    surface: Color32::from_rgb(0x1A, 0x29, 0x20),
    card: Color32::from_rgb(0x21, 0x33, 0x28),
    card_hover: Color32::from_rgb(0x29, 0x3F, 0x32),
    text: Color32::from_rgb(0xE3, 0xEB, 0xDD),
    text_muted: Color32::from_rgb(0xA3, 0xB2, 0x9C),
    accent: Color32::from_rgb(0xA8, 0xC6, 0x86),
    accent_soft: Color32::from_rgba_premultiplied(0xA8, 0xC6, 0x86, 34),
    on_accent: Color32::from_rgb(0x14, 0x20, 0x19),
    rule: Color32::from_rgb(0x2F, 0x45, 0x37),
    grain_alpha: 6,
    shadow: Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 68),
    success: Color32::from_rgb(0x8E, 0xCF, 0x94),
    warning: Color32::from_rgb(0xDF, 0xB6, 0x68),
    error: Color32::from_rgb(0xE2, 0x7A, 0x7A),
};

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(c: Color32) -> f64 {
        fn channel(v: u8) -> f64 {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    fn contrast_ratio(a: Color32, b: Color32) -> f64 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn all_themes_meet_wcag_aa_contrast() {
        for id in ThemeId::ALL {
            let t = id.tokens();
            let text_on_bg = contrast_ratio(t.text, t.bg);
            assert!(
                text_on_bg >= 4.5,
                "{} text/bg contrast {:.2} < 4.5",
                t.name,
                text_on_bg
            );
            let muted_on_bg = contrast_ratio(t.text_muted, t.bg);
            assert!(
                muted_on_bg >= 4.5,
                "{} text_muted/bg contrast {:.2} < 4.5",
                t.name,
                muted_on_bg
            );
            let text_on_card = contrast_ratio(t.text, t.card);
            assert!(
                text_on_card >= 4.5,
                "{} text/card contrast {:.2} < 4.5",
                t.name,
                text_on_card
            );
            let on_accent = contrast_ratio(t.on_accent, t.accent);
            assert!(
                on_accent >= 4.5,
                "{} on_accent/accent contrast {:.2} < 4.5",
                t.name,
                on_accent
            );
        }
    }
}
