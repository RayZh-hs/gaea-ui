use crate::{GaeaApp, NodeUi, PortUi, SearchState, icons, theme};
use egui::{
    Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use gaea_core::{Node, definition, definitions};
use serde_json::json;

const NODE_WIDTH: f32 = 230.0;
const NODE_MIN_HEIGHT: f32 = 80.0;
const PORT_PITCH: f32 = 16.0;

impl GaeaApp {
    fn node_size(&self, node: &Node) -> Vec2 {
        if self.compact {
            return vec2(64.0, 64.0);
        }
        if self.compact_cards {
            return vec2(170.0, 64.0);
        }
        let count = definition(&node.kind)
            .map(|d| d.inputs.len().max(d.outputs.len()))
            .unwrap_or(1);
        vec2(
            NODE_WIDTH,
            NODE_MIN_HEIGHT.max(60.0 + count as f32 * PORT_PITCH),
        )
    }
    fn screen_to_graph(&self, p: Pos2, canvas: Rect) -> Pos2 {
        ((p - canvas.min - self.pan) / self.zoom).to_pos2()
    }
    pub(super) fn open_search(
        &mut self,
        position: Pos2,
        category: Option<String>,
        from_port: Option<PortUi>,
    ) {
        let canvas = self
            .layout
            .get("graph_canvas")
            .copied()
            .unwrap_or(Rect::NOTHING);
        let graph_position = if canvas.is_finite() {
            self.screen_to_graph(position, canvas)
        } else {
            pos2(100.0, 100.0)
        };
        self.search = Some(SearchState {
            position,
            graph_position,
            query: String::new(),
            category,
            from_port,
        });
        self.suite_search.open(position);
        self.graph_menu = None;
    }
    pub(super) fn graph(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, 3, theme::GRAPH);
        let tabheight = 22.0;
        let canvas = Rect::from_min_max(rect.min + vec2(1.0, tabheight), rect.max - vec2(1.0, 1.0));
        self.layout.insert("graph_canvas".into(), canvas);
        p.rect_stroke(canvas, 0, Stroke::new(1.0, theme::GOLD), StrokeKind::Inside);
        let mut tx = rect.left() + 2.0;
        for tab in self.session.project.tabs.clone() {
            let width = (tab.name.chars().count() as f32 * 6.0 + 34.0).clamp(114.0, 180.0);
            let tr = Rect::from_min_size(pos2(tx, rect.top() + 1.0), vec2(width, tabheight));
            let active = tab.id == self.active_tab;
            if active {
                p.rect_filled(tr, 4, Color32::from_rgb(63, 60, 43));
                p.rect_stroke(tr, 4, Stroke::new(1.0, theme::GOLD), StrokeKind::Inside);
                p.line_segment(
                    [
                        tr.left_bottom() + vec2(1.0, 0.0),
                        tr.right_bottom() - vec2(1.0, 0.0),
                    ],
                    Stroke::new(2.0, theme::GRAPH),
                );
                p.rect_filled(
                    Rect::from_min_size(tr.min + vec2(6.0, 5.0), vec2(2.0, 13.0)),
                    0,
                    theme::GOLD,
                );
            }
            p.text(
                tr.min + vec2(17.0, 12.0),
                Align2::LEFT_CENTER,
                &tab.name,
                FontId::proportional(11.0),
                if active { theme::LIGHT } else { theme::TEXT },
            );
            let response = ui.interact(tr, ui.id().with(("graph-tab", tab.id)), Sense::click());
            if response.clicked() {
                self.active_tab = tab.id;
                self.frame_next = true;
                self.selected.clear();
            }
            response.context_menu(|ui| {
                if ui.button("Move selected nodes here").clicked() {
                    for id in self.selected.clone() {
                        self.queue("tab.move", json!({"id":id,"tab":tab.id}));
                    }
                    ui.close();
                }
            });
            tx += width + 2.0;
        }
        let add = Rect::from_min_size(pos2(tx + 3.0, rect.top() + 4.0), vec2(19.0, 18.0));
        if ui
            .interact(add, ui.id().with("add-tab"), Sense::click())
            .on_hover_text("Add graph tab")
            .clicked()
        {
            self.queue("tab.add", json!({}));
        }
        icons::small(&p, add.center(), "plus", theme::MUTED);
        let content = if self.show_toolbox {
            Rect::from_min_max(canvas.min + vec2(88.0, 0.0), canvas.max)
        } else {
            canvas
        };
        let nodes: Vec<Node> = self
            .session
            .project
            .nodes
            .iter()
            .filter(|n| n.tab == self.active_tab)
            .cloned()
            .collect();
        if self.frame_next && content.width() > 0.0 {
            self.frame_next = false;
            if !nodes.is_empty() {
                let bounds = nodes.iter().fold(Rect::NOTHING, |bounds, node| {
                    bounds.union(Rect::from_min_size(
                        pos2(node.x, node.y),
                        self.node_size(node),
                    ))
                });
                if nodes.len() > 1 {
                    self.zoom = ((content.width() - 110.0) / bounds.width())
                        .min((content.height() - 100.0) / bounds.height())
                        .clamp(0.25, 0.875);
                }
                self.pan = content.center()
                    + if nodes.len() == 1 {
                        vec2(30.8, 1.5)
                    } else {
                        Vec2::ZERO
                    }
                    - canvas.min
                    - bounds.center().to_vec2() * self.zoom;
            }
        }
        use gaea_ui::graph::{Edge, GraphCanvas, GraphEvent, GraphScene, NodeSize, Port, PortRef};
        let mut scene = GraphScene::default();
        for node in &nodes {
            let Some(def) = definition(&node.kind) else {
                continue;
            };
            let mut view = gaea_ui::graph::Node::new(node.id, &node.name, pos2(node.x, node.y))
                .icon(&node.kind)
                .color(theme::color(def.category));
            view.inputs = def
                .inputs
                .iter()
                .map(|p| {
                    Port::new(p.name)
                        .kind(format!("{:?}", p.kind))
                        .optional(p.optional)
                })
                .collect();
            view.outputs = def
                .outputs
                .iter()
                .map(|p| Port::new(p.name).kind(format!("{:?}", p.kind)))
                .collect();
            view.bypassed = node.bypassed;
            view.badge = node.exporting.then(|| "E".into());
            view.footer = self
                .evaluation
                .as_ref()
                .filter(|_| self.preview_node() == Some(node.id))
                .map(|e| format!("{:.2}s", e.elapsed_ms / 1000.0));
            scene.nodes.push(view);
        }
        scene.edges = self
            .session
            .project
            .edges
            .iter()
            .filter(|edge| scene.node(edge.from).is_some() && scene.node(edge.to).is_some())
            .map(|edge| {
                let mut view = Edge::new(
                    edge.id,
                    PortRef::output(edge.from, &edge.from_port),
                    PortRef::input(edge.to, &edge.to_port),
                );
                view.portal = edge.portal;
                view
            })
            .collect();
        scene.groups = self
            .session
            .project
            .groups
            .iter()
            .filter(|group| group.nodes.iter().any(|id| scene.node(*id).is_some()))
            .map(|g| gaea_ui::graph::Group {
                id: g.id,
                title: g.name.clone(),
                members: g.nodes.clone(),
                color: Color32::from_rgb(g.color[0], g.color[1], g.color[2]),
                collapsed: g.collapsed,
            })
            .collect();
        scene.notes = self
            .session
            .project
            .notes
            .iter()
            .filter(|note| note.tab == self.active_tab)
            .map(|n| gaea_ui::graph::Note {
                id: n.id,
                text: n.text.clone(),
                position: pos2(n.x, n.y),
                size: vec2(210.0, 100.0),
                color: theme::GOLD,
            })
            .collect();
        self.suite_graph.zoom = self.zoom;
        self.suite_graph.pan = self.pan + (canvas.min - content.min);
        self.suite_graph.selected = self.selected.clone();
        self.suite_graph.show_grid = self.show_grid;
        self.suite_graph.node_size = if self.compact {
            NodeSize::Small
        } else if self.compact_cards {
            NodeSize::Compact
        } else {
            NodeSize::Standard
        };
        // Terrain semantics, including cycle detection, stay in Session::execute.
        let validator = |_: &PortRef, _: &PortRef| Ok(());
        let response = GraphCanvas::new("terrain-graph", &scene, &mut self.suite_graph)
            .validate_connection(&validator)
            .keyboard_shortcuts(false)
            .interactive(self.search.is_none() && self.graph_menu.is_none())
            .show(ui, content);
        self.zoom = self.suite_graph.zoom;
        self.pan = self.suite_graph.pan + (content.min - canvas.min);
        self.node_ui = response
            .nodes
            .iter()
            .map(|n| {
                let port = |p: &gaea_ui::graph::PortGeometry| PortUi {
                    node: p.reference.node,
                    name: p.reference.port.clone(),
                    output: p.reference.output,
                    rect: p.hit_rect,
                    center: p.center,
                };
                NodeUi {
                    id: n.id,
                    rect: n.rect,
                    inputs: n
                        .ports
                        .iter()
                        .filter(|p| !p.reference.output)
                        .map(port)
                        .collect(),
                    outputs: n
                        .ports
                        .iter()
                        .filter(|p| p.reference.output)
                        .map(port)
                        .collect(),
                }
            })
            .collect();
        for event in response.events {
            match event {
                GraphEvent::SelectionChanged(selected) => {
                    self.selected = selected;
                    self.dirty = true;
                }
                GraphEvent::NodesMoved(positions) => {
                    for (id, p) in &positions {
                        self.queue("node.move", json!({"id":id,"x":p.x,"y":p.y}));
                    }
                    if positions.len() == 1 {
                        self.try_drop_insert(positions[0].0, ui.input(|i| i.pointer.hover_pos()));
                    }
                }
                GraphEvent::ConnectionRequested { from, to } => self.queue(
                    "graph.connect",
                    json!({"from":from.node,"from_port":from.port,"to":to.node,"to_port":to.port}),
                ),
                GraphEvent::ConnectionRejected { reason, .. } => self.status = reason,
                GraphEvent::DisconnectRequested(id) => {
                    self.queue("graph.disconnect", json!({"id":id}))
                }
                GraphEvent::PortalToggled(id) => self.queue("portal.toggle", json!({"id":id})),
                GraphEvent::SearchRequested { screen, origin, .. } => {
                    let origin = origin.and_then(|p| {
                        self.node_ui
                            .iter()
                            .flat_map(|n| n.inputs.iter().chain(&n.outputs))
                            .find(|v| v.node == p.node && v.name == p.port && v.output == p.output)
                            .cloned()
                    });
                    self.open_search(screen, None, origin);
                }
                GraphEvent::ContextRequested { screen, node, .. } => {
                    self.graph_menu = Some(screen);
                    self.context_node = node;
                }
                GraphEvent::PreviewRequested(port) => {
                    self.preview_port = port.port;
                    self.queue("preview.lock", json!({"id":port.node}));
                }
                GraphEvent::GroupToggled(id) => self.queue("group.collapse", json!({"id":id})),
                GraphEvent::NoteMoved { id, position } => {
                    self.queue("note.set", json!({"id":id,"x":position.x,"y":position.y}))
                }
                GraphEvent::NoteActivated(id) => {
                    if let Some(note) = self.session.project.notes.iter().find(|n| n.id == id) {
                        self.note_editor = Some((id, note.text.clone()));
                    }
                }
                _ => {}
            }
        }
        if let Some(error) = response.error {
            self.status = error;
        }
        if self.show_toolbox {
            self.toolbox(ui, canvas);
        }
        self.graph_meter(ui, canvas);
    }

    fn try_drop_insert(&mut self, node: u64, pointer: Option<Pos2>) {
        if self
            .session
            .project
            .edges
            .iter()
            .any(|e| e.from == node || e.to == node)
        {
            return;
        }
        let Some(pointer) = pointer else {
            return;
        };
        let Some(def) = self
            .session
            .project
            .nodes
            .iter()
            .find(|n| n.id == node)
            .and_then(|n| definition(&n.kind))
        else {
            return;
        };
        let (Some(input), Some(output)) = (def.inputs.first(), def.outputs.first()) else {
            return;
        };
        for edge in self.session.project.edges.clone() {
            let from = self
                .node_ui
                .iter()
                .find(|n| n.id == edge.from)
                .and_then(|n| n.outputs.iter().find(|p| p.name == edge.from_port));
            let to = self
                .node_ui
                .iter()
                .find(|n| n.id == edge.to)
                .and_then(|n| n.inputs.iter().find(|p| p.name == edge.to_port));
            if let (Some(from), Some(to)) = (from, to)
                && distance_to_path(pointer, &cable(from.center, to.center, self.zoom)) < 35.0
            {
                self.queue("graph.disconnect", json!({"id":edge.id}));
                self.queue("graph.connect",json!({"from":edge.from,"from_port":edge.from_port,"to":node,"to_port":input.name}));
                self.queue("graph.connect",json!({"from":node,"from_port":output.name,"to":edge.to,"to_port":edge.to_port}));
                break;
            }
        }
    }
    fn toolbox(&mut self, ui: &mut egui::Ui, canvas: Rect) {
        let p = ui.painter().with_clip_rect(canvas);
        let tile = vec2(73.0, 27.0);
        let mut y = canvas.top() + 24.0;
        for (name, color) in theme::CATEGORIES {
            let rect = Rect::from_min_size(pos2(canvas.left() + 7.0, y), tile);
            p.rect_filled(rect, 1, theme::TILE);
            let response = ui.interact(rect, ui.id().with(("toolbox", name)), Sense::click());
            if response.hovered() {
                p.rect_filled(rect, 1, Color32::from_gray(45));
            }
            icons::category(&p, rect.min + vec2(13.0, 13.0), 13.0, name, color);
            p.text(
                rect.min + vec2(25.0, 13.0),
                Align2::LEFT_CENTER,
                name,
                FontId::proportional(9.0),
                theme::TEXT,
            );
            if response.clicked() {
                self.open_search(rect.right_top() + vec2(4.0, 0.0), Some(name.into()), None);
            }
            y += 29.0;
        }
    }
    fn graph_meter(&self, ui: &egui::Ui, canvas: Rect) {
        let p = ui.painter();
        let r = Rect::from_min_size(canvas.left_bottom() + vec2(2.0, -21.0), vec2(154.0, 20.0));
        p.rect_filled(r, 2, theme::TILE);
        let c = r.min + vec2(12.0, 11.0);
        p.add(Shape::line(
            vec![
                c + vec2(-6.0, 0.0),
                c + vec2(-3.0, 0.0),
                c + vec2(-1.0, -4.0),
                c + vec2(1.0, 4.0),
                c + vec2(3.0, -1.0),
                c + vec2(6.0, -1.0),
            ],
            Stroke::new(1.0, theme::MUTED),
        ));
        p.text(
            r.min + vec2(24.0, 11.0),
            Align2::LEFT_CENTER,
            self.evaluation
                .as_ref()
                .map(|e| format!("00:{:02}", (e.elapsed_ms / 1000.0) as u64))
                .unwrap_or("00:00".into()),
            FontId::proportional(9.0),
            theme::TEXT,
        );
        for i in 0..22 {
            let x = r.left() + 66.0 + i as f32 * 2.6;
            p.line_segment(
                [pos2(x, r.top() + 6.0), pos2(x, r.top() + 15.0)],
                Stroke::new(1.0, Color32::from_gray(if i < 12 { 83 } else { 55 })),
            );
        }
    }

    pub(super) fn search_popup(&mut self, ctx: &egui::Context) {
        use gaea_ui::{
            icons::Glyph,
            widgets::{SearchAction, SearchItem},
        };
        let Some(mut search) = self.search.take() else {
            return;
        };
        self.suite_search.query = search.query.clone();
        let mut defs: Vec<_> = definitions()
            .into_iter()
            .filter(|d| search.category.as_ref().is_none_or(|c| d.category == c))
            .collect();
        if search.category.is_none() {
            let order = [
                "Erosion2", "Perlin", "Combine", "Mountain", "Ridge", "Warp", "Terrace", "Height",
                "Slope", "Output",
            ];
            defs.sort_by_key(|d| order.iter().position(|name| *name == d.kind).unwrap_or(100));
        }
        let items: Vec<_> = defs
            .iter()
            .map(|d| {
                let mut item = SearchItem::new(d.kind, d.name);
                item.detail = d.category.into();
                item.shortcut = d.short.into();
                item.icon = Some(Glyph::from_name(d.kind));
                item.color = Some(theme::color(d.category));
                item
            })
            .collect();
        let action = self.suite_search.show(ctx, &items);
        search.query = self.suite_search.query.clone();
        match action {
            SearchAction::Selected(kind) => {
                match self.dispatch("node.add",json!({"kind":kind,"x":search.graph_position.x,"y":search.graph_position.y,"tab":self.active_tab})) {
                    Ok(value) => {
                        if let (Some(id),Some(wire),Some(def))=(value.get("id").and_then(|v|v.as_u64()),search.from_port,definition(&kind)) {
                            if wire.output {if let Some(input)=def.inputs.first(){self.queue("graph.connect",json!({"from":wire.node,"from_port":wire.name,"to":id,"to_port":input.name}));}}
                            else if let Some(output)=def.outputs.first(){self.queue("graph.connect",json!({"from":id,"from_port":output.name,"to":wire.node,"to_port":wire.name}));}
                        }
                    }, Err(error)=>self.status=error,
                }
            },
            SearchAction::None=>self.search=Some(search),
            SearchAction::Closed=>{},
        }
    }
}

fn cable(from: Pos2, to: Pos2, zoom: f32) -> Vec<Pos2> {
    let lead = (24.0 * zoom)
        .min((to.x - from.x).abs() * 0.35)
        .max(10.0 * zoom);
    vec![from, from + vec2(lead, 0.0), to - vec2(lead, 0.0), to]
}
fn distance_to_path(point: Pos2, points: &[Pos2]) -> f32 {
    points
        .windows(2)
        .map(|p| {
            let delta = p[1] - p[0];
            let t = ((point - p[0]).dot(delta) / delta.length_sq().max(0.001)).clamp(0.0, 1.0);
            point.distance(p[0] + delta * t)
        })
        .fold(f32::INFINITY, f32::min)
}
