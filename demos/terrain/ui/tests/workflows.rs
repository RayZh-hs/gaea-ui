use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::Harness;
use gaea_terrain_demo::GaeaApp;
use serde_json::{Value, json};

fn harness() -> Harness<'static, GaeaApp> {
    let mut h = Harness::builder()
        .with_size(vec2(1600.0, 1000.0))
        .build_eframe(|cc| {
            GaeaApp::setup(&cc.egui_ctx);
            GaeaApp::new()
        });
    h.run_steps(3);
    h
}
fn command(h: &mut Harness<'_, GaeaApp>, name: &str, params: Value) -> Value {
    let value = h
        .state_mut()
        .dispatch(name, params)
        .expect("valid test command");
    h.run_steps(2);
    value
}
fn key(h: &mut Harness<'_, GaeaApp>, key: Key) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
}
fn port(h: &Harness<'_, GaeaApp>, id: u64, output: bool, name: &str) -> Pos2 {
    let state = h.state().inspect();
    let node = state["graph"]["nodes"]
        .as_array()
        .expect("node array")
        .iter()
        .find(|n| n["id"] == id)
        .expect("visible test node");
    let p = node[if output { "outputs" } else { "inputs" }]
        .as_array()
        .expect("ports")
        .iter()
        .find(|p| p["name"] == name)
        .expect("test port");
    pos2(
        p["center"][0].as_f64().expect("x") as f32,
        p["center"][1].as_f64().expect("y") as f32,
    )
}
fn wire(h: &mut Harness<'_, GaeaApp>, from: Pos2, to: Pos2) {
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
#[test]
fn rendered_node_dimensions_follow_recovered_template_variants() {
    let tokens: Value = serde_json::from_str(include_str!(
        "../../../../docs/research/gaea-visual-tokens.json"
    ))
    .expect("measured tokens");
    let mut h = harness();
    command(&mut h, "ui.set", json!({"zoom":1.0}));
    for (style, w, height) in [
        (
            "standard",
            tokens["node"]["standard_width"].as_f64().unwrap(),
            tokens["node"]["standard_min_height"].as_f64().unwrap(),
        ),
        ("compact", 170.0, 64.0),
        ("small", 64.0, 64.0),
    ] {
        command(&mut h, "ui.set", json!({"node_style":style}));
        let s = h.state().inspect();
        let rect = &s["graph"]["nodes"][0]["rect"];
        assert!(
            (rect["width"].as_f64().unwrap() - w).abs() < 0.01,
            "{style}: {rect}"
        );
        assert!(
            (rect["height"].as_f64().unwrap() - height).abs() < 0.01,
            "{style}: {rect}"
        );
    }
}
#[test]
fn real_pointer_wiring_connects_ports_and_rejects_a_cycle() {
    let mut h = harness();
    let source = h.state().session.project.nodes[0].id;
    let target = command(
        &mut h,
        "node.add",
        json!({"kind":"Erosion2","x":500.0,"y":200.0}),
    )["id"]
        .as_u64()
        .unwrap();
    command(&mut h, "ui.frame", json!({}));
    let a = port(&h, source, true, "Out");
    let b = port(&h, target, false, "In");
    wire(&mut h, a, b);
    assert_eq!(
        h.state().session.project.edges.len(),
        1,
        "{}",
        h.state().inspect()
    );
    let a = port(&h, target, true, "Out");
    let b = port(&h, source, false, "In");
    wire(&mut h, a, b);
    assert_eq!(h.state().session.project.edges.len(), 1);
    assert!(
        h.state().inspect()["status"]
            .as_str()
            .unwrap()
            .contains("cycle")
    );
    command(&mut h, "edit.undo", json!({}));
    assert!(h.state().session.project.edges.is_empty());
    command(&mut h, "edit.redo", json!({}));
    assert_eq!(h.state().session.project.edges.len(), 1);
}
#[test]
fn keyboard_search_adds_a_node_at_the_graph_and_updates_the_inspector() {
    let mut h = harness();
    let s = h.state().inspect();
    let graph = &s["layout"]["graph_canvas"];
    let cursor = pos2(
        graph["x"].as_f64().unwrap() as f32 + 150.0,
        graph["y"].as_f64().unwrap() as f32 + 40.0,
    );
    h.event(Event::PointerMoved(cursor));
    h.step();
    key(&mut h, Key::Tab);
    assert!(h.state().inspect()["search"].is_object());
    h.event(Event::Text("Terrace".into()));
    h.run_steps(2);
    key(&mut h, Key::Enter);
    assert!(
        h.state()
            .session
            .project
            .nodes
            .iter()
            .any(|n| n.kind == "Terrace")
    );
    assert!(h.state().inspect()["search"].is_null());
    let s = h.state().inspect();
    let selected = s["selected"][0].as_u64().unwrap();
    assert_eq!(
        h.state()
            .session
            .project
            .nodes
            .iter()
            .find(|n| n.id == selected)
            .unwrap()
            .kind,
        "Terrace"
    );
}
#[test]
fn locked_preview_follows_upstream_changes_and_survives_layout_edits() {
    let mut h = harness();
    command(&mut h, "project.demo", json!({}));
    let source = h
        .state()
        .session
        .project
        .nodes
        .iter()
        .find(|n| n.kind == "Mountain")
        .unwrap()
        .id;
    let target = h
        .state()
        .session
        .project
        .nodes
        .iter()
        .find(|n| n.kind == "Erosion2")
        .unwrap()
        .id;
    command(&mut h, "preview.lock", json!({"id":target}));
    command(&mut h, "ui.select", json!({"id":source}));
    command(
        &mut h,
        "node.set_param",
        json!({"id":source,"key":"seed","value":99.0}),
    );
    let s = h.state().inspect();
    assert_eq!(s["preview_node"], target);
    assert!(s["error"].is_null());
    command(&mut h, "node.move", json!({"id":source,"x":123.0,"y":77.0}));
    assert_eq!(h.state().inspect()["preview_node"], target);
}
