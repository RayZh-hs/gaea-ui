//! A graph canvas that draws application-owned data and emits semantic UI events.
//! It never evaluates nodes or assumes a terrain, shader, or workflow backend.
use egui::{
    Align2, Color32, FontId, Id, PointerButton, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub type NodeId = u64;
pub type EdgeId = u64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeSize {
    #[default]
    Standard,
    Compact,
    Small,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Port {
    pub id: String,
    pub label: String,
    /// An application-defined compatibility tag. Empty tags accept any type.
    pub kind: String,
    pub optional: bool,
}
impl Port {
    pub fn new(id: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            label: id.clone(),
            id,
            kind: String::new(),
            optional: false,
        }
    }
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    pub fn optional(mut self, value: bool) -> Self {
        self.optional = value;
        self
    }
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub label: String,
    pub position: Pos2,
    /// A semantic icon name; applications may draw a custom icon with `node_header`.
    pub icon: String,
    pub color: Color32,
    pub inputs: Vec<Port>,
    pub outputs: Vec<Port>,
    pub bypassed: bool,
    pub badge: Option<String>,
    pub footer: Option<String>,
    pub size: Option<NodeSize>,
}
impl Node {
    pub fn new(id: NodeId, label: impl Into<String>, position: Pos2) -> Self {
        Self {
            id,
            label: label.into(),
            position,
            icon: "Primitive".into(),
            color: Color32::from_rgb(148, 172, 92),
            inputs: vec![],
            outputs: vec![],
            bypassed: false,
            badge: None,
            footer: None,
            size: None,
        }
    }
    pub fn input(mut self, port: Port) -> Self {
        self.inputs.push(port);
        self
    }
    pub fn output(mut self, port: Port) -> Self {
        self.outputs.push(port);
        self
    }
    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PortRef {
    pub node: NodeId,
    pub port: String,
    pub output: bool,
}
impl PortRef {
    pub fn input(node: NodeId, port: impl Into<String>) -> Self {
        Self {
            node,
            port: port.into(),
            output: false,
        }
    }
    pub fn output(node: NodeId, port: impl Into<String>) -> Self {
        Self {
            node,
            port: port.into(),
            output: true,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edge {
    pub id: EdgeId,
    pub from: PortRef,
    pub to: PortRef,
    pub color: Option<Color32>,
    pub portal: bool,
}
impl Edge {
    pub fn new(id: EdgeId, from: PortRef, to: PortRef) -> Self {
        Self {
            id,
            from,
            to,
            color: None,
            portal: false,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: u64,
    pub title: String,
    pub members: Vec<NodeId>,
    pub color: Color32,
    pub collapsed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub position: Pos2,
    pub size: Vec2,
    pub color: Color32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GraphScene {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub groups: Vec<Group>,
    pub notes: Vec<Note>,
}
impl GraphScene {
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == id)
    }
    pub fn port(&self, reference: &PortRef) -> Option<&Port> {
        let node = self.node(reference.node)?;
        if reference.output {
            &node.outputs
        } else {
            &node.inputs
        }
        .iter()
        .find(|port| port.id == reference.port)
    }
    /// Optional editing helper. The view itself never mutates the application's scene.
    pub fn apply_positions(&mut self, positions: &[(NodeId, Pos2)]) {
        for (id, position) in positions {
            if let Some(node) = self.nodes.iter_mut().find(|node| node.id == *id) {
                node.position = *position;
            }
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.nodes.len() > 8192 || self.edges.len() > 32768 {
            return Err("Graph exceeds the UI scene limit".into());
        }
        let mut ids = BTreeSet::new();
        for node in &self.nodes {
            if !ids.insert(node.id) {
                return Err("Duplicate node identifier".into());
            }
            if !node.position.is_finite() || node.inputs.len() > 128 || node.outputs.len() > 128 {
                return Err("Invalid node coordinates or port count".into());
            }
            for ports in [&node.inputs, &node.outputs] {
                let mut ids = BTreeSet::new();
                for port in ports {
                    if !ids.insert(&port.id) {
                        return Err("Duplicate port identifier".into());
                    }
                }
            }
        }
        let mut edges = BTreeSet::new();
        for edge in &self.edges {
            if !edges.insert(edge.id)
                || !edge.from.output
                || edge.to.output
                || self.port(&edge.from).is_none()
                || self.port(&edge.to).is_none()
            {
                return Err("Connection refers to an invalid port or identifier".into());
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
struct MoveGesture {
    origin: Pos2,
    starts: Vec<(NodeId, Pos2)>,
    delta: Vec2,
}
#[derive(Clone, Debug)]
struct NoteGesture {
    id: u64,
    start: Pos2,
    origin: Pos2,
    delta: Vec2,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GraphState {
    pub zoom: f32,
    pub pan: Vec2,
    pub selected: BTreeSet<NodeId>,
    pub selected_edges: BTreeSet<EdgeId>,
    pub node_size: NodeSize,
    pub show_grid: bool,
    pub snap: Option<f32>,
    #[serde(skip)]
    frame_requested: bool,
    #[serde(skip)]
    moving: Option<MoveGesture>,
    #[serde(skip)]
    moving_note: Option<NoteGesture>,
    #[serde(skip)]
    wire: Option<PortRef>,
    #[serde(skip)]
    marquee: Option<Pos2>,
}
impl Default for GraphState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            selected: BTreeSet::new(),
            selected_edges: BTreeSet::new(),
            node_size: NodeSize::Standard,
            show_grid: false,
            snap: None,
            frame_requested: false,
            moving: None,
            moving_note: None,
            wire: None,
            marquee: None,
        }
    }
}
impl GraphState {
    pub fn frame_all(&mut self) {
        self.frame_requested = true;
    }
    pub fn cancel_gesture(&mut self) {
        self.moving = None;
        self.moving_note = None;
        self.wire = None;
        self.marquee = None;
    }
    pub fn canvas_position(&self, screen: Pos2, rect: Rect) -> Pos2 {
        ((screen - rect.min - self.pan) / self.zoom.max(0.05)).to_pos2()
    }
    pub fn screen_position(&self, canvas: Pos2, rect: Rect) -> Pos2 {
        rect.min + self.pan + canvas.to_vec2() * self.zoom
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GraphEvent {
    SelectionChanged(BTreeSet<NodeId>),
    NodesMoved(Vec<(NodeId, Pos2)>),
    ConnectionRequested {
        from: PortRef,
        to: PortRef,
    },
    ConnectionRejected {
        from: PortRef,
        to: PortRef,
        reason: String,
    },
    DisconnectRequested(EdgeId),
    PortalToggled(EdgeId),
    DeleteRequested {
        nodes: BTreeSet<NodeId>,
        edges: BTreeSet<EdgeId>,
    },
    DuplicateRequested(BTreeSet<NodeId>),
    SearchRequested {
        screen: Pos2,
        canvas: Pos2,
        origin: Option<PortRef>,
    },
    ContextRequested {
        screen: Pos2,
        node: Option<NodeId>,
        edge: Option<EdgeId>,
    },
    PreviewRequested(PortRef),
    GroupToggled(u64),
    NoteMoved {
        id: u64,
        position: Pos2,
    },
    NoteActivated(u64),
}
#[derive(Clone, Debug)]
pub struct PortGeometry {
    pub reference: PortRef,
    pub center: Pos2,
    pub hit_rect: Rect,
}
#[derive(Clone, Debug)]
pub struct NodeGeometry {
    pub id: NodeId,
    pub rect: Rect,
    pub ports: Vec<PortGeometry>,
}
pub struct GraphResponse {
    pub response: Response,
    pub events: Vec<GraphEvent>,
    pub nodes: Vec<NodeGeometry>,
    pub error: Option<String>,
}
impl GraphResponse {
    pub fn port(&self, reference: &PortRef) -> Option<&PortGeometry> {
        self.nodes
            .iter()
            .flat_map(|n| &n.ports)
            .find(|p| &p.reference == reference)
    }
}

type ConnectionValidator<'a> = dyn Fn(&PortRef, &PortRef) -> Result<(), String> + 'a;
type NodeHeader<'a> = dyn Fn(&egui::Painter, Rect, &Node, f32) + 'a;
/// Low-level canvas. Add a toolbox, tabs, or custom chrome with ordinary egui composition.
pub struct GraphCanvas<'a> {
    id: Id,
    scene: &'a GraphScene,
    state: &'a mut GraphState,
    validator: Option<&'a ConnectionValidator<'a>>,
    header: Option<&'a NodeHeader<'a>>,
    interactive: bool,
    keyboard: bool,
}
impl<'a> GraphCanvas<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        scene: &'a GraphScene,
        state: &'a mut GraphState,
    ) -> Self {
        Self {
            id: Id::new(id),
            scene,
            state,
            validator: None,
            header: None,
            interactive: true,
            keyboard: true,
        }
    }
    pub fn validate_connection(mut self, validator: &'a ConnectionValidator<'a>) -> Self {
        self.validator = Some(validator);
        self
    }
    pub fn node_header(mut self, header: &'a NodeHeader<'a>) -> Self {
        self.header = Some(header);
        self
    }
    pub fn interactive(mut self, value: bool) -> Self {
        self.interactive = value;
        self
    }
    /// Disable built-in shortcuts when the host routes global commands itself.
    pub fn keyboard_shortcuts(mut self, value: bool) -> Self {
        self.keyboard = value;
        self
    }
    pub fn show(self, ui: &mut Ui, rect: Rect) -> GraphResponse {
        let t = crate::theme::tokens(ui.ctx());
        let metrics = &t.node;
        let response = ui.interact(rect, self.id, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0, t.canvas);
        let mut output = GraphResponse {
            response,
            events: vec![],
            nodes: vec![],
            error: None,
        };
        if let Err(error) = self.scene.validate() {
            output.error = Some(error);
            return output;
        }
        self.state.zoom = if self.state.zoom.is_finite() {
            self.state.zoom.clamp(0.15, 3.0)
        } else {
            1.0
        };
        if !self.state.pan.is_finite() {
            self.state.pan = Vec2::ZERO;
        }
        let node_size = self.state.node_size;
        let size = |node: &Node| match node.size.unwrap_or(node_size) {
            NodeSize::Small => metrics.small_size,
            NodeSize::Compact => metrics.compact_size,
            NodeSize::Standard => vec2(
                metrics.width,
                metrics.min_height.max(
                    60.0 + node.inputs.len().max(node.outputs.len()) as f32 * metrics.port_pitch,
                ),
            ),
        };
        if self.state.frame_requested && !self.scene.nodes.is_empty() {
            self.state.frame_requested = false;
            let bounds = self.scene.nodes.iter().fold(Rect::NOTHING, |bounds, node| {
                bounds.union(Rect::from_min_size(node.position, size(node)))
            });
            let available = rect.size() - vec2(100.0, 90.0);
            self.state.zoom = (available.x / bounds.width().max(1.0))
                .min(available.y / bounds.height().max(1.0))
                .clamp(0.15, 1.0);
            self.state.pan = rect.center() - rect.min - bounds.center().to_vec2() * self.state.zoom;
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let modifiers = ui.input(|i| i.modifiers);
        if self.interactive && pointer.is_some_and(|p| rect.contains(p)) {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                let old = self.state.zoom;
                self.state.zoom = (old * (scroll * 0.0015).exp()).clamp(0.15, 3.0);
                if let Some(mouse) = pointer {
                    self.state.pan = mouse
                        - rect.min
                        - (mouse - rect.min - self.state.pan) * (self.state.zoom / old);
                }
            }
            if ui.input(|i| {
                i.pointer.button_down(PointerButton::Middle)
                    || (i.key_down(egui::Key::Space) && i.pointer.primary_down())
            }) {
                self.state.pan += ui.input(|i| i.pointer.delta());
            }
        }
        let zoom = self.state.zoom;
        if self.state.show_grid {
            for (step, color) in [
                (10.0, Color32::from_gray(51)),
                (100.0, Color32::from_gray(63)),
                (500.0, Color32::from_gray(68)),
            ] {
                let step = step * zoom;
                if step < 4.0 {
                    continue;
                }
                let start = rect.min
                    + vec2(
                        self.state.pan.x.rem_euclid(step),
                        self.state.pan.y.rem_euclid(step),
                    );
                for i in 0..((rect.width() / step) as usize + 1).min(4096) {
                    let x = start.x + i as f32 * step;
                    painter
                        .line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], (0.5, color));
                }
                for i in 0..((rect.height() / step) as usize + 1).min(4096) {
                    let y = start.y + i as f32 * step;
                    painter
                        .line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], (0.5, color));
                }
            }
        }
        let hidden: BTreeSet<NodeId> = self
            .scene
            .groups
            .iter()
            .filter(|g| g.collapsed)
            .flat_map(|g| g.members.iter().copied())
            .collect();
        for node in &self.scene.nodes {
            if hidden.contains(&node.id) {
                continue;
            }
            let mut position = node.position;
            if let Some(moving) = &self.state.moving
                && moving.starts.iter().any(|(id, _)| *id == node.id)
            {
                position += moving.delta / zoom;
            }
            let nr = Rect::from_min_size(
                self.state.screen_position(position, rect),
                size(node) * zoom,
            );
            let mut ports = vec![];
            for (output, items) in [(false, &node.inputs), (true, &node.outputs)] {
                for (index, port) in items.iter().enumerate() {
                    let small = node.size.unwrap_or(self.state.node_size) == NodeSize::Small;
                    let y = if small {
                        nr.center().y
                            + (index as f32 - (items.len().saturating_sub(1)) as f32 * 0.5)
                                * 12.0
                                * zoom
                    } else {
                        nr.top() + (metrics.port_start + index as f32 * metrics.port_pitch) * zoom
                    };
                    let center = pos2(
                        if output {
                            nr.right() - 10.0 * zoom
                        } else {
                            nr.left() + 10.0 * zoom
                        },
                        y,
                    );
                    ports.push(PortGeometry {
                        reference: PortRef {
                            node: node.id,
                            port: port.id.clone(),
                            output,
                        },
                        center,
                        hit_rect: Rect::from_center_size(center, vec2(22.0, 20.0) * zoom),
                    });
                }
            }
            output.nodes.push(NodeGeometry {
                id: node.id,
                rect: nr,
                ports,
            });
        }
        for group in &self.scene.groups {
            let bounds = self
                .scene
                .nodes
                .iter()
                .filter(|node| group.members.contains(&node.id))
                .fold(Rect::NOTHING, |r, node| {
                    r.union(Rect::from_min_size(
                        self.state.screen_position(node.position, rect),
                        size(node) * zoom,
                    ))
                });
            if !bounds.is_finite() {
                continue;
            }
            let mut bounds = bounds.expand2(vec2(18.0, 24.0) * zoom);
            bounds.min.y -= 16.0 * zoom;
            if group.collapsed {
                bounds.max = bounds.min + vec2(190.0, 34.0) * zoom;
            }
            painter.rect_filled(bounds, 4, group.color.gamma_multiply(0.09));
            painter.rect_stroke(
                bounds,
                4,
                Stroke::new(1.0, group.color.gamma_multiply(0.5)),
                StrokeKind::Inside,
            );
            let title = Rect::from_min_size(bounds.min, vec2(bounds.width(), 25.0 * zoom));
            painter.text(
                title.left_center() + vec2(10.0, 0.0),
                Align2::LEFT_CENTER,
                format!(
                    "{} {}",
                    if group.collapsed { "▸" } else { "▾" },
                    group.title
                ),
                FontId::proportional(11.0 * zoom),
                group.color,
            );
            if self.interactive
                && ui
                    .interact(title, self.id.with(("group", group.id)), Sense::click())
                    .double_clicked()
            {
                output.events.push(GraphEvent::GroupToggled(group.id));
            }
        }
        for note in &self.scene.notes {
            if !note.position.is_finite() || !note.size.is_finite() {
                continue;
            }
            let position = self
                .state
                .moving_note
                .as_ref()
                .filter(|g| g.id == note.id)
                .map(|g| g.start + g.delta / zoom)
                .unwrap_or(note.position);
            let nr = Rect::from_min_size(
                self.state.screen_position(position, rect),
                note.size.max(vec2(50.0, 30.0)).min(vec2(2000.0, 2000.0)) * zoom,
            );
            painter.rect_filled(nr, 3, note.color.gamma_multiply(0.12));
            painter.rect_stroke(
                nr,
                3,
                Stroke::new(1.0, note.color.gamma_multiply(0.6)),
                StrokeKind::Inside,
            );
            painter.text(
                nr.min + vec2(8.0, 7.0) * zoom,
                Align2::LEFT_TOP,
                shorten(&note.text, 500),
                FontId::proportional(12.0 * zoom),
                note.color,
            );
            if self.interactive {
                let n = ui.interact(nr, self.id.with(("note", note.id)), Sense::click_and_drag());
                if n.drag_started() {
                    self.state.moving_note = Some(NoteGesture {
                        id: note.id,
                        start: note.position,
                        origin: ui.input(|i| i.pointer.press_origin().unwrap_or(nr.center())),
                        delta: Vec2::ZERO,
                    });
                    self.state.marquee = None;
                }
                if n.double_clicked() {
                    output.events.push(GraphEvent::NoteActivated(note.id));
                }
            }
        }
        let mut hit_edge = None;
        for edge in &self.scene.edges {
            let Some(from) = output.port(&edge.from).map(|p| p.center) else {
                continue;
            };
            let Some(to) = output.port(&edge.to).map(|p| p.center) else {
                continue;
            };
            let color = edge
                .color
                .or_else(|| self.scene.node(edge.from.node).map(|n| n.color))
                .unwrap_or(t.accent);
            let points = connection_path(from, to, metrics.connection_lead * zoom);
            if edge.portal {
                for (p, out) in [(from, true), (to, false)] {
                    let r = Rect::from_center_size(
                        p + vec2(if out { 35.0 } else { -35.0 } * zoom, 0.0),
                        vec2(58.0, 18.0) * zoom,
                    );
                    painter.rect_filled(r, 9, color.gamma_multiply(0.45));
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        shorten(&edge.from.port, 12),
                        FontId::proportional(10.0 * zoom),
                        t.bright,
                    );
                }
            } else {
                painter.add(Shape::line(
                    points.clone(),
                    Stroke::new(
                        if self.state.selected_edges.contains(&edge.id) {
                            3.0
                        } else {
                            metrics.connection_width
                        } * zoom,
                        color,
                    ),
                ));
            }
            if self.interactive
                && pointer.is_some_and(|p| distance_to_path(p, &points) < 8.0 * zoom.max(0.5))
            {
                hit_edge = Some(edge.id);
            }
        }
        let mut started_wire = None;
        let mut target = None;
        let mut next_selection = self.state.selected.clone();
        for geometry in &output.nodes {
            let Some(node) = self.scene.node(geometry.id) else {
                continue;
            };
            let nr = geometry.rect;
            let selected = self.state.selected.contains(&node.id);
            let body = ui.interact(
                nr,
                self.id.with(("node", node.id)),
                if self.interactive {
                    Sense::click_and_drag()
                } else {
                    Sense::hover()
                },
            );
            if self.interactive && body.clicked() {
                if !modifiers.shift && !modifiers.command {
                    next_selection.clear();
                }
                if (modifiers.shift || modifiers.command) && next_selection.contains(&node.id) {
                    next_selection.remove(&node.id);
                } else {
                    next_selection.insert(node.id);
                }
            }
            if self.interactive && body.drag_started() {
                if !next_selection.contains(&node.id) {
                    next_selection = BTreeSet::from([node.id]);
                }
                self.state.moving = Some(MoveGesture {
                    origin: ui.input(|i| i.pointer.press_origin().unwrap_or(nr.center())),
                    starts: self
                        .scene
                        .nodes
                        .iter()
                        .filter(|n| next_selection.contains(&n.id))
                        .map(|n| (n.id, n.position))
                        .collect(),
                    delta: Vec2::ZERO,
                });
                self.state.marquee = None;
            }
            if self.interactive && body.secondary_clicked() {
                if !next_selection.contains(&node.id) {
                    next_selection = BTreeSet::from([node.id]);
                }
                if let Some(screen) = pointer {
                    output.events.push(GraphEvent::ContextRequested {
                        screen,
                        node: Some(node.id),
                        edge: None,
                    });
                }
            }
            painter.rect_filled(
                nr,
                metrics.corner_radius * zoom,
                if selected {
                    metrics.selected_fill
                } else {
                    metrics.fill
                },
            );
            painter.rect_stroke(
                nr,
                metrics.corner_radius * zoom,
                Stroke::new(
                    if selected { metrics.border_width } else { 1.0 } * zoom,
                    if selected {
                        node.color
                    } else {
                        metrics.neutral_border
                    },
                ),
                StrokeKind::Inside,
            );
            if node.bypassed {
                painter.line_segment(
                    [nr.min + vec2(3.0, 3.0), nr.max - vec2(3.0, 3.0)],
                    (1.0, t.muted),
                );
            }
            if let Some(header) = self.header {
                header(&painter, nr, node, zoom);
            } else {
                let small = node.size.unwrap_or(self.state.node_size) == NodeSize::Small;
                let icon = if small {
                    nr.center()
                } else {
                    nr.min + vec2(28.0, 24.0) * zoom
                };
                paint_node_icon(&painter, icon, 20.0 * zoom, &node.icon, node.color);
                if small {
                    painter.text(
                        nr.center_bottom() + vec2(0.0, 8.0 * zoom),
                        Align2::CENTER_TOP,
                        shorten(&node.label, 30),
                        FontId::proportional(10.0 * zoom),
                        node.color,
                    );
                } else {
                    painter.text(
                        nr.min + vec2(50.0, 22.0) * zoom,
                        Align2::LEFT_CENTER,
                        shorten(&node.label, 25),
                        {
                            let mut font = t.font(crate::theme::FontRole::NodeTitle);
                            font.size *= zoom;
                            font
                        },
                        node.color,
                    );
                }
            }
            if let Some(badge) = &node.badge {
                painter.text(
                    nr.right_top() + vec2(-7.0, 7.0) * zoom,
                    Align2::RIGHT_TOP,
                    shorten(badge, 6),
                    FontId::proportional(10.0 * zoom),
                    t.accent,
                );
            }
            if let Some(footer) = &node.footer {
                painter.text(
                    nr.right_bottom() + vec2(-6.0, -5.0) * zoom,
                    Align2::RIGHT_BOTTOM,
                    shorten(footer, 30),
                    FontId::monospace(9.0 * zoom),
                    t.muted,
                );
            }
            for port in &geometry.ports {
                let connected = self
                    .scene
                    .edges
                    .iter()
                    .any(|edge| edge.from == port.reference || edge.to == port.reference);
                let color = if connected {
                    node.color
                } else {
                    node.color.gamma_multiply(0.4)
                };
                painter.circle_filled(port.center, metrics.port_radius * zoom, color);
                if node.size.unwrap_or(self.state.node_size) != NodeSize::Small {
                    let label = self
                        .scene
                        .port(&port.reference)
                        .map(|p| p.label.as_str())
                        .unwrap_or(&port.reference.port);
                    painter.text(
                        port.center
                            + vec2(if port.reference.output { -13.0 } else { 13.0 } * zoom, 0.0),
                        if port.reference.output {
                            Align2::RIGHT_CENTER
                        } else {
                            Align2::LEFT_CENTER
                        },
                        shorten(label, 18),
                        {
                            let mut font = t.font(crate::theme::FontRole::PortLabel);
                            font.size *= zoom;
                            font
                        },
                        metrics.port_label,
                    );
                }
                if self.interactive {
                    let p = ui.interact(
                        port.hit_rect,
                        self.id.with(("port", &port.reference)),
                        Sense::click_and_drag(),
                    );
                    if pointer.is_some_and(|mouse| port.hit_rect.contains(mouse))
                        && (self.state.wire.is_some() || p.hovered())
                    {
                        target = Some(port.reference.clone());
                        painter.circle_stroke(port.center, 6.0 * zoom, (1.2, node.color));
                    }
                    if p.drag_started() {
                        started_wire = Some(port.reference.clone());
                        self.state.moving = None;
                        self.state.marquee = None;
                    }
                    if p.double_clicked() {
                        if port.reference.output {
                            output
                                .events
                                .push(GraphEvent::PreviewRequested(port.reference.clone()));
                        } else {
                            for edge in self.scene.edges.iter().filter(|e| e.to == port.reference) {
                                output.events.push(GraphEvent::DisconnectRequested(edge.id));
                            }
                        }
                    }
                }
            }
        }
        if self.interactive {
            if let Some(moving) = self.state.moving_note.as_mut()
                && let Some(mouse) = pointer
            {
                moving.delta = mouse - moving.origin;
            }
            if ui.input(|i| i.pointer.any_released())
                && let Some(moving) = self.state.moving_note.take()
            {
                output.events.push(GraphEvent::NoteMoved {
                    id: moving.id,
                    position: moving.start + moving.delta / zoom,
                });
            }
            if let Some(port) = started_wire {
                self.state.wire = Some(port);
            }
            if let Some(origin) = &self.state.wire
                && let Some(start) = output.port(origin).map(|p| p.center)
                && let Some(end) = pointer
            {
                let points = if origin.output {
                    connection_path(start, end, 24.0 * zoom)
                } else {
                    connection_path(end, start, 24.0 * zoom)
                };
                painter.add(Shape::line(points, Stroke::new(1.5, t.bright)));
            }
            if ui.input(|i| i.pointer.any_released())
                && let Some(origin) = self.state.wire.take()
            {
                if let Some(other) = target
                    .filter(|other| other.node != origin.node && other.output != origin.output)
                {
                    let (from, to) = if origin.output {
                        (origin, other)
                    } else {
                        (other, origin)
                    };
                    let result = self
                        .validator
                        .map(|validate| validate(&from, &to))
                        .unwrap_or_else(|| {
                            let a = self
                                .scene
                                .port(&from)
                                .map(|p| p.kind.as_str())
                                .unwrap_or("");
                            let b = self.scene.port(&to).map(|p| p.kind.as_str()).unwrap_or("");
                            if a.is_empty() || b.is_empty() || a == b {
                                Ok(())
                            } else {
                                Err("Port types are incompatible".into())
                            }
                        });
                    match result {
                        Ok(()) => output
                            .events
                            .push(GraphEvent::ConnectionRequested { from, to }),
                        Err(reason) => {
                            output
                                .events
                                .push(GraphEvent::ConnectionRejected { from, to, reason })
                        }
                    }
                } else if let Some(screen) = pointer.filter(|p| rect.contains(*p)) {
                    output.events.push(GraphEvent::SearchRequested {
                        screen,
                        canvas: self.state.canvas_position(screen, rect),
                        origin: Some(origin),
                    });
                }
            }
            if let Some(moving) = self.state.moving.as_mut()
                && let Some(mouse) = pointer
            {
                moving.delta = mouse - moving.origin;
            }
            if ui.input(|i| i.pointer.any_released())
                && let Some(moving) = self.state.moving.take()
            {
                let positions = moving
                    .starts
                    .into_iter()
                    .map(|(id, start)| {
                        let mut pos = start + moving.delta / zoom;
                        if let Some(snap) = self.state.snap.filter(|v| v.is_finite() && *v > 0.0) {
                            pos.x = (pos.x / snap).round() * snap;
                            pos.y = (pos.y / snap).round() * snap;
                        }
                        (id, pos)
                    })
                    .collect();
                output.events.push(GraphEvent::NodesMoved(positions));
            }
            let on_node = pointer.is_some_and(|p| output.nodes.iter().any(|n| n.rect.contains(p)));
            let on_port = pointer.is_some_and(|p| {
                output
                    .nodes
                    .iter()
                    .flat_map(|n| &n.ports)
                    .any(|port| port.hit_rect.contains(p))
            });
            if output.response.clicked() && !on_node && !on_port {
                if let Some(edge) = hit_edge {
                    if modifiers.alt {
                        output.events.push(GraphEvent::DisconnectRequested(edge));
                    } else {
                        self.state.selected_edges = BTreeSet::from([edge]);
                    }
                } else {
                    next_selection.clear();
                    self.state.selected_edges.clear();
                }
            }
            if output.response.secondary_clicked()
                && !on_node
                && let Some(screen) = pointer
            {
                output.events.push(GraphEvent::ContextRequested {
                    screen,
                    node: None,
                    edge: hit_edge,
                });
            }
            if output.response.double_clicked()
                && !on_node
                && let Some(screen) = pointer
            {
                if let Some(edge) = hit_edge {
                    output.events.push(GraphEvent::PortalToggled(edge));
                } else {
                    output.events.push(GraphEvent::SearchRequested {
                        screen,
                        canvas: self.state.canvas_position(screen, rect),
                        origin: None,
                    });
                }
            }
            if output.response.drag_started_by(PointerButton::Primary)
                && !on_node
                && !on_port
                && self.state.moving_note.is_none()
                && !ui.input(|i| i.key_down(egui::Key::Space))
            {
                self.state.marquee = ui.input(|i| i.pointer.press_origin());
            }
            if let (Some(start), Some(mouse)) = (self.state.marquee, pointer) {
                let mr = Rect::from_two_pos(start, mouse);
                painter.rect_filled(mr, 0, t.focus.gamma_multiply(0.08));
                painter.rect_stroke(mr, 0, Stroke::new(1.0, t.focus), StrokeKind::Inside);
                if ui.input(|i| i.pointer.any_released()) {
                    if !modifiers.shift {
                        next_selection.clear();
                    }
                    for node in &output.nodes {
                        if mr.intersects(node.rect) {
                            next_selection.insert(node.id);
                        }
                    }
                    self.state.marquee = None;
                }
            }
            if self.keyboard
                && pointer.is_some_and(|p| rect.contains(p))
                && !ui.ctx().egui_wants_keyboard_input()
            {
                ui.input(|i| {
                    if i.key_pressed(egui::Key::Tab) {
                        let screen = pointer.unwrap_or(rect.center());
                        output.events.push(GraphEvent::SearchRequested {
                            screen,
                            canvas: self.state.canvas_position(screen, rect),
                            origin: None,
                        });
                    }
                    if i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace) {
                        output.events.push(GraphEvent::DeleteRequested {
                            nodes: next_selection.clone(),
                            edges: self.state.selected_edges.clone(),
                        });
                    }
                    if i.modifiers.command && i.key_pressed(egui::Key::D) {
                        output
                            .events
                            .push(GraphEvent::DuplicateRequested(next_selection.clone()));
                    }
                    if i.key_pressed(egui::Key::Home) {
                        self.state.frame_requested = true;
                    }
                });
            }
        }
        if next_selection != self.state.selected {
            self.state.selected = next_selection;
            output
                .events
                .push(GraphEvent::SelectionChanged(self.state.selected.clone()));
        }
        output
    }
}

pub fn connection_path(from: Pos2, to: Pos2, lead: f32) -> Vec<Pos2> {
    let lead = lead.max(4.0).min(((to.x - from.x).abs() * 0.3).max(4.0));
    if to.x >= from.x + lead * 2.0 {
        vec![from, from + vec2(lead, 0.0), to - vec2(lead, 0.0), to]
    } else {
        let mid = (from.y + to.y) * 0.5;
        vec![
            from,
            from + vec2(lead, 0.0),
            pos2(from.x + lead, mid),
            pos2(to.x - lead, mid),
            to - vec2(lead, 0.0),
            to,
        ]
    }
}
fn distance_to_path(point: Pos2, path: &[Pos2]) -> f32 {
    path.windows(2)
        .map(|s| {
            let d = s[1] - s[0];
            let t = ((point - s[0]).dot(d) / d.length_sq().max(0.01)).clamp(0.0, 1.0);
            point.distance(s[0] + d * t)
        })
        .fold(f32::INFINITY, f32::min)
}
fn shorten(text: &str, max: usize) -> String {
    let s: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        format!("{s}…")
    } else {
        s
    }
}
fn paint_node_icon(p: &egui::Painter, center: Pos2, size: f32, name: &str, color: Color32) {
    crate::icons::category(p, center, size, name, color);
}
