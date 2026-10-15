use crate::{
    icons::{Glyph, paint_icon},
    theme::{FontRole, tokens},
};
use egui::{Align2, InnerResponse, Rect, Response, Sense, Ui, Vec2, vec2};

pub fn section_header(ui: &mut Ui, title: &str, expanded: Option<&mut bool>) -> Response {
    let t = tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.spacing.row_height),
        if expanded.is_some() {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let mut left = rect.left();
    if let Some(open) = expanded {
        if response.clicked() {
            *open = !*open;
        }
        let r = Rect::from_center_size(egui::pos2(left + 7.0, rect.center().y), Vec2::splat(13.0));
        paint_icon(
            ui.painter(),
            r,
            if *open {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            },
            t.text,
        );
        left += 23.0;
    }
    ui.painter().text(
        egui::pos2(left, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        t.font(FontRole::Body),
        t.text,
    );
    response
}
pub fn property_section<R>(
    ui: &mut Ui,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let t = tokens(ui.ctx());
    egui::Frame::new()
        .fill(t.section)
        .inner_margin(t.spacing.panel_padding.round() as i8)
        .corner_radius(t.corner_radius)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if !title.is_empty() {
                section_header(ui, title, None);
                ui.add_space(4.0);
            }
            add_contents(ui)
        })
}
