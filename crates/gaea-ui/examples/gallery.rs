//! A composable workbench with application-owned image nodes. No terrain dependency.
use gaea_ui::{
    egui::{self, Color32, Pos2, Rect, Vec2, pos2, vec2},
    icons::{Glyph, paint_icon},
    layout::{DockLayout, DockNode, DockSide},
    prelude::*,
    presets::{Inspector, InspectorState, Menu, MenuItem, Property, PropertySection},
    theme::{FontRole, tokens},
    tree::{TreeEvent, TreeItem, TreeState, TreeView},
    widgets::{
        FlatButton, ModalDialog, SearchAction, SearchItem, SearchPopup, SliderRowOptions,
        flat_button, slider_row,
    },
};
use std::{collections::BTreeSet, path::PathBuf};

struct Gallery {
    scene: GraphScene,
    graph: GraphState,
    workbench: WorkbenchPreset,
    tree: TreeState,
    inspector: InspectorState,
    sections: Vec<PropertySection>,
    search: SearchPopup,
    add_at: Pos2,
    origin: Option<PortRef>,
    dialog: bool,
    next_id: u64,
    next_edge: u64,
    status: String,
    amount: f64,
    compact: bool,
    commands: Vec<String>,
    workspace_path: PathBuf,
}
fn preset() -> WorkbenchPreset {
    let mut preset = WorkbenchPreset::gaea();
    preset.title = "GAEA UI".into();
    preset.layout = DockLayout::new(DockNode::horizontal(
        0.80,
        DockNode::vertical(
            0.51,
            DockNode::tabs(["Preview"]),
            DockNode::horizontal(
                0.76,
                DockNode::tabs(["Graph 1"]),
                DockNode::tabs_bottom(["Hierarchy", "Controls", "Stats", "Layout"]),
            ),
        ),
        DockNode::tabs(["Properties", "About"]),
    ));
    preset
}
impl Gallery {
    fn new(ctx: &egui::Context) -> Self {
        Theme::default().apply(ctx);
        let colors = tokens(ctx).category_colors;
        let scene = GraphScene {
            nodes: vec![
                Node::new(1, "Image source", pos2(55.0, 55.0))
                    .output(Port::new("Image").kind("image"))
                    .icon("Primitive")
                    .color(colors[0]),
                Node::new(2, "Levels", pos2(360.0, 100.0))
                    .input(Port::new("Image").kind("image"))
                    .input(Port::new("Mask").kind("mask").optional(true))
                    .output(Port::new("Image").kind("image"))
                    .icon("Modify")
                    .color(colors[2]),
                Node::new(3, "Export", pos2(670.0, 55.0))
                    .input(Port::new("Image").kind("image"))
                    .icon("Output")
                    .color(colors[7]),
                Node::new(4, "Mask", pos2(55.0, 205.0))
                    .output(Port::new("Mask").kind("mask"))
                    .icon("Derive")
                    .color(colors[5]),
            ],
            edges: vec![
                Edge::new(1, PortRef::output(1, "Image"), PortRef::input(2, "Image")),
                Edge::new(2, PortRef::output(2, "Image"), PortRef::input(3, "Image")),
                Edge::new(3, PortRef::output(4, "Mask"), PortRef::input(2, "Mask")),
            ],
            ..Default::default()
        };
        let mut graph = GraphState::default();
        graph.selected.insert(2);
        graph.frame_all();
        let mut tree = TreeState::default();
        tree.expanded.insert("graph".into());
        let mut section = PropertySection::new(
            "levels",
            "Levels",
            vec![
                Property::choices("mode", "Mode", 0, ["Linear", "Smooth", "Filmic"]),
                Property::number("exposure", "Exposure", 0.5, 0.0, 1.0),
                Property::number("contrast", "Contrast", 0.65, 0.0, 1.0),
                Property::number("gamma", "Gamma", 1.0, 0.1, 4.0),
            ],
        );
        for property in &mut section.fields {
            property.color = Some(colors[2]);
        }
        let mut output = PropertySection::new(
            "output",
            "Output",
            vec![
                Property::boolean("clamp", "Clamp output", true),
                Property::choices("depth", "Bit depth", 1, ["8 bit", "16 bit", "32 bit float"]),
            ],
        );
        output.collapsible = true;
        Self {
            scene,
            graph,
            workbench: preset(),
            tree,
            inspector: InspectorState::default(),
            sections: vec![section, output],
            search: SearchPopup::new("gallery-search"),
            add_at: Pos2::ZERO,
            origin: None,
            dialog: false,
            next_id: 5,
            next_edge: 4,
            status: "Drag panel tabs to rearrange · Tab to add a node · Home to frame".into(),
            amount: 0.5,
            compact: false,
            commands: vec![],
            workspace_path: std::env::temp_dir().join("gaea-ui-gallery.layout.json"),
        }
    }
    fn open_search(&mut self, screen: Pos2, canvas: Pos2, origin: Option<PortRef>) {
        self.add_at = canvas;
        self.origin = origin;
        self.search.open(screen);
    }
    fn menus() -> Vec<Menu> {
        vec![
            Menu::new(
                "File",
                vec![
                    MenuItem::new("save", "Save workspace"),
                    MenuItem::new("load", "Load workspace"),
                    MenuItem::new("reset", "Reset workspace"),
                ],
            ),
            Menu::new(
                "Edit",
                vec![
                    MenuItem::new("add", "Add node…").shortcut("Tab"),
                    MenuItem::new("delete", "Delete selected").shortcut("Del"),
                ],
            ),
            Menu::new(
                "Graph",
                vec![
                    MenuItem::new("frame", "Frame all").shortcut("Home"),
                    MenuItem::new("standard", "Standard nodes"),
                    MenuItem::new("compact", "Compact nodes"),
                    MenuItem::new("small", "Small nodes"),
                    MenuItem::new("grid", "Toggle grid"),
                ],
            ),
            Menu::new(
                "Layout",
                vec![
                    MenuItem::new("focus", "Graph focused"),
                    MenuItem::new("split", "Properties beside graph"),
                    MenuItem::new("float", "Float properties"),
                    MenuItem::new("reset", "Gaea arrangement"),
                ],
            ),
            Menu::new(
                "Tools",
                vec![
                    MenuItem::new("density", "Toggle compact controls"),
                    MenuItem::new("dialog", "Example dialog"),
                ],
            ),
        ]
    }
    fn command(&mut self, id: &str, ctx: &egui::Context) {
        let result = match id {
            "save" => serde_json::to_vec_pretty(&self.workbench)
                .map_err(|e| e.to_string())
                .and_then(|data| {
                    std::fs::write(&self.workspace_path, data).map_err(|e| e.to_string())
                })
                .map(|_| format!("Saved {}", self.workspace_path.display())),
            "load" => std::fs::read(&self.workspace_path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| {
                    serde_json::from_slice::<WorkbenchPreset>(&bytes).map_err(|e| e.to_string())
                })
                .and_then(|preset| {
                    preset.layout.validate()?;
                    self.workbench = preset;
                    Ok("Workspace restored".into())
                }),
            "reset" => {
                self.workbench = preset();
                self.graph.frame_all();
                Ok("Gaea arrangement restored".into())
            }
            "focus" => {
                self.workbench.layout = DockLayout::new(DockNode::horizontal(
                    0.74,
                    DockNode::tabs(["Graph 1"]),
                    DockNode::vertical(
                        0.5,
                        DockNode::tabs(["Preview"]),
                        DockNode::tabs([
                            "Properties",
                            "Hierarchy",
                            "Controls",
                            "Stats",
                            "Layout",
                            "About",
                        ]),
                    ),
                ));
                self.graph.frame_all();
                Ok("Graph focused arrangement".into())
            }
            "split" => self
                .workbench
                .layout
                .dock("Properties", "Graph 1", DockSide::Right)
                .map(|_| "Properties moved beside the graph".into()),
            "float" => self
                .workbench
                .layout
                .float("Properties", pos2(100.0, 100.0), vec2(300.0, 450.0))
                .map(|_| "Properties detached".into()),
            "frame" => {
                self.graph.frame_all();
                Ok("Graph framed".into())
            }
            "standard" => {
                self.graph.node_size = NodeSize::Standard;
                Ok("Standard nodes".into())
            }
            "compact" => {
                self.graph.node_size = NodeSize::Compact;
                Ok("Compact nodes".into())
            }
            "small" => {
                self.graph.node_size = NodeSize::Small;
                Ok("Small nodes".into())
            }
            "grid" => {
                self.graph.show_grid = !self.graph.show_grid;
                Ok("Grid toggled".into())
            }
            "density" => {
                self.compact = !self.compact;
                if self.compact {
                    Theme::compact().apply(ctx)
                } else {
                    Theme::default().apply(ctx)
                };
                Ok("Control spacing updated".into())
            }
            "dialog" => {
                self.dialog = true;
                Ok("Example dialog".into())
            }
            "add" => {
                self.open_search(ctx.content_rect().center(), pos2(300.0, 200.0), None);
                Ok("Choose a node".into())
            }
            "delete" => {
                let selected = self.graph.selected.clone();
                self.remove(&selected, &BTreeSet::new());
                Ok("Selection removed".into())
            }
            _ => Ok(id.into()),
        };
        self.status = result.unwrap_or_else(|e| e);
    }
    fn remove(&mut self, nodes: &BTreeSet<u64>, edges: &BTreeSet<u64>) {
        self.scene.nodes.retain(|n| !nodes.contains(&n.id));
        self.scene.edges.retain(|e| {
            !edges.contains(&e.id) && !nodes.contains(&e.from.node) && !nodes.contains(&e.to.node)
        });
        self.graph
            .selected
            .retain(|id| self.scene.nodes.iter().any(|n| n.id == *id));
    }
    fn pane(&mut self, id: &PaneId, ui: &mut egui::Ui) {
        let t = tokens(ui.ctx());
        match id.0.as_str() {
            "Graph 1" => {
                let response = GraphCanvas::new("gallery-graph", &self.scene, &mut self.graph)
                    .interactive(!self.search.is_open() && !self.dialog)
                    .show(ui, ui.max_rect());
                for event in response.events {
                    match event {
                        GraphEvent::NodesMoved(positions) => self.scene.apply_positions(&positions),
                        GraphEvent::ConnectionRequested { from, to } => {
                            self.scene.edges.retain(|edge| edge.to != to);
                            self.scene.edges.push(Edge::new(self.next_edge, from, to));
                            self.next_edge += 1;
                            self.status = "Connection added by the host application".into();
                        }
                        GraphEvent::ConnectionRejected { reason, .. } => self.status = reason,
                        GraphEvent::DisconnectRequested(id) => {
                            self.scene.edges.retain(|e| e.id != id)
                        }
                        GraphEvent::PortalToggled(id) => {
                            if let Some(edge) = self.scene.edges.iter_mut().find(|e| e.id == id) {
                                edge.portal = !edge.portal;
                            }
                        }
                        GraphEvent::DeleteRequested { nodes, edges } => self.remove(&nodes, &edges),
                        GraphEvent::SearchRequested {
                            screen,
                            canvas,
                            origin,
                        } => self.open_search(screen, canvas, origin),
                        GraphEvent::ContextRequested { screen, .. } => self.open_search(
                            screen,
                            self.graph.canvas_position(screen, ui.max_rect()),
                            None,
                        ),
                        _ => {}
                    }
                }
            }
            "Hierarchy" => {
                let mut root = TreeItem::new("graph", "Graph 1");
                root.children = self
                    .scene
                    .nodes
                    .iter()
                    .map(|node| {
                        let mut item = TreeItem::new(node.id.to_string(), &node.label)
                            .icon(Glyph::from_category(&node.icon), node.color);
                        item.color = Some(node.color);
                        item
                    })
                    .collect();
                self.tree.selected = self.graph.selected.iter().map(u64::to_string).collect();
                let response = TreeView::new("gallery-hierarchy", &[root], &mut self.tree).show(ui);
                for event in response.events {
                    if let TreeEvent::SelectionChanged { selected, .. } = event {
                        self.graph.selected =
                            selected.iter().filter_map(|id| id.parse().ok()).collect();
                    }
                }
            }
            "Properties" => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        paint_icon(
                            ui.painter(),
                            Rect::from_min_size(ui.cursor().min, Vec2::splat(22.0)),
                            Glyph::Adjust,
                            t.category_colors[2],
                        );
                        ui.add_space(30.0);
                        ui.label(
                            egui::RichText::new("Levels")
                                .font(t.font(FontRole::Title))
                                .color(t.bright),
                        );
                    });
                    ui.add_space(12.0);
                    for change in Inspector::new(&self.sections, &mut self.inspector).show(ui) {
                        for field in self.sections.iter_mut().flat_map(|s| &mut s.fields) {
                            if field.id == change.id {
                                field.value = change.value.clone();
                            }
                        }
                        self.status = format!("Property changed: {}", change.id);
                    }
                });
            }
            "Controls" => {
                ui.add_space(8.0);
                ui.label("Composed from public widgets");
                slider_row(
                    ui,
                    &mut self.amount,
                    SliderRowOptions::new("Amount", 0.0, 1.0).color(t.category_colors[0]),
                );
                if FlatButton::new("Search nodes")
                    .icon(Glyph::Search)
                    .show(ui)
                    .clicked()
                {
                    self.open_search(ui.max_rect().center(), pos2(300.0, 200.0), None);
                }
                if flat_button(ui, "Open dialog").clicked() {
                    self.dialog = true;
                }
                ui.separator();
                ui.label("Original vector glyphs");
                ui.horizontal_wrapped(|ui| {
                    for glyph in [
                        Glyph::Cube,
                        Glyph::Landscape,
                        Glyph::Adjust,
                        Glyph::Layers,
                        Glyph::Rain,
                        Glyph::Derive,
                        Glyph::Palette,
                        Glyph::Output,
                        Glyph::Route,
                        Glyph::Settings,
                    ] {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
                        paint_icon(ui.painter(), rect.shrink(3.0), glyph, t.text);
                    }
                });
            }
            "Stats" => {
                ui.label(format!("{} nodes", self.scene.nodes.len()));
                ui.label(format!("{} connections", self.scene.edges.len()));
                ui.label(format!("Zoom: {:.0}%", self.graph.zoom * 100.0));
                ui.label(format!("{} selected", self.graph.selected.len()));
            }
            "Layout" => {
                ui.label("Drag any tab to another panel. Drop at an edge to split, or in the center to create tabs.");
                for (label, command) in [
                    ("Save workspace", "save"),
                    ("Load workspace", "load"),
                    ("Gaea arrangement", "reset"),
                    ("Graph focused", "focus"),
                ] {
                    if flat_button(ui, label).clicked() {
                        self.commands.push(command.into());
                    }
                }
            }
            "About" => {
                ui.label("Gaea UI suite");
                ui.label("Original Rust widgets composed into an image workflow workbench. The host owns all node behavior.");
                if flat_button(ui, "Component levels…").clicked() {
                    self.dialog = true;
                }
            }
            "Preview" => self.preview(ui),
            _ => {
                ui.label(&id.0);
            }
        }
    }
    fn preview(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let t = tokens(ui.ctx());
        ui.painter()
            .rect_filled(rect, 3, Color32::from_rgb(5, 5, 5));
        let center = rect.center() + vec2(0.0, 15.0);
        let scale = rect.width().min(rect.height() * 1.9) * 0.35;
        let project = |x: f32, z: f32| {
            let h = (x * 5.1).sin() * (z * 4.3).cos() * 0.15 + ((x + z) * 11.0).sin() * 0.025;
            center + vec2((x - z) * 0.72, (x + z) * 0.24 - h) * scale
        };
        let mut mesh = egui::Mesh::default();
        for z in 0..48 {
            for x in 0..48 {
                let x = x as f32 / 24.0 - 1.0;
                let z = z as f32 / 24.0 - 1.0;
                let dx = 1.0 / 24.0;
                let pts = [
                    project(x, z),
                    project(x + dx, z),
                    project(x + dx, z + dx),
                    project(x, z + dx),
                ];
                let shade = (135.0 + ((x * 5.1).cos() * (z * 4.3).cos()) * 65.0) as u8;
                let color =
                    Color32::from_rgb(shade, shade.saturating_add(6), shade.saturating_add(10));
                let base = mesh.vertices.len() as u32;
                for pos in pts {
                    mesh.colored_vertex(pos, color);
                }
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.add_triangle(base, base + 2, base + 3);
            }
        }
        ui.painter().add(egui::Shape::mesh(mesh));
        ui.painter().text(
            rect.min + vec2(12.0, 12.0),
            egui::Align2::LEFT_TOP,
            "Host-rendered preview",
            t.font(FontRole::Label),
            t.muted,
        );
        let controls = Rect::from_min_size(rect.min + vec2(10.0, 32.0), vec2(260.0, 30.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(controls), |ui| {
            ui.horizontal(|ui| {
                if flat_button(ui, "Search").clicked() {
                    self.open_search(rect.center(), pos2(300.0, 200.0), None);
                }
                if flat_button(ui, "Dialog").clicked() {
                    self.dialog = true;
                }
            });
        });
    }
    fn show(&mut self, ui: &mut egui::Ui) {
        let mut workbench = std::mem::take(&mut self.workbench);
        let menus = Self::menus();
        let status = self.status.clone();
        let response = Workbench::new(&mut workbench)
            .menus(&menus)
            .status(&status)
            .show(ui, |id, ui| self.pane(id, ui));
        self.workbench = workbench;
        self.commands.extend(response.commands);
        for command in std::mem::take(&mut self.commands) {
            self.command(&command, ui.ctx());
        }
        if let Some(error) = response.dock.error {
            self.status = error;
        }
        let colors = tokens(ui.ctx()).category_colors;
        let items: Vec<_> = [
            ("source", "Image source", "Primitive", Glyph::Cube, 0),
            ("levels", "Levels", "Modify", Glyph::Adjust, 2),
            ("mask", "Mask", "Derive", Glyph::Derive, 5),
            ("export", "Export", "Output", Glyph::Output, 7),
        ]
        .into_iter()
        .map(|(id, label, detail, icon, color)| {
            let mut item = SearchItem::new(id, label);
            item.detail = detail.into();
            item.icon = Some(icon);
            item.color = Some(colors[color]);
            item
        })
        .collect();
        if let SearchAction::Selected(kind) = self.search.show(ui.ctx(), &items) {
            let item = items
                .iter()
                .find(|item| item.id == kind)
                .expect("selected gallery item");
            let mut node = Node::new(self.next_id, &item.label, self.add_at)
                .icon(&item.detail)
                .color(item.color.unwrap_or(colors[0]));
            if kind != "source" && kind != "mask" {
                node = node.input(Port::new("Image").kind("image"));
            }
            if kind != "export" {
                node = node.output(if kind == "mask" {
                    Port::new("Mask").kind("mask")
                } else {
                    Port::new("Image").kind("image")
                });
            }
            if let Some(origin) = self.origin.take() {
                let other = if origin.output {
                    node.inputs.first().map(|p| PortRef::input(node.id, &p.id))
                } else {
                    node.outputs
                        .first()
                        .map(|p| PortRef::output(node.id, &p.id))
                };
                if let Some(other) = other {
                    let (from, to) = if origin.output {
                        (origin, other)
                    } else {
                        (other, origin)
                    };
                    if self
                        .scene
                        .port(&from)
                        .or_else(|| node.outputs.first())
                        .map(|p| &p.kind)
                        == self
                            .scene
                            .port(&to)
                            .or_else(|| node.inputs.first())
                            .map(|p| &p.kind)
                    {
                        self.scene.edges.push(Edge::new(self.next_edge, from, to));
                        self.next_edge += 1;
                    }
                }
            }
            self.graph.selected = BTreeSet::from([self.next_id]);
            self.next_id += 1;
            self.scene.nodes.push(node);
        }
        ModalDialog::new("gallery-dialog","Compose your application").show(ui.ctx(),&mut self.dialog,|ui| {
            ui.label("Theme tokens and vector drawing form the foundation.");ui.add_space(8.0);
            ui.label("Graph, tree, search, sliders and dialogs work independently.");ui.add_space(8.0);
            ui.label("Workbench and inspector presets combine those widgets. Every panel and command belongs to your application.");ui.add_space(16.0);
            if flat_button(ui,"Continue").clicked(){ui.close();}
        });
    }
}
impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.show(ui);
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let value = |key: &str| {
        args.iter()
            .position(|a| a == key)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    if let Some(path) = value("--snapshot") {
        let scale: f32 = value("--scale")
            .map(|s| s.parse())
            .transpose()?
            .unwrap_or(1.0);
        if !scale.is_finite() || !(0.5..=4.0).contains(&scale) {
            return Err("Scale must be 0.5–4".into());
        }
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(1600.0, 1000.0))
            .with_pixels_per_point(scale)
            .with_max_steps(64)
            .wgpu()
            .build_eframe(|cc| Gallery::new(&cc.egui_ctx));
        harness.run_steps(4);
        if args.iter().any(|s| s == "--popup") {
            harness
                .state_mut()
                .open_search(pos2(650.0, 600.0), pos2(300.0, 200.0), None);
        }
        harness.state_mut().dialog = args.iter().any(|s| s == "--dialog");
        harness.run_steps(4);
        harness.render()?.save(&path)?;
        println!("Saved {path}");
        return Ok(());
    }
    eframe::run_native(
        "Gaea UI — component gallery",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1600.0, 1000.0])
                .with_min_inner_size([900.0, 650.0]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Gallery::new(&cc.egui_ctx)))),
    )?;
    Ok(())
}
