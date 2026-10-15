//! Native Gaea-workflow reconstruction. All drawing and interaction code is original Rust.
//! The public command boundary is shared by pointer actions and the automation shell.
mod graph;
mod icons;
mod panels;
pub mod terrain_view;
mod theme;

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use gaea_core::{Evaluation, Session, TerrainEngine};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct PortUi {
    pub node: u64,
    pub name: String,
    pub output: bool,
    pub rect: Rect,
    pub center: Pos2,
}
#[derive(Clone, Debug)]
pub struct NodeUi {
    pub id: u64,
    pub rect: Rect,
    pub inputs: Vec<PortUi>,
    pub outputs: Vec<PortUi>,
}
#[derive(Clone)]
struct SearchState {
    position: Pos2,
    graph_position: Pos2,
    query: String,
    category: Option<String>,
    from_port: Option<PortUi>,
}
pub struct GaeaApp {
    pub session: Session,
    engine: TerrainEngine,
    evaluation: Option<Evaluation>,
    dirty: bool,
    selected: BTreeSet<u64>,
    active_tab: u64,
    locked: bool,
    preview_port: String,
    zoom: f32,
    pan: Vec2,
    frame_next: bool,
    compact: bool,
    compact_cards: bool,
    exit_requested: bool,
    show_toolbox: bool,
    show_data: bool,
    show_grid: bool,
    show_modifiers: bool,
    right_width: f32,
    data_width: f32,
    split: f32,
    node_ui: Vec<NodeUi>,
    layout: BTreeMap<String, Rect>,
    search: Option<SearchState>,
    suite_graph: gaea_ui::graph::GraphState,
    suite_search: gaea_ui::widgets::SearchPopup,
    suite_tree: gaea_ui::tree::TreeState,
    status: String,
    error: Option<String>,
    graph_menu: Option<Pos2>,
    context_node: Option<u64>,
    actions: Vec<(String, Value)>,
    project_path: Option<std::path::PathBuf>,
    terrain_state: terrain_view::TerrainViewState,
    inspect_tab: usize,
    data_tab: usize,
    note_editor: Option<(u64, String)>,
    help: bool,
}

impl Default for GaeaApp {
    fn default() -> Self {
        Self::new()
    }
}
impl GaeaApp {
    pub fn new() -> Self {
        let session = Session::new();
        let selected = session
            .project
            .nodes
            .first()
            .map(|n| n.id)
            .into_iter()
            .collect();
        let active_tab = session.project.tabs.first().map(|tab| tab.id).unwrap_or(1);
        let mut suite_tree = gaea_ui::tree::TreeState::default();
        suite_tree
            .expanded
            .extend(session.project.tabs.iter().map(|t| format!("tab:{}", t.id)));
        Self {
            session,
            engine: TerrainEngine::new(),
            evaluation: None,
            dirty: true,
            selected,
            active_tab,
            locked: false,
            preview_port: "Out".into(),
            zoom: 0.875,
            pan: Vec2::ZERO,
            frame_next: true,
            compact: false,
            compact_cards: false,
            exit_requested: false,
            show_toolbox: true,
            show_data: true,
            show_grid: false,
            show_modifiers: false,
            right_width: 344.0,
            data_width: 297.0,
            split: 0.5,
            node_ui: vec![],
            layout: BTreeMap::new(),
            search: None,
            suite_graph: Default::default(),
            suite_search: gaea_ui::widgets::SearchPopup::new("terrain-node-search"),
            suite_tree,
            status: "Idle".into(),
            error: None,
            graph_menu: None,
            context_node: None,
            actions: vec![],
            project_path: None,
            terrain_state: Default::default(),
            inspect_tab: 0,
            data_tab: 0,
            note_editor: None,
            help: false,
        }
    }
    pub fn setup(ctx: &egui::Context) {
        theme::setup(ctx);
    }

    /// Context entry point for control/snapshot clients. eframe uses the native Ui entry point.
    pub fn ui(&mut self, ctx: &egui::Context) {
        let mut ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::new("gaea-root"),
            egui::UiBuilder::new().max_rect(ctx.content_rect()),
        );
        self.show(&mut ui);
    }

    pub fn dispatch(&mut self, command: &str, params: Value) -> Result<Value, String> {
        match command {
            "ui.inspect" => return Ok(self.inspect()),
            "ui.select" => {
                self.selected.clear();
                if let Some(ids) = params.get("ids").and_then(Value::as_array) {
                    self.selected.extend(ids.iter().filter_map(Value::as_u64));
                }
                if let Some(id) = params.get("id").and_then(Value::as_u64) {
                    self.selected.insert(id);
                }
                self.selected
                    .retain(|id| self.session.project.nodes.iter().any(|n| n.id == *id));
                self.preview_port = "Out".into();
                self.dirty = true;
                return Ok(json!({"selected":self.selected}));
            }
            "ui.frame" => {
                self.frame_next = true;
                return Ok(Value::Bool(true));
            }
            "ui.search" => {
                let position = params
                    .get("position")
                    .and_then(Value::as_array)
                    .and_then(|v| {
                        Some(pos2(
                            v.first()?.as_f64()? as f32,
                            v.get(1)?.as_f64()? as f32,
                        ))
                    })
                    .unwrap_or_else(|| {
                        self.layout
                            .get("graph")
                            .map(Rect::center)
                            .unwrap_or(pos2(400.0, 500.0))
                    });
                self.open_search(
                    position,
                    params
                        .get("category")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    None,
                );
                if let Some(search) = self.search.as_mut() {
                    search.query = params
                        .get("query")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .into();
                }
                return Ok(Value::Bool(true));
            }
            "ui.set" => {
                if let Some(value) = params.get("zoom").and_then(Value::as_f64) {
                    self.zoom = (value as f32).clamp(0.2, 2.0);
                }
                if let Some(value) = params.get("pan").and_then(Value::as_array)
                    && let (Some(x), Some(y)) = (
                        value.first().and_then(Value::as_f64),
                        value.get(1).and_then(Value::as_f64),
                    )
                {
                    self.pan = vec2(x as f32, y as f32);
                    self.frame_next = false;
                }
                if let Some(value) = params.get("compact").and_then(Value::as_bool) {
                    self.compact = value;
                    self.compact_cards = false;
                }
                if let Some(value) = params.get("node_style").and_then(Value::as_str) {
                    match value {
                        "standard" | "expanded" => {
                            self.compact = false;
                            self.compact_cards = false;
                        }
                        "compact" => {
                            self.compact = false;
                            self.compact_cards = true;
                        }
                        "small" => {
                            self.compact = true;
                            self.compact_cards = false;
                        }
                        _ => return Err("node_style must be standard, compact or small".into()),
                    }
                }
                if let Some(value) = params.get("toolbox").and_then(Value::as_bool) {
                    self.show_toolbox = value;
                }
                if let Some(value) = params.get("data_view").and_then(Value::as_bool) {
                    self.show_data = value;
                }
                if let Some(value) = params.get("grid").and_then(Value::as_bool) {
                    self.show_grid = value;
                }
                if let Some(value) = params.get("data_tab").and_then(Value::as_str) {
                    self.data_tab = match value {
                        "terrain" => 0,
                        "build" => 1,
                        "stats" => 2,
                        "vars" | "parameters" => 3,
                        _ => return Err("data_tab must be terrain, build, stats or vars".into()),
                    };
                }
                if let Some(value) = params.get("modifiers").and_then(Value::as_bool) {
                    self.show_modifiers = value;
                }
                if let Some(value) = params.get("tab").and_then(Value::as_u64) {
                    self.active_tab = value;
                    self.frame_next = true;
                }
                if let Some(value) = params.get("right_width").and_then(Value::as_f64) {
                    self.right_width = (value as f32).clamp(220.0, 520.0);
                }
                if let Some(value) = params.get("split").and_then(Value::as_f64) {
                    self.split = (value as f32).clamp(0.25, 0.75);
                }
                if let Some(value) = params.get("preview_port").and_then(Value::as_str) {
                    self.preview_port = value.into();
                    self.dirty = true;
                }
                return Ok(self.inspect());
            }
            "ui.menu.invoke" => {
                let id = params
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or("Menu invocation needs an id")?;
                self.menu_action(id);
                self.flush();
                return Ok(Value::Bool(true));
            }
            _ => {}
        }
        let result = self.session.execute(command, params.clone())?;
        if command == "preview.lock" {
            self.locked = params.get("id").and_then(Value::as_u64).is_some();
        }
        if (command == "node.add" || command == "node.duplicate")
            && let Some(id) = result.get("id").and_then(Value::as_u64)
        {
            self.selected = BTreeSet::from([id]);
            self.preview_port = "Out".into();
        }
        if command == "edit.paste"
            && let Some(ids) = result.get("ids").and_then(Value::as_array)
        {
            self.selected = ids.iter().filter_map(Value::as_u64).collect();
        }
        if command.starts_with("project.") && command != "project.save" {
            self.active_tab = self.session.project.tabs.first().map(|t| t.id).unwrap_or(1);
            self.selected = self
                .session
                .project
                .nodes
                .first()
                .map(|n| n.id)
                .into_iter()
                .collect();
            self.suite_tree.expanded = self
                .session
                .project
                .tabs
                .iter()
                .map(|t| format!("tab:{}", t.id))
                .collect();
            self.frame_next = true;
            self.locked = false;
            self.suite_graph.cancel_gesture();
            self.preview_port = "Out".into();
        }
        if command == "tab.add"
            && let Some(id) = result.get("id").and_then(Value::as_u64)
        {
            self.active_tab = id;
            self.suite_tree.expanded.insert(format!("tab:{id}"));
            self.frame_next = true;
        }
        self.selected
            .retain(|id| self.session.project.nodes.iter().any(|n| n.id == *id));
        if !matches!(
            command,
            "node.move"
                | "node.rename"
                | "edit.copy"
                | "project.save"
                | "group.create"
                | "group.collapse"
                | "note.add"
                | "note.set"
                | "tab.add"
                | "tab.move"
        ) {
            self.dirty = true;
        }
        self.status = match command {
            "edit.undo" => "Undo".into(),
            "edit.redo" => "Redo".into(),
            _ => "Idle".into(),
        };
        Ok(result)
    }

    pub fn inspect(&self) -> Value {
        let rect = |r: Rect| json!({"x":r.min.x,"y":r.min.y,"width":r.width(),"height":r.height(),"min":[r.min.x,r.min.y],"max":[r.max.x,r.max.y],"center":[r.center().x,r.center().y]});
        let port = |p: &PortUi| json!({"node":p.node,"name":p.name,"output":p.output,"rect":rect(p.rect),"center":[p.center.x,p.center.y]});
        json!({"project":self.session.project,"selected":self.selected,"active_tab":self.active_tab,"data_tab":(["terrain","build","stats","vars"][self.data_tab]),"preview_locked":self.locked,"preview_node":self.preview_node(),"preview_port":self.preview_port,"graph":{"zoom":self.zoom,"pan":[self.pan.x,self.pan.y],"compact":self.compact,"node_style":if self.compact{"small"}else if self.compact_cards{"compact"}else{"standard"},"nodes":self.node_ui.iter().map(|n|json!({"id":n.id,"rect":rect(n.rect),"inputs":n.inputs.iter().map(&port).collect::<Vec<_>>(),"outputs":n.outputs.iter().map(&port).collect::<Vec<_>>() })).collect::<Vec<_>>()},"layout":self.layout.iter().map(|(k,r)|(k.clone(),rect(*r))).collect::<BTreeMap<_,_>>(),"search":self.search.as_ref().map(|s|json!({"query":s.query,"category":s.category,"position":[s.position.x,s.position.y]})),"status":self.status,"error":self.error,"evaluation":self.evaluation.as_ref().map(|e|json!({"width":e.field.width,"height":e.field.height,"elapsed_ms":e.elapsed_ms,"cache_hits":e.cache_hits}))})
    }

    fn queue(&mut self, command: &str, params: Value) {
        self.actions.push((command.into(), params));
    }
    fn flush(&mut self) {
        for (command, params) in std::mem::take(&mut self.actions) {
            if let Err(error) = self.dispatch(&command, params) {
                self.status = error;
            }
        }
    }
    fn selected_node(&self) -> Option<&gaea_core::Node> {
        self.selected
            .first()
            .and_then(|id| self.session.project.nodes.iter().find(|n| n.id == *id))
    }
    fn preview_node(&self) -> Option<u64> {
        if self.locked {
            self.session.project.preview
        } else {
            self.selected
                .first()
                .copied()
                .or(self.session.project.preview)
        }
    }
    fn evaluate(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        let Some(node) = self.preview_node() else {
            self.evaluation = None;
            self.error = None;
            return;
        };
        match self
            .engine
            .evaluate(&self.session.project, node, &self.preview_port)
        {
            Ok(evaluation) => {
                self.evaluation = Some(evaluation);
                self.error = None;
                self.status = "Idle".into();
            }
            Err(error) => {
                self.error = Some(error.clone());
                self.status = error;
                self.evaluation = None;
            }
        }
    }
    fn show(&mut self, ui: &mut egui::Ui) {
        if self.exit_requested {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            self.exit_requested = false;
        }
        self.layout.clear();
        self.handle_keys(ui.ctx());
        self.flush();
        self.evaluate();
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, theme::WINDOW);
        let top = Rect::from_min_max(all.min, pos2(all.right(), all.top() + 41.0));
        let bottom = Rect::from_min_max(pos2(all.left(), all.bottom() - 20.0), all.max);
        let right = Rect::from_min_max(
            pos2(all.right() - self.right_width, top.bottom() + 1.0),
            pos2(all.right() - 6.0, bottom.top() - 5.0),
        );
        let center = Rect::from_min_max(
            pos2(all.left() + 6.0, top.bottom() + 1.0),
            pos2(right.left() - 4.0, bottom.top() - 5.0),
        );
        let topheight = (center.height() * self.split)
            .floor()
            .clamp(170.0, (center.height() - 170.0).max(170.0));
        let viewport = Rect::from_min_max(
            center.min,
            pos2(center.right(), center.top() + topheight - 3.0),
        );
        let lower = Rect::from_min_max(pos2(center.left(), viewport.bottom() + 6.0), center.max);
        let tools = Rect::from_min_max(pos2(lower.right() - 34.0, lower.top()), lower.max);
        let tree = Rect::from_min_max(
            pos2(
                if self.show_data {
                    tools.left() - self.data_width - 2.0
                } else {
                    tools.left()
                },
                lower.top(),
            ),
            pos2(tools.left() - 2.0, lower.bottom()),
        );
        let graph = Rect::from_min_max(
            lower.min,
            pos2(
                if self.show_data {
                    tree.left() - 4.0
                } else {
                    tools.left() - 2.0
                },
                lower.bottom(),
            ),
        );
        for (name, r) in [
            ("header", top),
            ("status", bottom),
            ("properties", right),
            ("viewport", viewport),
            ("graph", graph),
            ("data_view", tree),
            ("graph_toolbar", tools),
        ] {
            self.layout.insert(name.into(), r);
        }
        self.header(ui, top);
        self.viewport(ui, viewport);
        self.graph(ui, graph);
        self.graph_toolbar(ui, tools);
        if self.show_data {
            self.data_view(ui, tree);
        }
        self.properties(ui, right);
        self.status_bar(ui, bottom);
        self.resize_handles(ui, center, right, viewport, tree);
        self.search_popup(ui.ctx());
        self.graph_context(ui.ctx());
        self.dialogs(ui.ctx());
        self.flush();
    }
    fn resize_handles(
        &mut self,
        ui: &mut egui::Ui,
        center: Rect,
        right: Rect,
        viewport: Rect,
        tree: Rect,
    ) {
        let split = Rect::from_min_max(
            pos2(center.left(), viewport.bottom()),
            pos2(center.right(), viewport.bottom() + 6.0),
        );
        let r = ui
            .interact(split, ui.id().with("split"), egui::Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeVertical);
        if r.dragged() {
            self.split = ((ui.input(|i| i.pointer.hover_pos().unwrap_or(viewport.max).y)
                - center.top())
                / center.height())
            .clamp(0.25, 0.75);
        }
        let side = Rect::from_min_max(
            pos2(right.left() - 4.0, right.top()),
            pos2(right.left(), right.bottom()),
        );
        let r = ui
            .interact(side, ui.id().with("right-split"), egui::Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if r.dragged() {
            self.right_width = (ui.max_rect().right()
                - ui.input(|i| i.pointer.hover_pos().unwrap_or(right.min).x))
            .clamp(230.0, 520.0);
        }
        if self.show_data {
            let r = ui
                .interact(
                    Rect::from_min_max(
                        pos2(tree.left() - 4.0, tree.top()),
                        pos2(tree.left(), tree.bottom()),
                    ),
                    ui.id().with("data-split"),
                    egui::Sense::drag(),
                )
                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
            if r.dragged() {
                self.data_width = (tree.right()
                    - ui.input(|i| i.pointer.hover_pos().unwrap_or(tree.min).x))
                .clamp(150.0, 420.0);
            }
        }
    }
}

impl eframe::App for GaeaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
