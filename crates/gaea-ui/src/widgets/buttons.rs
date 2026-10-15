use crate::{
    icons::{Glyph, paint_icon},
    theme::{FontRole, tokens},
};
use egui::{
    Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, WidgetType,
    vec2,
};

/// A borderless command/menu button with one explicit focus outline.
pub struct FlatButton<'a> {
    pub label: &'a str,
    pub icon: Option<Glyph>,
    pub selected: bool,
    pub min_width: f32,
}
impl<'a> FlatButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            selected: false,
            min_width: 0.0,
        }
    }
    pub fn icon(mut self, icon: Glyph) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }
    pub fn show(self, ui: &mut Ui) -> Response {
        ui.add(self)
    }
}
impl Widget for FlatButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let font = t.font(FontRole::Label);
        let galley = ui.painter().layout_no_wrap(self.label.into(), font, t.text);
        let icon_width = if self.icon.is_some() {
            t.spacing.icon_size + t.spacing.item.x
        } else {
            0.0
        };
        let width =
            (galley.size().x + icon_width + t.spacing.button_padding.x * 2.0).max(self.min_width);
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, t.spacing.row_height), Sense::click());
        paint_button(ui, rect, &response, self.selected);
        let mut left = rect.left() + t.spacing.button_padding.x;
        if let Some(icon) = self.icon {
            let icon_rect = Rect::from_center_size(
                egui::pos2(left + t.spacing.icon_size * 0.5, rect.center().y),
                Vec2::splat(t.spacing.icon_size),
            );
            paint_icon(
                ui.painter(),
                icon_rect,
                icon,
                if response.hovered() { t.bright } else { t.text },
            );
            left += icon_width;
        }
        ui.painter().galley(
            egui::pos2(left, rect.center().y - galley.size().y * 0.5),
            galley,
            if response.hovered() { t.bright } else { t.text },
        );
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), self.label));
        response
    }
}
pub fn flat_button(ui: &mut Ui, label: &str) -> Response {
    FlatButton::new(label).show(ui)
}
pub fn icon_button(ui: &mut Ui, glyph: Glyph, label: &str) -> Response {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(t.spacing.row_height), Sense::hover());
    icon_button_at(ui, rect, glyph, label)
}
pub fn icon_button_at(ui: &Ui, rect: Rect, glyph: Glyph, label: &str) -> Response {
    let t = tokens(ui.ctx());
    let response = ui.interact(
        rect,
        ui.id().with((
            "icon-button",
            label,
            rect.min.x.to_bits(),
            rect.min.y.to_bits(),
        )),
        Sense::click(),
    );
    paint_button(ui, rect, &response, false);
    paint_icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(t.spacing.icon_size)),
        glyph,
        if response.hovered() { t.bright } else { t.text },
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    response.on_hover_text(label)
}
fn paint_button(ui: &Ui, rect: Rect, response: &Response, selected: bool) {
    let t = tokens(ui.ctx());
    let fill = if selected || response.is_pointer_button_down_on() {
        t.selection
    } else if response.hovered() {
        t.control_hover
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, t.corner_radius, fill);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            t.corner_radius,
            Stroke::new(1.0, t.focus),
            StrokeKind::Inside,
        );
    }
}
