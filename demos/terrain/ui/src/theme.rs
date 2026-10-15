//! Reconstructed flat editor tokens measured from the public Gaea 2 UI reference.
//! No vendor artwork, fonts or resource payloads are embedded.
use egui::{Color32, FontId};

pub const WINDOW: Color32 = Color32::from_rgb(24, 24, 24);
pub const GRAPH: Color32 = Color32::from_rgb(42, 42, 42);
pub const SECTION: Color32 = Color32::from_rgb(49, 49, 49);
pub const TILE: Color32 = Color32::from_rgb(35, 35, 35);
pub const BORDER: Color32 = Color32::from_rgb(56, 56, 56);
pub const MUTED: Color32 = Color32::from_rgb(110, 110, 110);
pub const TEXT: Color32 = Color32::from_rgb(150, 150, 150);
pub const LIGHT: Color32 = Color32::from_rgb(196, 196, 196);
pub const GOLD: Color32 = Color32::from_rgb(190, 171, 51);
pub const CATEGORIES: [(&str, Color32); 9] = [
    ("Primitive", Color32::from_rgb(148, 172, 92)),
    ("Terrain", Color32::from_rgb(85, 160, 122)),
    ("Modify", Color32::from_rgb(88, 146, 165)),
    ("Surface", Color32::from_rgb(162, 220, 190)),
    ("Simulate", Color32::from_rgb(211, 148, 103)),
    ("Derive", Color32::from_rgb(173, 85, 144)),
    ("Colorize", Color32::from_rgb(96, 83, 143)),
    ("Output", Color32::from_rgb(200, 98, 117)),
    ("Utility", Color32::from_rgb(179, 144, 166)),
];

pub fn color(category: &str) -> Color32 {
    CATEGORIES
        .iter()
        .find(|(name, _)| *name == category)
        .map(|(_, c)| *c)
        .unwrap_or(TEXT)
}

pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let override_path = std::env::var("GAEA_UI_FONT").ok();
    let regular = override_path
        .as_deref()
        .into_iter()
        .chain([
            "/usr/share/fonts/TTF/Segoe-UI-Variable-Static-Text.ttf",
            "C:/Windows/Fonts/segoeui.ttf",
        ])
        .find_map(|path| std::fs::read(path).ok());
    if let Some(bytes) = regular {
        fonts.font_data.insert(
            "system-segoe".into(),
            egui::FontData::from_owned(bytes).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "system-segoe".into());
    }
    let semibold = [
        "/usr/share/fonts/TTF/Segoe-UI-Variable-Static-Text-Semibold.ttf",
        "C:/Windows/Fonts/seguisb.ttf",
        "C:/Windows/Fonts/segoeuib.ttf",
    ]
    .into_iter()
    .find_map(|path| std::fs::read(path).ok());
    if let Some(bytes) = semibold {
        fonts.font_data.insert(
            "system-segoe-semibold".into(),
            egui::FontData::from_owned(bytes).into(),
        );
        let mut fallback = fonts
            .families
            .get(&egui::FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        fallback.insert(0, "system-segoe-semibold".into());
        fonts
            .families
            .insert(egui::FontFamily::Name("semibold".into()), fallback);
    } else {
        fonts.families.insert(
            egui::FontFamily::Name("semibold".into()),
            fonts
                .families
                .get(&egui::FontFamily::Proportional)
                .cloned()
                .unwrap_or_default(),
        );
    }
    ctx.set_fonts(fonts);
    let mut shared = gaea_ui::theme::Theme::default();
    shared.tokens.typography.node_title =
        FontId::new(13.0, egui::FontFamily::Name("semibold".into()));
    shared.tokens.typography.port_label =
        FontId::new(10.0, egui::FontFamily::Name("semibold".into()));
    shared.apply(ctx);
}
