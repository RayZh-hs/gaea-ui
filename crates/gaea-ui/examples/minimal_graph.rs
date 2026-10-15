//! A complete node editor with no terrain engine or application framework in the library.
use gaea_ui::{egui, prelude::*};

struct Editor {
    scene: GraphScene,
    view: GraphState,
    next_edge: u64,
}
impl Editor {
    fn new(ctx: &egui::Context) -> Self {
        Theme::default().apply(ctx);
        Self {
            scene: GraphScene {
                nodes: vec![
                    Node::new(1, "Image source", egui::pos2(60.0, 120.0))
                        .output(Port::new("Image").kind("image")),
                    Node::new(2, "Your processor", egui::pos2(400.0, 200.0))
                        .input(Port::new("Image").kind("image"))
                        .output(Port::new("Result").kind("image")),
                ],
                ..Default::default()
            },
            view: GraphState::default(),
            next_edge: 1,
        }
    }
}
impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let response =
            GraphCanvas::new("my-graph", &self.scene, &mut self.view).show(ui, ui.max_rect());
        for event in response.events {
            match event {
                GraphEvent::NodesMoved(positions) => self.scene.apply_positions(&positions),
                GraphEvent::ConnectionRequested { from, to } => {
                    // The host owns domain validation, undo, execution and persistence.
                    self.scene.edges.retain(|edge| edge.to != to);
                    self.scene.edges.push(Edge::new(self.next_edge, from, to));
                    self.next_edge += 1;
                }
                GraphEvent::DisconnectRequested(id) => {
                    self.scene.edges.retain(|edge| edge.id != id);
                }
                GraphEvent::DeleteRequested { nodes, edges } => {
                    self.scene.nodes.retain(|node| !nodes.contains(&node.id));
                    self.scene.edges.retain(|edge| {
                        !edges.contains(&edge.id)
                            && !nodes.contains(&edge.from.node)
                            && !nodes.contains(&edge.to.node)
                    });
                }
                _ => {}
            }
        }
    }
}
fn main() -> eframe::Result {
    eframe::run_native(
        "Minimal node editor",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(Editor::new(&cc.egui_ctx)))),
    )
}
