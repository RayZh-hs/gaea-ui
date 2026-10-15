use crate::{
    icons::{Glyph, paint_icon},
    theme::{FontRole, tokens},
};
use egui::{
    Align2, Color32, Id, Rect, Response, Sense, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

/// The application's tree model stays outside the widget. `expanded: None` means a leaf.
#[derive(Clone, Debug)]
pub struct TreeRowOptions<'a> {
    pub id: Id,
    pub label: &'a str,
    pub depth: usize,
    pub selected: bool,
    pub expanded: Option<bool>,
    pub icon: Option<Glyph>,
    pub color: Option<Color32>,
    pub detail: Option<&'a str>,
}
impl<'a> TreeRowOptions<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, label: &'a str) -> Self {
        Self {
            id: Id::new(id),
            label,
            depth: 0,
            selected: false,
            expanded: None,
            icon: None,
            color: None,
            detail: None,
        }
    }
}
pub struct TreeResponse {
    pub response: Response,
    pub toggle_requested: bool,
    pub selection_requested: bool,
}
impl TreeResponse {
    pub fn double_clicked(&self) -> bool {
        self.response.double_clicked()
    }
}
pub fn tree_row(ui: &mut Ui, options: TreeRowOptions<'_>) -> TreeResponse {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.spacing.row_height),
        Sense::hover(),
    );
    let response = ui.interact(rect, options.id, Sense::click_and_drag());
    if options.selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            2,
            if options.selected {
                t.selection
            } else {
                t.control_hover
            },
        );
    }
    let mut left = rect.left() + 6.0 + options.depth as f32 * t.spacing.indent;
    let arrow_rect = Rect::from_center_size(pos2(left + 6.0, rect.center().y), Vec2::splat(15.0));
    let mut arrow_clicked = false;
    if let Some(expanded) = options.expanded {
        paint_icon(
            ui.painter(),
            arrow_rect,
            if expanded {
                Glyph::ChevronDown
            } else {
                Glyph::ChevronRight
            },
            t.muted,
        );
        arrow_clicked = ui
            .interact(arrow_rect, options.id.with("expander"), Sense::click())
            .clicked();
    }
    left += 19.0;
    if let Some(icon) = options.icon {
        let icon_rect = Rect::from_center_size(
            pos2(left + t.spacing.icon_size * 0.5, rect.center().y),
            Vec2::splat(t.spacing.icon_size),
        );
        paint_icon(
            ui.painter(),
            icon_rect,
            icon,
            options.color.unwrap_or(t.text),
        );
        left += t.spacing.icon_size + 6.0;
    }
    let right = if let Some(detail) = options.detail {
        let galley = ui
            .painter()
            .layout_no_wrap(detail.into(), t.font(FontRole::Caption), t.muted);
        let right = rect.right() - 8.0;
        ui.painter().galley(
            pos2(
                right - galley.size().x,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley.clone(),
            t.muted,
        );
        right - galley.size().x - 10.0
    } else {
        rect.right() - 6.0
    };
    ui.painter()
        .with_clip_rect(Rect::from_min_max(
            pos2(left, rect.top()),
            pos2(right.max(left), rect.bottom()),
        ))
        .text(
            pos2(left, rect.center().y),
            Align2::LEFT_CENTER,
            options.label,
            t.font(FontRole::Label),
            if options.selected { t.bright } else { t.text },
        );
    let selection_requested = response.clicked() && !arrow_clicked;
    let toggle_requested =
        options.expanded.is_some() && (arrow_clicked || response.double_clicked());
    response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::SelectableLabel,
            ui.is_enabled(),
            options.selected,
            options.label,
        )
    });
    TreeResponse {
        response,
        toggle_requested,
        selection_requested,
    }
}
