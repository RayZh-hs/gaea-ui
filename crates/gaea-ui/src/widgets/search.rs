use crate::{
    icons::{Glyph, paint_icon},
    theme::{FontRole, tokens},
};
use egui::{Align2, Color32, Context, Id, Order, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};

#[derive(Clone, Debug, PartialEq)]
pub struct SearchItem {
    pub id: String,
    pub label: String,
    pub detail: String,
    pub shortcut: String,
    pub icon: Option<Glyph>,
    pub color: Option<Color32>,
}
impl SearchItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: String::new(),
            shortcut: String::new(),
            icon: None,
            color: None,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SearchAction {
    #[default]
    None,
    Selected(String),
    Closed,
}

/// A model-free searchable popup. It filters all query words, ranks prefix matches,
/// supports arrows/Enter/Escape and clamps its placement to the visible viewport.
pub struct SearchPopup {
    pub id: Id,
    pub query: String,
    pub selected: usize,
    pub width: f32,
    pub max_height: f32,
    pub placeholder: String,
    pub position: Pos2,
    open: bool,
    focus: bool,
    just_opened: bool,
    last_rect: Option<Rect>,
}
impl SearchPopup {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::new(id),
            query: String::new(),
            selected: 0,
            width: 350.0,
            max_height: 330.0,
            placeholder: "Search…".into(),
            position: Pos2::ZERO,
            open: false,
            focus: false,
            just_opened: false,
            last_rect: None,
        }
    }
    pub fn open(&mut self, position: Pos2) {
        self.position = position;
        self.open = true;
        self.focus = true;
        self.just_opened = true;
        self.query.clear();
        self.selected = 0;
    }
    pub fn close(&mut self) {
        self.open = false;
        self.last_rect = None;
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn rect(&self) -> Option<Rect> {
        self.last_rect
    }
    pub fn show(&mut self, ctx: &Context, items: &[SearchItem]) -> SearchAction {
        if !self.open {
            return SearchAction::None;
        }
        let t = tokens(ctx);
        let key = ctx.input(|input| {
            (
                input.key_pressed(egui::Key::Escape),
                input.key_pressed(egui::Key::Enter),
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::ArrowUp),
            )
        });
        if key.0 {
            self.close();
            return SearchAction::Closed;
        }
        let screen = ctx.content_rect().shrink(6.0);
        let width = self.width.min(screen.width()).max(80.0);
        let matches = filter_items(items, &self.query);
        let wanted_height =
            (matches.len() as f32 * t.spacing.row_height + t.spacing.input_height + 27.0)
                .min(self.max_height + t.spacing.input_height + 27.0)
                .min(screen.height());
        let position = pos2(
            self.position
                .x
                .clamp(screen.left(), (screen.right() - width).max(screen.left())),
            self.position.y.clamp(
                screen.top(),
                (screen.bottom() - wanted_height).max(screen.top()),
            ),
        );
        let mut chosen = None;
        let area = egui::Area::new(self.id)
            .order(Order::Foreground)
            .fixed_pos(position)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(t.control)
                    .stroke(Stroke::new(1.0, t.border))
                    .corner_radius(5)
                    .inner_margin(7)
                    .show(ui, |ui| {
                        ui.set_width(width - 14.0);
                        let field = ui.add_sized(
                            vec2(width - 14.0, t.spacing.input_height),
                            egui::TextEdit::singleline(&mut self.query)
                                .id(self.id.with("query"))
                                .hint_text(&self.placeholder)
                                .font(t.font(FontRole::Body))
                                .text_color(t.bright)
                                .background_color(t.input)
                                .margin(vec2(8.0, 5.0)),
                        );
                        if self.focus {
                            field.request_focus();
                            self.focus = false;
                        }
                        if field.changed() {
                            self.selected = 0;
                        }
                        let matches = filter_items(items, &self.query);
                        self.selected = self.selected.min(matches.len().saturating_sub(1));
                        if key.2 {
                            self.selected =
                                (self.selected + 1).min(matches.len().saturating_sub(1));
                        }
                        if key.3 {
                            self.selected = self.selected.saturating_sub(1);
                        }
                        ui.add_space(5.0);
                        let available_height =
                            (screen.bottom() - position.y - t.spacing.input_height - 25.0)
                                .max(t.spacing.row_height);
                        egui::ScrollArea::vertical()
                            .id_salt(self.id.with("results"))
                            .max_height(self.max_height.min(available_height))
                            .show(ui, |ui| {
                                for (index, &item_index) in matches.iter().enumerate() {
                                    let item = &items[item_index];
                                    let (rect, response) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), t.spacing.row_height),
                                        Sense::click(),
                                    );
                                    response.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::WidgetType::SelectableLabel,
                                            ui.is_enabled(),
                                            index == self.selected,
                                            &item.label,
                                        )
                                    });
                                    if response.hovered() || index == self.selected {
                                        ui.painter().rect_filled(
                                            rect,
                                            2,
                                            if response.hovered() {
                                                t.control_hover
                                            } else {
                                                t.selection
                                            },
                                        );
                                    }
                                    let mut left = rect.left() + 8.0;
                                    if let Some(icon) = item.icon {
                                        paint_icon(
                                            ui.painter(),
                                            Rect::from_center_size(
                                                pos2(left + 8.0, rect.center().y),
                                                Vec2::splat(t.spacing.icon_size),
                                            ),
                                            icon,
                                            item.color.unwrap_or(t.text),
                                        );
                                        left += t.spacing.icon_size + 8.0;
                                    }
                                    let shortcut = ui.painter().layout_no_wrap(
                                        item.shortcut.clone(),
                                        t.font(FontRole::Caption),
                                        t.muted,
                                    );
                                    let shortcut_right = rect.right() - 7.0;
                                    ui.painter().galley(
                                        pos2(
                                            shortcut_right - shortcut.size().x,
                                            rect.center().y - shortcut.size().y * 0.5,
                                        ),
                                        shortcut.clone(),
                                        t.muted,
                                    );
                                    let detail = ui.painter().layout_no_wrap(
                                        item.detail.clone(),
                                        t.font(FontRole::Caption),
                                        t.text,
                                    );
                                    let detail_right = shortcut_right
                                        - shortcut.size().x
                                        - if item.shortcut.is_empty() { 0.0 } else { 12.0 };
                                    ui.painter().galley(
                                        pos2(
                                            detail_right - detail.size().x,
                                            rect.center().y - detail.size().y * 0.5,
                                        ),
                                        detail.clone(),
                                        t.text,
                                    );
                                    let label_right =
                                        (detail_right - detail.size().x - 12.0).max(left);
                                    ui.painter()
                                        .with_clip_rect(Rect::from_min_max(
                                            pos2(left, rect.top()),
                                            pos2(label_right, rect.bottom()),
                                        ))
                                        .text(
                                            pos2(left, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            &item.label,
                                            t.font(FontRole::Body),
                                            t.bright,
                                        );
                                    if index == self.selected && (key.2 || key.3) {
                                        response.scroll_to_me(Some(egui::Align::Center));
                                    }
                                    if response.clicked() {
                                        chosen = Some(item.id.clone());
                                    }
                                }
                                if matches.is_empty() {
                                    ui.add_sized(
                                        vec2(width - 14.0, t.spacing.row_height),
                                        egui::Label::new(
                                            egui::RichText::new("No matches")
                                                .font(t.font(FontRole::Label))
                                                .color(t.muted),
                                        ),
                                    );
                                }
                            });
                        if key.1
                            && let Some(&index) = matches.get(self.selected)
                        {
                            chosen = Some(items[index].id.clone());
                        }
                    });
            });
        self.last_rect = Some(area.response.rect);
        let outside = !self.just_opened && area.response.clicked_elsewhere();
        self.just_opened = false;
        if let Some(id) = chosen {
            self.close();
            SearchAction::Selected(id)
        } else if outside {
            self.close();
            SearchAction::Closed
        } else {
            SearchAction::None
        }
    }
}
fn filter_items(items: &[SearchItem], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    let mut found: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let haystack =
                format!("{} {} {}", item.label, item.detail, item.shortcut).to_lowercase();
            words
                .iter()
                .all(|word| haystack.contains(word))
                .then_some(index)
        })
        .collect();
    if !query.is_empty() {
        found.sort_by_key(|&index| {
            (
                !items[index].label.to_lowercase().starts_with(&query),
                index,
            )
        });
    }
    found
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtering_is_case_insensitive_and_prefix_ranked() {
        let items = vec![
            SearchItem::new("a", "Blend Erosion"),
            SearchItem::new("b", "Erosion"),
            SearchItem::new("c", "Noise"),
        ];
        assert_eq!(filter_items(&items, "EROSION"), vec![1, 0]);
        assert_eq!(filter_items(&items, "blend erosion"), vec![0]);
        assert!(filter_items(&items, "missing").is_empty());
    }
    fn frame(
        ctx: &Context,
        popup: &mut SearchPopup,
        items: &[SearchItem],
        events: Vec<egui::Event>,
    ) -> SearchAction {
        let mut action = SearchAction::None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))),
                events,
                ..Default::default()
            },
            |_| {
                let result = popup.show(ctx, items);
                if result != SearchAction::None {
                    action = result;
                }
            },
        );
        output.textures_delta.clear();
        action
    }
    #[test]
    fn popup_keyboard_selection_returns_an_application_id_and_stays_in_bounds() {
        let ctx = Context::default();
        crate::theme::Theme::default().apply(&ctx);
        let mut popup = SearchPopup::new("keyboard-search");
        let items = vec![
            SearchItem::new("one", "First"),
            SearchItem::new("two", "Second"),
        ];
        popup.open(pos2(790.0, 590.0));
        for _ in 0..3 {
            frame(&ctx, &mut popup, &items, vec![]);
        }
        let rect = popup.rect().expect("open popup rectangle");
        assert!(
            rect.left() >= 0.0
                && rect.top() >= 0.0
                && rect.right() <= 800.0
                && rect.bottom() <= 600.0,
            "{rect:?}"
        );
        let event = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&ctx, &mut popup, &items, vec![event(egui::Key::ArrowDown)]);
        let action = frame(&ctx, &mut popup, &items, vec![event(egui::Key::Enter)]);
        assert_eq!(action, SearchAction::Selected("two".into()));
        assert!(!popup.is_open());
    }
    #[test]
    fn opening_resets_previous_selection() {
        let mut popup = SearchPopup::new("test");
        popup.query = "old".into();
        popup.selected = 7;
        popup.open(pos2(10.0, 20.0));
        assert!(popup.is_open());
        assert!(popup.query.is_empty());
        assert_eq!(popup.selected, 0);
        popup.close();
        assert!(!popup.is_open());
    }
}
