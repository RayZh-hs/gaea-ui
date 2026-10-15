//! Serializable split/tab layouts, resizing, and drag-to-dock panel organization.
use egui::{Align2, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PaneId(pub String);
impl From<&str> for PaneId {
    fn from(value: &str) -> Self {
        Self(value.into())
    }
}
impl From<String> for PaneId {
    fn from(value: String) -> Self {
        Self(value)
    }
}
impl std::fmt::Display for PaneId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockSide {
    Left,
    Right,
    Above,
    Below,
    Tab,
}
/// Tab strips can sit above content or below a Gaea-style data view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabPlacement {
    #[default]
    Top,
    Bottom,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DockNode {
    Empty,
    Pane(PaneId),
    Tabs {
        panes: Vec<PaneId>,
        active: usize,
        #[serde(default)]
        placement: TabPlacement,
    },
    Split {
        axis: SplitAxis,
        ratio: f32,
        first: Box<DockNode>,
        second: Box<DockNode>,
    },
}
impl DockNode {
    pub fn pane(id: impl Into<PaneId>) -> Self {
        Self::Pane(id.into())
    }
    pub fn tabs(ids: impl IntoIterator<Item = impl Into<PaneId>>) -> Self {
        Self::Tabs {
            panes: ids.into_iter().map(Into::into).collect(),
            active: 0,
            placement: TabPlacement::Top,
        }
    }
    pub fn tabs_bottom(ids: impl IntoIterator<Item = impl Into<PaneId>>) -> Self {
        Self::Tabs {
            panes: ids.into_iter().map(Into::into).collect(),
            active: 0,
            placement: TabPlacement::Bottom,
        }
    }
    pub fn split(axis: SplitAxis, ratio: f32, first: Self, second: Self) -> Self {
        Self::Split {
            axis,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }
    pub fn horizontal(ratio: f32, left: Self, right: Self) -> Self {
        Self::split(SplitAxis::Horizontal, ratio, left, right)
    }
    pub fn vertical(ratio: f32, top: Self, bottom: Self) -> Self {
        Self::split(SplitAxis::Vertical, ratio, top, bottom)
    }
    fn contains(&self, pane: &PaneId) -> bool {
        match self {
            Self::Empty => false,
            Self::Pane(id) => id == pane,
            Self::Tabs { panes, .. } => panes.contains(pane),
            Self::Split { first, second, .. } => first.contains(pane) || second.contains(pane),
        }
    }
    fn ids(&self, output: &mut Vec<PaneId>) {
        match self {
            Self::Empty => {}
            Self::Pane(id) => output.push(id.clone()),
            Self::Tabs { panes, .. } => output.extend(panes.clone()),
            Self::Split { first, second, .. } => {
                first.ids(output);
                second.ids(output);
            }
        }
    }
    fn remove(self, pane: &PaneId) -> Self {
        match self {
            Self::Pane(id) if &id == pane => Self::Empty,
            Self::Tabs {
                mut panes,
                active,
                placement,
            } => {
                let selected = panes.get(active).cloned();
                panes.retain(|id| id != pane);
                if panes.is_empty() {
                    Self::Empty
                } else {
                    Self::Tabs {
                        active: selected
                            .and_then(|id| panes.iter().position(|p| p == &id))
                            .unwrap_or_else(|| active.min(panes.len() - 1)),
                        panes,
                        placement,
                    }
                }
            }
            Self::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let first = first.remove(pane);
                let second = second.remove(pane);
                match (first, second) {
                    (Self::Empty, right) => right,
                    (left, Self::Empty) => left,
                    (left, right) => Self::split(axis, ratio, left, right),
                }
            }
            node => node,
        }
    }
    fn insert(&mut self, pane: PaneId, target: &PaneId, side: DockSide) -> bool {
        if let Self::Split { first, second, .. } = self {
            return first.insert(pane.clone(), target, side) || second.insert(pane, target, side);
        }
        if !self.contains(target) {
            return false;
        }
        if side == DockSide::Tab {
            match self {
                Self::Pane(id) => {
                    *self = Self::Tabs {
                        panes: vec![id.clone(), pane],
                        active: 1,
                        placement: TabPlacement::Top,
                    };
                }
                Self::Tabs { panes, active, .. } => {
                    panes.push(pane);
                    *active = panes.len() - 1;
                }
                _ => {}
            }
        } else {
            let old = std::mem::replace(self, Self::Empty);
            let new = Self::tabs([pane]);
            *self = match side {
                DockSide::Left => Self::horizontal(0.5, new, old),
                DockSide::Right => Self::horizontal(0.5, old, new),
                DockSide::Above => Self::vertical(0.5, new, old),
                DockSide::Below => Self::vertical(0.5, old, new),
                DockSide::Tab => old,
            };
        }
        true
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloatingPane {
    pub pane: PaneId,
    pub position: Pos2,
    pub size: Vec2,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DockLayout {
    pub root: DockNode,
    #[serde(default)]
    pub floating: Vec<FloatingPane>,
    #[serde(default)]
    pub maximized: Option<PaneId>,
    #[serde(skip)]
    dragging: Option<PaneId>,
    #[serde(skip)]
    floating_seen: BTreeSet<PaneId>,
}
impl Default for DockLayout {
    fn default() -> Self {
        Self::new(DockNode::Empty)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum DockEvent {
    Activated(PaneId),
    Moved {
        pane: PaneId,
        target: PaneId,
        side: DockSide,
    },
    Resized,
    Closed(PaneId),
}
#[derive(Default)]
pub struct DockResponse {
    pub panes: BTreeMap<PaneId, Rect>,
    /// Visible tab headers, useful for automation and custom overlays.
    pub tabs: BTreeMap<PaneId, Rect>,
    pub events: Vec<DockEvent>,
    pub changed: bool,
    pub error: Option<String>,
}
impl DockLayout {
    pub fn new(root: DockNode) -> Self {
        Self {
            root,
            floating: vec![],
            maximized: None,
            dragging: None,
            floating_seen: BTreeSet::new(),
        }
    }
    pub fn pane_ids(&self) -> Vec<PaneId> {
        let mut output = vec![];
        self.root.ids(&mut output);
        output.extend(self.floating.iter().map(|p| p.pane.clone()));
        output
    }
    pub fn contains(&self, pane: &PaneId) -> bool {
        self.root.contains(pane) || self.floating.iter().any(|p| &p.pane == pane)
    }
    /// Add a host-provided panel without rebuilding the layout tree.
    pub fn add(
        &mut self,
        pane: impl Into<PaneId>,
        target: impl Into<PaneId>,
        side: DockSide,
    ) -> Result<(), String> {
        self.validate()?;
        let pane = pane.into();
        let target = target.into();
        if self.contains(&pane) {
            return Err("Pane already exists".into());
        }
        let mut candidate = self.clone();
        if matches!(candidate.root, DockNode::Empty) {
            candidate.root = DockNode::tabs([pane]);
        } else if !candidate.root.insert(pane, &target, side) {
            return Err("Dock target is missing".into());
        }
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }
    /// Reveal a tab by stable identifier. This does not alter panel ownership.
    pub fn activate(&mut self, pane: impl Into<PaneId>) -> bool {
        fn activate(node: &mut DockNode, pane: &PaneId) -> bool {
            match node {
                DockNode::Tabs { panes, active, .. } => {
                    if let Some(index) = panes.iter().position(|p| p == pane) {
                        *active = index;
                        true
                    } else {
                        false
                    }
                }
                DockNode::Pane(id) => id == pane,
                DockNode::Split { first, second, .. } => {
                    activate(first, pane) || activate(second, pane)
                }
                DockNode::Empty => false,
            }
        }
        activate(&mut self.root, &pane.into())
    }
    pub fn validate(&self) -> Result<(), String> {
        fn node(n: &DockNode, depth: usize, seen: &mut BTreeSet<PaneId>) -> Result<(), String> {
            if depth > 32 {
                return Err("Dock layout is too deeply nested".into());
            }
            match n {
                DockNode::Empty => {}
                DockNode::Pane(id) => {
                    if id.0.is_empty() || !seen.insert(id.clone()) {
                        return Err("Duplicate or empty pane identifier".into());
                    }
                }
                DockNode::Tabs { panes, active, .. } => {
                    if panes.is_empty() || *active >= panes.len() {
                        return Err("Invalid tab selection".into());
                    }
                    for p in panes {
                        node(&DockNode::Pane(p.clone()), depth + 1, seen)?;
                    }
                }
                DockNode::Split {
                    ratio,
                    first,
                    second,
                    ..
                } => {
                    if !ratio.is_finite() || *ratio <= 0.0 || *ratio >= 1.0 {
                        return Err("Invalid split ratio".into());
                    }
                    node(first, depth + 1, seen)?;
                    node(second, depth + 1, seen)?;
                }
            }
            Ok(())
        }
        let mut seen = BTreeSet::new();
        node(&self.root, 0, &mut seen)?;
        for pane in &self.floating {
            if !pane.position.is_finite() || !pane.size.is_finite() || pane.size.min_elem() < 50.0 {
                return Err("Invalid floating pane bounds".into());
            }
            node(&DockNode::Pane(pane.pane.clone()), 0, &mut seen)?;
        }
        if seen.len() > 128 {
            return Err("Too many dock panes".into());
        }
        if self.maximized.as_ref().is_some_and(|p| !seen.contains(p)) {
            return Err("The maximized pane is missing".into());
        }
        Ok(())
    }
    /// Move an existing pane, preserving every other pane and its active tab.
    pub fn dock(
        &mut self,
        pane: impl Into<PaneId>,
        target: impl Into<PaneId>,
        side: DockSide,
    ) -> Result<(), String> {
        self.validate()?;
        let pane = pane.into();
        let target = target.into();
        if !self.contains(&pane) {
            return Err("Dock source pane is missing".into());
        }
        if pane == target {
            return Ok(());
        }
        if !self.contains(&pane) || !self.root.contains(&target) {
            return Err("Dock target or source pane is missing".into());
        }
        let mut candidate = self.clone();
        candidate.root = std::mem::replace(&mut candidate.root, DockNode::Empty).remove(&pane);
        candidate.floating.retain(|p| p.pane != pane);
        if !candidate.root.insert(pane, &target, side) {
            return Err("Dock target is missing".into());
        }
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }
    pub fn close(&mut self, pane: impl Into<PaneId>) {
        let pane = pane.into();
        self.floating_seen.remove(&pane);
        self.root = std::mem::replace(&mut self.root, DockNode::Empty).remove(&pane);
        self.floating.retain(|p| p.pane != pane);
        if self.maximized.as_ref() == Some(&pane) {
            self.maximized = None;
        }
    }
    pub fn float(
        &mut self,
        pane: impl Into<PaneId>,
        position: Pos2,
        size: Vec2,
    ) -> Result<(), String> {
        let pane = pane.into();
        if !self.contains(&pane) || !position.is_finite() || !size.is_finite() {
            return Err("Invalid floating pane request".into());
        }
        self.close(pane.clone());
        self.floating.push(FloatingPane {
            pane,
            position,
            size: size.max(vec2(100.0, 80.0)),
        });
        Ok(())
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        mut content: impl FnMut(&PaneId, &mut Ui),
    ) -> DockResponse {
        let mut output = DockResponse::default();
        if !rect.is_finite() || rect.width() < 4.0 || rect.height() < 4.0 {
            output.error =
                Some("Dock rectangle must be finite and at least 4 points across".into());
            return output;
        }
        if let Err(error) = self.validate() {
            output.error = Some(error);
            return output;
        }
        if let Some(pane) = &self.maximized {
            output.panes.insert(pane.clone(), rect);
            pane_content(ui, rect, pane, |ui| content(pane, ui));
            return output;
        }
        let mut gesture = DockGesture {
            dragging: self.dragging.take(),
            pending: None,
        };
        show_node(
            &mut self.root,
            ui,
            rect,
            ui.id().with("dock"),
            &mut gesture,
            &mut output,
            &mut content,
        );
        self.dragging = gesture.dragging;
        let ctx = ui.ctx().clone();
        let mut closed = vec![];
        for pane in &mut self.floating {
            let mut open = true;
            let id = pane.pane.clone();
            let first_frame = self.floating_seen.insert(id.clone());
            let mut window = egui::Window::new(&id.0)
                .id(ui.id().with(("floating", &id)))
                .drag_area(egui::WindowDrag::Anywhere)
                .current_pos(pane.position)
                .default_size(pane.size)
                .open(&mut open);
            // A restored layout owns initial bounds even if egui remembers an
            // older instance of this window in the same application session.
            if first_frame {
                window = window.fixed_size(pane.size);
            }
            if let Some(response) = window.show(&ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                output.panes.insert(id.clone(), rect);
                content(&id, ui);
                // A pane fills its window even when its content is a short label.
                ui.expand_to_include_rect(rect);
            }) {
                pane.position = response.response.rect.min;
                pane.size = response.response.rect.size();
            }
            if !open {
                closed.push(id);
            }
        }
        for id in closed {
            self.close(id.clone());
            output.events.push(DockEvent::Closed(id));
            output.changed = true;
        }
        if ui.input(|i| i.pointer.any_released())
            && let (Some(pane), Some((target, side))) = (self.dragging.take(), gesture.pending)
            && pane != target
        {
            match self.dock(pane.clone(), target.clone(), side) {
                Ok(()) => {
                    output.events.push(DockEvent::Moved { pane, target, side });
                    output.changed = true;
                }
                Err(error) => output.error = Some(error),
            }
        }
        output
    }
}

struct DockGesture {
    dragging: Option<PaneId>,
    pending: Option<(PaneId, DockSide)>,
}

fn pane_content(ui: &mut Ui, rect: Rect, id: &PaneId, content: impl FnOnce(&mut Ui)) {
    let t = crate::theme::tokens(ui.ctx());
    ui.painter().rect_filled(rect, 3, t.panel);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .id_salt(("dock-pane", id))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect);
    content(&mut child);
}
fn show_node(
    node: &mut DockNode,
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    gesture: &mut DockGesture,
    output: &mut DockResponse,
    content: &mut impl FnMut(&PaneId, &mut Ui),
) {
    if rect.width() < 4.0 || rect.height() < 4.0 {
        return;
    }
    let t = crate::theme::tokens(ui.ctx());
    match node {
        DockNode::Empty => {
            ui.painter().rect_filled(rect, 0, t.window);
        }
        DockNode::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let horizontal = *axis == SplitAxis::Horizontal;
            let available = if horizontal {
                rect.width()
            } else {
                rect.height()
            };
            let min = 0.1;
            *ratio = ratio.clamp(min, 1.0 - min);
            let offset = (available - 4.0) * *ratio;
            let (first_rect, splitter, second_rect) = if horizontal {
                (
                    Rect::from_min_max(rect.min, pos2(rect.left() + offset, rect.bottom())),
                    Rect::from_min_size(
                        pos2(rect.left() + offset, rect.top()),
                        vec2(4.0, rect.height()),
                    ),
                    Rect::from_min_max(pos2(rect.left() + offset + 4.0, rect.top()), rect.max),
                )
            } else {
                (
                    Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + offset)),
                    Rect::from_min_size(
                        pos2(rect.left(), rect.top() + offset),
                        vec2(rect.width(), 4.0),
                    ),
                    Rect::from_min_max(pos2(rect.left(), rect.top() + offset + 4.0), rect.max),
                )
            };
            let response = ui
                .interact(splitter, id.with("split"), Sense::drag())
                .on_hover_cursor(if horizontal {
                    egui::CursorIcon::ResizeHorizontal
                } else {
                    egui::CursorIcon::ResizeVertical
                });
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let next = if horizontal {
                    (pointer.x - rect.left()) / available.max(1.0)
                } else {
                    (pointer.y - rect.top()) / available.max(1.0)
                };
                *ratio = next.clamp(min, 1.0 - min);
                output.changed = true;
                output.events.push(DockEvent::Resized);
            }
            ui.painter().rect_filled(
                splitter,
                0,
                if response.hovered() {
                    t.border
                } else {
                    t.window
                },
            );
            show_node(first, ui, first_rect, id.with(0), gesture, output, content);
            show_node(
                second,
                ui,
                second_rect,
                id.with(1),
                gesture,
                output,
                content,
            );
        }
        DockNode::Pane(pane) => {
            output.panes.insert(pane.clone(), rect);
            pane_content(ui, rect, pane, |ui| content(pane, ui));
            dock_target(ui, rect, pane, &gesture.dragging, &mut gesture.pending);
        }
        DockNode::Tabs {
            panes,
            active,
            placement,
        } => {
            let height = 26.0;
            let bottom = *placement == TabPlacement::Bottom;
            let strip = Rect::from_min_size(
                if bottom {
                    pos2(rect.left(), rect.bottom() - height)
                } else {
                    rect.min
                },
                vec2(rect.width(), height),
            );
            ui.painter().rect_filled(strip, 0, t.window);
            let mut x = rect.left();
            for (index, pane) in panes.iter().enumerate() {
                let width = (pane.0.chars().count() as f32 * 6.5 + 28.0).clamp(70.0, 180.0);
                let tab = Rect::from_min_size(
                    pos2(x, strip.top()),
                    vec2(width.min((rect.right() - x).max(0.0)), height),
                );
                if tab.width() <= 0.0 {
                    break;
                }
                output.tabs.insert(pane.clone(), tab);
                let response = ui.interact(tab, id.with(("tab", pane)), Sense::click_and_drag());
                if index == *active {
                    ui.painter().rect_filled(tab, 3, t.panel);
                    ui.painter().line_segment(
                        if bottom {
                            [tab.left_top(), tab.right_top()]
                        } else {
                            [tab.left_bottom(), tab.right_bottom()]
                        },
                        (1.5, t.accent),
                    );
                } else if response.hovered() {
                    ui.painter().rect_filled(tab, 2, t.control);
                }
                ui.painter().text(
                    tab.center(),
                    Align2::CENTER_CENTER,
                    &pane.0,
                    t.typography.font(crate::theme::FontRole::Label),
                    if index == *active { t.bright } else { t.muted },
                );
                if response.clicked() {
                    *active = index;
                    output.events.push(DockEvent::Activated(pane.clone()));
                    output.changed = true;
                }
                if response.double_clicked() {
                    output.events.push(DockEvent::Activated(pane.clone()));
                }
                if response.drag_started() {
                    gesture.dragging = Some(pane.clone());
                }
                x += width;
            }
            if let Some(pane) = panes.get(*active) {
                let body = if bottom {
                    Rect::from_min_max(rect.min, strip.right_top())
                } else {
                    Rect::from_min_max(strip.left_bottom(), rect.max)
                };
                output.panes.insert(pane.clone(), body);
                pane_content(ui, body, pane, |ui| content(pane, ui));
                dock_target(ui, body, pane, &gesture.dragging, &mut gesture.pending);
            }
        }
    }
}
fn dock_target(
    ui: &mut Ui,
    rect: Rect,
    target: &PaneId,
    dragging: &Option<PaneId>,
    pending: &mut Option<(PaneId, DockSide)>,
) {
    let Some(source) = dragging else {
        return;
    };
    if source == target {
        return;
    }
    let Some(pointer) = ui
        .input(|i| i.pointer.hover_pos())
        .filter(|p| rect.contains(*p))
    else {
        return;
    };
    let t = crate::theme::tokens(ui.ctx());
    let x = (pointer.x - rect.left()) / rect.width().max(1.0);
    let y = (pointer.y - rect.top()) / rect.height().max(1.0);
    let side = if x < 0.22 {
        DockSide::Left
    } else if x > 0.78 {
        DockSide::Right
    } else if y < 0.22 {
        DockSide::Above
    } else if y > 0.78 {
        DockSide::Below
    } else {
        DockSide::Tab
    };
    let highlight = match side {
        DockSide::Left => Rect::from_min_max(rect.min, pos2(rect.center().x, rect.bottom())),
        DockSide::Right => Rect::from_min_max(pos2(rect.center().x, rect.top()), rect.max),
        DockSide::Above => Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y)),
        DockSide::Below => Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.max),
        DockSide::Tab => rect,
    };
    ui.painter()
        .rect_filled(highlight, 2, t.focus.gamma_multiply(0.15));
    ui.painter()
        .rect_stroke(highlight, 2, Stroke::new(1.0, t.focus), StrokeKind::Inside);
    *pending = Some((target.clone(), side));
}
