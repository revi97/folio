use egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};

const FRAUNCES_TTF: &[u8] = include_bytes!("../../assets/fonts/Fraunces.ttf");
const INTER_TTF: &[u8] = include_bytes!("../../assets/fonts/Inter.ttf");

pub fn serif_family() -> FontFamily {
    FontFamily::Name("fraunces".into())
}

/// Install bundled Fraunces (serif) and Inter (sans) fonts into egui.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "fraunces".to_owned(),
        FontData::from_static(FRAUNCES_TTF).into(),
    );
    fonts
        .font_data
        .insert("inter".to_owned(), FontData::from_static(INTER_TTF).into());

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "inter".to_owned());

    fonts.families.insert(
        serif_family(),
        vec!["fraunces".to_owned(), "inter".to_owned()],
    );

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::new(26.0, serif_family()));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.0, FontFamily::Proportional),
    );
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    ctx.set_style(style);
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, serif_family())
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}
