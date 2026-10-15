//! Shared typography, spacing and measured visual tokens.
//!
//! Theme installation is platform independent. Applications may install their own
//! egui fonts before applying the theme; this module never reads system files.
use egui::{Color32, FontFamily, FontId, Stroke, TextStyle, Vec2, vec2};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    #[default]
    Standard,
    Compact,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontRole {
    Body,
    Label,
    Caption,
    Title,
    Monospace,
    NodeTitle,
    PortLabel,
}

/// A single scale for every component, including menus and transient popups.
#[derive(Clone, Debug, PartialEq)]
pub struct Typography {
    pub body: FontId,
    pub label: FontId,
    pub caption: FontId,
    pub title: FontId,
    pub monospace: FontId,
    pub node_title: FontId,
    pub port_label: FontId,
}
impl Default for Typography {
    fn default() -> Self {
        Self {
            body: FontId::proportional(12.0),
            label: FontId::proportional(11.0),
            caption: FontId::proportional(10.0),
            title: FontId::proportional(13.0),
            monospace: FontId::monospace(11.0),
            node_title: FontId::proportional(13.0),
            port_label: FontId::proportional(10.0),
        }
    }
}
impl Typography {
    pub fn font(&self, role: FontRole) -> FontId {
        match role {
            FontRole::Body => &self.body,
            FontRole::Label => &self.label,
            FontRole::Caption => &self.caption,
            FontRole::Title => &self.title,
            FontRole::Monospace => &self.monospace,
            FontRole::NodeTitle => &self.node_title,
            FontRole::PortLabel => &self.port_label,
        }
        .clone()
    }
    /// Set a caller-installed family without changing the shared size scale.
    pub fn family(mut self, family: FontFamily) -> Self {
        for font in [
            &mut self.body,
            &mut self.label,
            &mut self.caption,
            &mut self.title,
            &mut self.node_title,
            &mut self.port_label,
        ] {
            font.family = family.clone();
        }
        self
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Spacing {
    pub item: Vec2,
    pub button_padding: Vec2,
    pub row_height: f32,
    pub input_height: f32,
    pub icon_size: f32,
    pub panel_padding: f32,
    pub indent: f32,
}
impl Default for Spacing {
    fn default() -> Self {
        Self {
            item: vec2(6.0, 5.0),
            button_padding: vec2(8.0, 4.0),
            row_height: 26.0,
            input_height: 28.0,
            icon_size: 16.0,
            panel_padding: 10.0,
            indent: 16.0,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeMetrics {
    pub width: f32,
    pub min_height: f32,
    pub compact_size: Vec2,
    pub small_size: Vec2,
    pub corner_radius: f32,
    pub border_width: f32,
    pub port_pitch: f32,
    pub port_start: f32,
    pub port_radius: f32,
    pub connection_width: f32,
    pub connection_lead: f32,
    pub fill: Color32,
    pub selected_fill: Color32,
    pub neutral_border: Color32,
    pub port_label: Color32,
}
impl Default for NodeMetrics {
    fn default() -> Self {
        Self {
            width: 230.0,
            min_height: 80.0,
            compact_size: vec2(170.0, 64.0),
            small_size: vec2(64.0, 64.0),
            corner_radius: 4.0,
            border_width: 2.0,
            port_pitch: 16.0,
            port_start: 46.0,
            port_radius: 4.0,
            connection_width: 2.0,
            connection_lead: 24.0,
            fill: rgb(0x1a1b1d),
            selected_fill: rgb(0x0f1011),
            neutral_border: rgb(0x343434),
            port_label: rgb(0x909090),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    pub window: Color32,
    pub panel: Color32,
    pub section: Color32,
    pub canvas: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub input: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub bright: Color32,
    pub accent: Color32,
    pub focus: Color32,
    pub selection: Color32,
    pub error: Color32,
    pub category_colors: [Color32; 9],
    pub typography: Typography,
    pub spacing: Spacing,
    pub node: NodeMetrics,
    pub corner_radius: f32,
}
impl Default for Tokens {
    fn default() -> Self {
        Self {
            window: Color32::from_rgb(24, 24, 24),
            panel: Color32::from_rgb(42, 42, 42),
            section: Color32::from_rgb(49, 49, 49),
            canvas: Color32::from_rgb(42, 42, 42),
            control: Color32::from_rgb(35, 35, 35),
            control_hover: Color32::from_rgb(53, 53, 53),
            input: Color32::from_rgb(16, 16, 16),
            border: Color32::from_rgb(56, 56, 56),
            text: Color32::from_rgb(144, 144, 144),
            muted: Color32::from_rgb(105, 105, 105),
            bright: Color32::from_rgb(224, 224, 224),
            accent: Color32::from_rgb(190, 171, 51),
            focus: Color32::from_rgb(20, 146, 230),
            selection: Color32::from_rgb(45, 66, 80),
            error: Color32::from_rgb(208, 118, 102),
            category_colors: [
                rgb(0x94ac5c),
                rgb(0x55a07a),
                rgb(0x5892a5),
                rgb(0xa2dcbe),
                rgb(0xd39467),
                rgb(0xad5590),
                rgb(0x60538f),
                rgb(0xc86275),
                rgb(0xb390a6),
            ],
            typography: Typography::default(),
            spacing: Spacing::default(),
            node: NodeMetrics::default(),
            corner_radius: 3.0,
        }
    }
}
impl Tokens {
    pub fn get(ctx: &egui::Context) -> Arc<Self> {
        tokens(ctx)
    }
    pub fn font(&self, role: FontRole) -> FontId {
        self.typography.font(role)
    }
    pub fn category_color(&self, index: usize) -> Color32 {
        self.category_colors[index % self.category_colors.len()]
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theme {
    pub tokens: Tokens,
    pub density: Density,
}
impl Theme {
    pub fn compact() -> Self {
        let mut theme = Self {
            density: Density::Compact,
            ..Self::default()
        };
        theme.tokens.spacing.row_height = 24.0;
        theme.tokens.spacing.input_height = 26.0;
        theme.tokens.spacing.item.y = 3.0;
        theme.tokens.spacing.panel_padding = 8.0;
        theme
    }
    pub fn apply(&self, ctx: &egui::Context) {
        let t = &self.tokens;
        let mut style = egui::Style::default();
        style
            .text_styles
            .insert(TextStyle::Body, t.font(FontRole::Body));
        style
            .text_styles
            .insert(TextStyle::Button, t.font(FontRole::Label));
        style
            .text_styles
            .insert(TextStyle::Small, t.font(FontRole::Caption));
        style
            .text_styles
            .insert(TextStyle::Heading, t.font(FontRole::Title));
        style
            .text_styles
            .insert(TextStyle::Monospace, t.font(FontRole::Monospace));
        style.spacing.item_spacing = t.spacing.item;
        style.spacing.button_padding = t.spacing.button_padding;
        style.spacing.interact_size = vec2(24.0, t.spacing.row_height);
        style.visuals = egui::Visuals::dark();
        style.visuals.override_text_color = Some(t.text);
        style.visuals.panel_fill = t.panel;
        style.visuals.window_fill = t.control;
        style.visuals.extreme_bg_color = t.input;
        style.visuals.faint_bg_color = t.section;
        style.visuals.selection.bg_fill = t.selection;
        style.visuals.selection.stroke = Stroke::new(1.0, t.focus);
        style.visuals.window_stroke = Stroke::new(1.0, t.border);
        style.visuals.window_corner_radius = 5.into();
        style.visuals.widgets.noninteractive.bg_fill = t.control;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
        // Flat controls are the default. Input borders are explicit in widgets that need them.
        style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text);
        style.visuals.widgets.hovered.bg_fill = t.control_hover;
        style.visuals.widgets.hovered.weak_bg_fill = t.control_hover;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, t.bright);
        style.visuals.widgets.active.bg_fill = t.selection;
        style.visuals.widgets.active.weak_bg_fill = t.selection;
        style.visuals.widgets.active.bg_stroke = Stroke::NONE;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, t.bright);
        style.visuals.widgets.inactive.corner_radius = 2.into();
        style.visuals.widgets.hovered.corner_radius = 2.into();
        style.visuals.widgets.active.corner_radius = 2.into();
        style.animation_time = 0.0;
        ctx.set_theme(egui::Theme::Dark);
        ctx.set_style_of(egui::Theme::Dark, style);
        ctx.data_mut(|data| {
            data.insert_temp(egui::Id::new("gaea-ui-theme-tokens"), Arc::new(t.clone()))
        });
    }
}
pub fn tokens(ctx: &egui::Context) -> Arc<Tokens> {
    ctx.data(|data| data.get_temp::<Arc<Tokens>>(egui::Id::new("gaea-ui-theme-tokens")))
        .unwrap_or_else(|| Arc::new(Tokens::default()))
}
pub fn font(ctx: &egui::Context, role: FontRole) -> FontId {
    tokens(ctx).font(role)
}
const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typography_is_shared_in_both_densities() {
        let standard = Theme::default();
        let compact = Theme::compact();
        assert_eq!(standard.tokens.typography, compact.tokens.typography);
        assert_eq!(standard.tokens.typography.body.size, 12.0);
        assert_eq!(compact.tokens.typography.title.size, 13.0);
        assert!(compact.tokens.spacing.row_height < standard.tokens.spacing.row_height);
    }
    #[test]
    fn installing_tokens_preserves_custom_colors() {
        let ctx = egui::Context::default();
        let mut theme = Theme::default();
        theme.tokens.accent = Color32::RED;
        theme.apply(&ctx);
        assert_eq!(tokens(&ctx).accent, Color32::RED);
    }
}
