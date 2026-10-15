use egui::{Event, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::Harness;
use gaea_ui::{
    graph::{GraphResponse, NodeGeometry},
    layout::{DockEvent, DockResponse},
    prelude::*,
    tree::{TreeItem, TreeState, TreeView, TreeViewResponse},
};
use std::collections::BTreeSet;

fn drag<T>(h: &mut Harness<'_, T>, from: Pos2, to: Pos2) {
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    for step in 1..=8 {
        h.event(Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        ));
        h.step();
    }
    h.event(Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(2);
}
fn click<T>(h: &mut Harness<'_, T>, at: Pos2, modifiers: Modifiers) {
    h.event(Event::ModifiersChanged(modifiers));
    h.event(Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        });
        h.step();
    }
    h.event(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
}
struct GraphHost {
    scene: GraphScene,
    view: GraphState,
    nodes: Vec<NodeGeometry>,
    events: Vec<GraphEvent>,
    custom_validator: bool,
}
fn graph_host() -> Harness<'static, GraphHost> {
    let scene = GraphScene {
        nodes: vec![
            Node::new(1, "Audio source", pos2(40.0, 60.0))
                .output(Port::new("signal").kind("audio")),
            Node::new(2, "Image sink", pos2(440.0, 160.0)).input(Port::new("pixels").kind("image")),
        ],
        ..Default::default()
    };
    let mut h = Harness::builder()
        .with_size(vec2(900.0, 600.0))
        .build_ui_state(
            |ui, state: &mut GraphHost| {
                let validate = |_: &PortRef, _: &PortRef| Ok(());
                let mut canvas = GraphCanvas::new("host-graph", &state.scene, &mut state.view);
                if state.custom_validator {
                    canvas = canvas.validate_connection(&validate);
                }
                let GraphResponse {
                    nodes,
                    events,
                    error,
                    ..
                } = canvas.show(ui, ui.max_rect());
                assert!(error.is_none(), "{error:?}");
                state.nodes = nodes;
                state.events.extend(events);
            },
            GraphHost {
                scene,
                view: GraphState::default(),
                nodes: vec![],
                events: vec![],
                custom_validator: false,
            },
        );
    h.run_steps(3);
    h
}
#[test]
fn typed_connections_are_requests_and_the_host_can_override_validation() {
    let mut h = graph_host();
    let from = h.state().nodes[0].ports[0].center;
    let to = h.state().nodes[1].ports[0].center;
    drag(&mut h, from, to);
    assert!(
        h.state()
            .events
            .iter()
            .any(|e| matches!(e, GraphEvent::ConnectionRejected { .. }))
    );
    assert!(h.state().scene.edges.is_empty());
    h.state_mut().events.clear();
    h.state_mut().custom_validator = true;
    drag(&mut h, from, to);
    assert!(
        h.state().events.iter().any(
            |e| matches!(e,GraphEvent::ConnectionRequested{from,to}if from.node==1&&to.node==2)
        )
    );
    assert!(
        h.state().scene.edges.is_empty(),
        "Canvas must leave host data unchanged"
    );
}
#[test]
fn dragging_emits_canvas_positions_without_mutating_the_scene() {
    let mut h = graph_host();
    let start = h.state().nodes[0].rect.center();
    let original = h.state().scene.nodes[0].position;
    drag(&mut h, start, start + vec2(100.0, 50.0));
    let positions = h
        .state()
        .events
        .iter()
        .find_map(|e| {
            if let GraphEvent::NodesMoved(p) = e {
                Some(p)
            } else {
                None
            }
        })
        .expect("move request");
    assert_eq!(positions[0], (1, original + vec2(100.0, 50.0)));
    assert_eq!(h.state().scene.nodes[0].position, original);
    let positions = positions.clone();
    h.state_mut().scene.apply_positions(&positions);
    h.run_steps(2);
    assert_eq!(
        h.state().scene.nodes[0].position,
        original + vec2(100.0, 50.0)
    );
}
#[test]
fn layout_operations_preserve_all_panes_and_roundtrip_with_active_tabs() {
    for side in [
        DockSide::Left,
        DockSide::Right,
        DockSide::Above,
        DockSide::Below,
        DockSide::Tab,
    ] {
        let mut layout = DockLayout::new(DockNode::horizontal(
            0.7,
            DockNode::tabs(["Graph", "Preview"]),
            DockNode::tabs(["Inspector", "Tree"]),
        ));
        let before: BTreeSet<_> = layout.pane_ids().into_iter().collect();
        layout.dock("Tree", "Graph", side).unwrap();
        layout.validate().unwrap();
        assert_eq!(
            layout.pane_ids().into_iter().collect::<BTreeSet<_>>(),
            before
        );
        assert!(layout.activate("Preview"));
        layout
            .float("Inspector", pos2(50.0, 60.0), vec2(240.0, 360.0))
            .unwrap();
        let encoded = serde_json::to_vec(&layout).unwrap();
        let decoded: DockLayout = serde_json::from_slice(&encoded).unwrap();
        decoded.validate().unwrap();
        assert_eq!(decoded.pane_ids(), layout.pane_ids());
        assert_eq!(decoded.floating, layout.floating);
        let original = serde_json::to_value(&layout).unwrap();
        assert!(layout.dock("Tree", "missing", DockSide::Tab).is_err());
        assert_eq!(serde_json::to_value(&layout).unwrap(), original);
        layout.close("Inspector");
        layout.add("Inspector", "Tree", DockSide::Tab).unwrap();
        assert_eq!(
            layout.pane_ids().into_iter().collect::<BTreeSet<_>>(),
            before
        );
    }
}
struct DockHost {
    layout: DockLayout,
    response: DockResponse,
    events: Vec<DockEvent>,
}
fn dock_host() -> Harness<'static, DockHost> {
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 700.0))
        .build_ui_state(
            |ui, state: &mut DockHost| {
                Theme::default().apply(ui.ctx());
                state.response = state.layout.show(ui, ui.max_rect(), |id, ui| {
                    ui.label(&id.0);
                });
                assert!(state.response.error.is_none());
                state.events.extend(state.response.events.clone());
            },
            DockHost {
                layout: DockLayout::new(DockNode::horizontal(
                    0.6,
                    DockNode::tabs(["Graph"]),
                    DockNode::tabs(["Inspector", "Tree"]),
                )),
                response: DockResponse::default(),
                events: vec![],
            },
        );
    h.run_steps(3);
    h
}
#[test]
fn actual_tab_drag_moves_a_panel_into_another_group() {
    let mut h = dock_host();
    let from = h.state().response.tabs[&"Inspector".into()].center();
    let to = h.state().response.panes[&"Graph".into()].center();
    drag(&mut h, from, to);
    assert!(h.state().events.iter().any(|e|matches!(e,DockEvent::Moved{pane,target,side:DockSide::Tab}if pane.0=="Inspector"&&target.0=="Graph")),"{:?}",h.state().events);
    assert_eq!(h.state().layout.pane_ids().len(), 3);
    h.state().layout.validate().unwrap();
}
#[test]
fn actual_splitter_drag_resizes_the_layout() {
    let mut h = dock_host();
    let graph = h.state().response.panes[&"Graph".into()];
    let from = pos2(graph.right() + 2.0, 300.0);
    drag(&mut h, from, from + vec2(-130.0, 0.0));
    assert!(h.state().events.contains(&DockEvent::Resized));
    let DockNode::Split { ratio, .. } = h.state().layout.root else {
        panic!("split layout")
    };
    assert!(ratio < 0.5, "{ratio}");
}
#[test]
fn malformed_layouts_are_rejected_by_validation() {
    let layout = DockLayout::new(DockNode::tabs(["Graph", "Graph"]));
    assert!(layout.validate().is_err());
    let layout = DockLayout::new(DockNode::horizontal(
        f32::NAN,
        DockNode::pane("Graph"),
        DockNode::pane("Preview"),
    ));
    assert!(layout.validate().is_err());
}
struct TreeHost {
    items: Vec<TreeItem>,
    state: TreeState,
    response: TreeViewResponse,
}
#[test]
fn tree_expansion_and_range_selection_use_caller_ids() {
    let mut h = Harness::builder()
        .with_size(vec2(400.0, 500.0))
        .build_ui_state(
            |ui, state: &mut TreeHost| {
                Theme::default().apply(ui.ctx());
                state.response =
                    TreeView::new("library-tree", &state.items, &mut state.state).show(ui);
            },
            TreeHost {
                items: vec![
                    TreeItem::new("root", "Graph 1")
                        .child(TreeItem::new("a", "Source"))
                        .child(TreeItem::new("b", "Modify"))
                        .child(TreeItem::new("c", "Output")),
                ],
                state: TreeState::default(),
                response: TreeViewResponse::default(),
            },
        );
    h.run_steps(3);
    assert_eq!(h.state().response.rows.len(), 1);
    let root = h.state().response.rows["root"];
    click(
        &mut h,
        pos2(root.left() + 12.0, root.center().y),
        Modifiers::NONE,
    );
    assert_eq!(h.state().response.rows.len(), 4);
    let a = h.state().response.rows["a"].center();
    click(&mut h, a, Modifiers::NONE);
    let c = h.state().response.rows["c"].center();
    click(
        &mut h,
        c,
        Modifiers {
            shift: true,
            ..Modifiers::NONE
        },
    );
    assert_eq!(
        h.state().state.selected,
        BTreeSet::from(["a".into(), "b".into(), "c".into()])
    );
}
#[test]
fn graph_metrics_can_be_customized_without_changing_the_widget() {
    let mut theme = Theme::default();
    theme.tokens.node.width = 300.0;
    theme.tokens.node.min_height = 100.0;
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 400.0))
        .build_ui_state(
            move |ui, size: &mut egui::Vec2| {
                theme.apply(ui.ctx());
                let scene = GraphScene {
                    nodes: vec![Node::new(1, "Custom", pos2(20.0, 20.0))],
                    ..Default::default()
                };
                let mut state = GraphState::default();
                let response =
                    GraphCanvas::new("custom", &scene, &mut state).show(ui, ui.max_rect());
                *size = response.nodes[0].rect.size();
            },
            egui::Vec2::ZERO,
        );
    h.run_steps(2);
    assert_eq!(*h.state(), vec2(300.0, 100.0));
}

#[test]
fn removing_an_earlier_tab_preserves_the_active_pane() {
    let mut layout = DockLayout::new(DockNode::tabs(["First", "Selected", "Last"]));
    assert!(layout.activate("Selected"));
    layout.close("First");
    let DockNode::Tabs { panes, active, .. } = &layout.root else {
        panic!("tab group")
    };
    assert_eq!(panes[*active].0, "Selected");
    layout.add("New", "Selected", DockSide::Tab).unwrap();
    layout.validate().unwrap();
}
#[test]
fn note_drag_returns_the_full_gesture_displacement() {
    let mut h = graph_host();
    h.state_mut().scene.notes.push(gaea_ui::graph::Note {
        id: 7,
        text: "A note".into(),
        position: pos2(100.0, 330.0),
        size: vec2(160.0, 80.0),
        color: egui::Color32::YELLOW,
    });
    h.run_steps(3);
    // Harness margins add 8 points to the graph's screen origin.
    let origin = h.state().nodes[0].rect.min - h.state().scene.nodes[0].position.to_vec2();
    let from = origin + vec2(180.0, 370.0);
    drag(&mut h, from, from + vec2(80.0, 40.0));
    assert!(h.state().events.iter().any(|event|matches!(event,GraphEvent::NoteMoved{id:7,position}if *position==pos2(180.0,370.0))),"{:?}",h.state().events);
    assert_eq!(h.state().scene.notes[0].position, pos2(100.0, 330.0));
}
#[test]
fn modal_escape_updates_host_owned_open_state() {
    let mut h = Harness::builder()
        .with_size(vec2(800.0, 600.0))
        .build_ui_state(
            |ui, open: &mut bool| {
                Theme::default().apply(ui.ctx());
                gaea_ui::widgets::ModalDialog::new("test-modal", "Dialog").show(
                    ui.ctx(),
                    open,
                    |ui| {
                        ui.label("Host content");
                    },
                );
            },
            true,
        );
    h.run_steps(3);
    h.event(Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(2);
    assert!(!h.state());
}

#[test]
fn bottom_tabs_keep_the_content_above_the_strip() {
    let mut h = dock_host();
    h.state_mut().layout =
        DockLayout::new(DockNode::tabs_bottom(["Terrain", "Build", "Stats", "Vars"]));
    h.run_steps(2);
    let body = h.state().response.panes[&"Terrain".into()];
    let tab = h.state().response.tabs[&"Terrain".into()];
    assert_eq!(body.bottom(), tab.top());
    assert!(body.top() < tab.top());
    let encoded = serde_json::to_string(&h.state().layout).unwrap();
    let restored: DockLayout = serde_json::from_str(&encoded).unwrap();
    assert!(matches!(
        restored.root,
        DockNode::Tabs {
            placement: TabPlacement::Bottom,
            ..
        }
    ));
}

#[test]
fn restored_floating_bounds_override_egui_window_memory() {
    let mut h = dock_host();
    h.state_mut()
        .layout
        .float("Inspector", pos2(120.0, 100.0), vec2(250.0, 350.0))
        .unwrap();
    h.run_steps(4);
    let saved = serde_json::to_vec(&h.state().layout).unwrap();
    let original = h.state().layout.floating[0].clone();
    h.state_mut().layout.floating[0].position = pos2(430.0, 220.0);
    h.run_steps(3);
    assert!(
        h.state().layout.floating[0]
            .position
            .distance(original.position)
            > 100.0,
        "moved {:?}, original {:?}",
        h.state().layout.floating[0],
        original
    );
    h.state_mut().layout = serde_json::from_slice(&saved).unwrap();
    h.run_steps(4);
    let restored = &h.state().layout.floating[0];
    assert!(
        restored.position.distance(original.position) < 1.0,
        "{restored:?} vs {original:?}"
    );
    assert!(
        (restored.size - original.size).length() < 1.0,
        "{restored:?} vs {original:?}"
    );
}
