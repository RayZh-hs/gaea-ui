use crate::{
    icons::Glyph,
    theme::{FontRole, tokens},
    widgets::icon_button_at,
};
use egui::{Context, Id, ModalResponse, Rect, Stroke, Ui, vec2};

/// A centered modal frame; its content and all application actions belong to the caller.
/// Escape/backdrop/close-button update `open`, and `ui.close()` can close from content.
pub struct ModalDialog<'a> {
    pub id: Id,
    pub title: &'a str,
    pub width: f32,
    pub dismiss_on_backdrop: bool,
}
impl<'a> ModalDialog<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, title: &'a str) -> Self {
        Self {
            id: Id::new(id),
            title,
            width: 380.0,
            dismiss_on_backdrop: true,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    pub fn show<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<ModalResponse<R>> {
        if !*open {
            return None;
        }
        let t = tokens(ctx);
        let mut close = false;
        let response = egui::Modal::new(self.id)
            .backdrop_color(egui::Color32::from_black_alpha(120))
            .frame(
                egui::Frame::new()
                    .fill(t.panel)
                    .stroke(Stroke::new(1.0, t.border))
                    .corner_radius(5)
                    .inner_margin(t.spacing.panel_padding.round() as i8),
            )
            .show(ctx, |ui| {
                ui.set_width(
                    self.width
                        .min((ctx.content_rect().width() - 40.0).max(80.0)),
                );
                let (rect, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), t.spacing.row_height + 4.0),
                    egui::Sense::hover(),
                );
                ui.painter().text(
                    rect.left_center() + vec2(2.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    self.title,
                    t.font(FontRole::Title),
                    t.bright,
                );
                let button =
                    Rect::from_center_size(rect.right_center() - vec2(10.0, 0.0), vec2(22.0, 22.0));
                close = icon_button_at(ui, button, Glyph::Close, "Close dialog").clicked();
                ui.add_space(8.0);
                contents(ui)
            });
        if close
            || response.response.should_close()
            || (self.dismiss_on_backdrop && response.backdrop_response.clicked())
            || (response.is_top_modal
                && !response.any_popup_open
                && ctx
                    .input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)))
        {
            *open = false;
        }
        Some(response)
    }
}
