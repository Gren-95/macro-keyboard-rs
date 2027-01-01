//! Colours and type: a dark desk mat with keycaps on it.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Theme, Visuals,
};

pub const MAT: Color32 = Color32::from_rgb(0x25, 0x3B, 0x3E);
pub const MAT_SHADE: Color32 = Color32::from_rgb(0x1C, 0x2E, 0x31);
pub const MAT_LINE: Color32 = Color32::from_rgb(0x45, 0x60, 0x63);
pub const INK: Color32 = Color32::from_rgb(0x1C, 0x2A, 0x2D);
pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xED, 0xEA);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xA6, 0xBA, 0xB8);
pub const YOLK: Color32 = Color32::from_rgb(0xF4, 0xB9, 0x3A);
pub const GOOD: Color32 = Color32::from_rgb(0x9A, 0xDB, 0xA8);
pub const BAD: Color32 = Color32::from_rgb(0xFF, 0xA0, 0x8A);

const SLATE: Color32 = Color32::from_rgb(0x4C, 0x6A, 0x73);
const SLATE_HOVER: Color32 = Color32::from_rgb(0x5A, 0x7A, 0x83);
const BOLD: &str = "bold";

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.text_styles.insert(TextStyle::Body, regular(15.0));
        style.text_styles.insert(TextStyle::Button, regular(15.0));
        style.text_styles.insert(TextStyle::Heading, bold(26.0));
    });
}

/// The bundled faces first, with egui's own behind them for symbols.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &[u8]); 2] = [
        (
            "medium",
            include_bytes!("../../assets/fonts/NationalPark-Medium.ttf"),
        ),
        (
            BOLD,
            include_bytes!("../../assets/fonts/NationalPark-Bold.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    let mut bold_family = proportional.clone();
    proportional.insert(0, "medium".into());
    bold_family.insert(0, BOLD.into());
    fonts
        .families
        .insert(FontFamily::Name(BOLD.into()), bold_family);
    fonts
}

fn visuals() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = MAT;
    visuals.window_fill = MAT_SHADE;
    visuals.window_stroke = Stroke::new(1.0, MAT_LINE);
    visuals.extreme_bg_color = MAT_SHADE;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = YOLK;
    visuals.selection.stroke = Stroke::new(1.0, INK);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, MAT_LINE);
    for (widget, fill) in [
        (&mut widgets.inactive, SLATE),
        (&mut widgets.hovered, SLATE_HOVER),
        (&mut widgets.active, SLATE_HOVER),
        (&mut widgets.open, SLATE_HOVER),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.corner_radius = CornerRadius::same(5);
        widget.expansion = 0.0;
    }
    visuals
}
