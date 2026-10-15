use gaea_terrain_core::*;
use serde_json::{json, Value};

fn run(session: &mut Session, command: &str, params: Value) -> Value {
    session
        .execute(command, params)
        .unwrap_or_else(|e| panic!("{command}: {e}"))
}
fn add(session: &mut Session, kind: &str) -> u64 {
    run(session, "node.add", json!({"kind":kind}))["id"]
        .as_u64()
        .expect("node ID")
}
fn connect(session: &mut Session, from: u64, to: u64) -> u64 {
    run(session, "graph.connect", json!({"from":from,"to":to}))["id"]
        .as_u64()
        .expect("edge ID")
}
fn small_demo() -> Session {
    let mut session = Session::new();
    run(&mut session, "project.demo", json!({}));
    run(&mut session, "project.settings", json!({"resolution":32}));
    session
}

#[test]
fn json_project_roundtrip_and_perlin_defaults() {
    let mut session = Session::new();
    Session::validate(&session.project).expect("default is valid");
    assert_eq!(session.project.nodes.len(), 1);
    assert_eq!(session.project.nodes[0].kind, "Perlin");
    assert_eq!(session.project.nodes[0].params["scale"], 0.5);
    assert_eq!(session.project.nodes[0].params["octaves"], 10.0);
    let saved = run(&mut session, "project.save", json!({}));
    let serialized = serde_json::to_string(&saved).unwrap();
    let mut other = Session::new();
    run(&mut other, "project.open", json!({"json":serialized}));
    assert_eq!(session.project, other.project);
}

#[test]
fn project_format_is_versioned_and_future_versions_are_rejected() {
    let mut session = Session::new();
    assert_eq!(session.project.format, "gaea-node-system");
    assert_eq!(session.project.version, 1);
    let original = session.project.clone();
    let mut future = serde_json::to_value(&original).unwrap();
    future["version"] = json!(2);
    assert!(session
        .execute("project.open", json!({"project":future}))
        .unwrap_err()
        .contains("Unsupported"));
    assert_eq!(session.project, original);
    let mut legacy = serde_json::to_value(&original).unwrap();
    legacy.as_object_mut().unwrap().remove("format");
    legacy.as_object_mut().unwrap().remove("version");
    run(&mut session, "project.open", json!({"project":legacy}));
    assert_eq!(session.project, original);
}

#[test]
fn malformed_command_arguments_are_errors_without_state_changes() {
    let mut session = Session::new();
    let original = session.project.clone();
    for (name, params) in [
        ("node.move", json!({"id":-1,"x":0,"y":0})),
        (
            "node.set_param",
            json!({"id":2,"key":"octaves","value":1.5}),
        ),
        ("node.duplicate", json!({"id":"2"})),
        ("node.add", json!({"kind":"unknown"})),
        ("node.add", json!(["Perlin"])),
        ("graph.connect", json!({"from":2,"to":999})),
        ("graph.disconnect", json!({"id":0})),
        ("group.create", json!({"nodes":[]})),
        ("edit.paste", json!({})),
        ("note.set", json!({"id":0})),
        ("modifier.add", json!({"id":2,"kind":"unknown"})),
        ("modifier.remove", json!({"id":2,"index":u64::MAX})),
        ("tab.move", json!({"id":2,"tab":0})),
        ("preview.lock", json!({"id":999})),
        ("unknown.command", json!({})),
    ] {
        assert!(session.execute(name, params).is_err(), "{name}");
        assert_eq!(session.project, original, "{name}");
    }
    assert!(!session.can_undo());
}

#[test]
fn perlin_warp_transform_and_optional_modulation_are_functional() {
    let mut session = Session::new();
    run(&mut session, "project.settings", json!({"resolution":16}));
    let baseline = TerrainEngine::new()
        .evaluate(&session.project, 2, "Out")
        .unwrap()
        .field;
    for (key, value) in [
        ("warp_type", 0.0),
        ("warp_frequency", 0.2),
        ("warp_amplitude", 0.2),
        ("warp_octaves", 1.0),
        ("scale_x", 0.7),
        ("scale_y", 1.7),
        ("offset_x", 0.3),
        ("offset_y", 0.8),
    ] {
        let original = session.project.clone();
        run(
            &mut session,
            "node.set_param",
            json!({"id":2,"key":key,"value":value}),
        );
        let changed = TerrainEngine::new()
            .evaluate(&session.project, 2, "Out")
            .unwrap()
            .field;
        assert_ne!(changed, baseline, "{key} must affect the result");
        session.project = original;
    }
    let constant = add(&mut session, "Constant");
    run(
        &mut session,
        "node.set_param",
        json!({"id":constant,"key":"height","value":0}),
    );
    connect(&mut session, constant, 2);
    assert!(TerrainEngine::new()
        .evaluate(&session.project, 2, "Out")
        .unwrap()
        .field
        .data
        .iter()
        .all(|v| *v == 0.0));
}

#[test]
fn rejected_commands_and_invalid_imports_are_atomic() {
    let mut session = Session::new();
    let original = session.project.clone();
    assert!(session
        .execute("node.set_param", json!({"id":2,"key":"gain","value":5}))
        .is_err());
    assert!(session
        .execute("node.move", json!({"id":2,"x":1e50,"y":0}))
        .is_err());
    assert!(session.execute("node.bypass", json!({"id":2})).is_err());
    assert!(session
        .execute("project.settings", json!({"resolution":usize::MAX}))
        .is_err());
    assert!(session
        .execute("project.open", json!({"project":{"name":"missing fields"}}))
        .is_err());
    assert_eq!(original, session.project);
    assert!(!session.can_undo());
}

#[test]
fn graph_rejects_cycles_cardinality_and_color_conversion() {
    let mut session = Session::new();
    let a = add(&mut session, "Chokepoint");
    let b = add(&mut session, "Chokepoint");
    connect(&mut session, a, b);
    let previous = session.project.clone();
    assert!(session
        .execute("graph.connect", json!({"from":b,"to":a}))
        .unwrap_err()
        .contains("cycle"));
    assert_eq!(previous, session.project);
    connect(&mut session, 2, a);
    let previous = session.project.clone();
    assert!(session
        .execute("graph.connect", json!({"from":2,"to":a}))
        .unwrap_err()
        .contains("already"));
    assert_eq!(previous, session.project);
    let color = add(&mut session, "SatMap");
    let out = add(&mut session, "Output");
    assert!(session
        .execute("graph.connect", json!({"from":color,"to":out}))
        .unwrap_err()
        .contains("color"));
    assert!(session
        .execute(
            "graph.connect",
            json!({"from":2,"to":out,"from_port":"missing"})
        )
        .is_err());
}

#[test]
fn undo_redo_branches_and_ignores_copy() {
    let mut session = Session::new();
    let original = session.project.clone();
    run(&mut session, "node.move", json!({"id":2,"x":90,"y":70}));
    let moved = session.project.clone();
    run(&mut session, "edit.copy", json!({"ids":[2]}));
    run(&mut session, "edit.undo", json!({}));
    assert_eq!(session.project, original);
    run(&mut session, "edit.redo", json!({}));
    assert_eq!(session.project, moved);
    run(&mut session, "edit.undo", json!({}));
    run(&mut session, "node.rename", json!({"id":2,"name":"Noise"}));
    assert!(!session.can_redo());
}

#[test]
fn copy_paste_remaps_nodes_and_internal_edges() {
    let mut session = small_demo();
    run(&mut session, "edit.copy", json!({"ids":[2,3]}));
    let pasted = run(&mut session, "edit.paste", json!({"x":800,"y":900}));
    let ids = pasted["ids"].as_array().unwrap();
    let a = ids[0].as_u64().unwrap();
    let b = ids[1].as_u64().unwrap();
    assert_ne!(a, 2);
    assert_ne!(b, 3);
    assert_eq!(session.project.nodes.len(), 4);
    assert!(session
        .project
        .edges
        .iter()
        .any(|e| e.from == a && e.to == b));
    assert!(!session
        .project
        .edges
        .iter()
        .any(|e| e.from == 2 && e.to == b));
    run(&mut session, "edit.undo", json!({}));
    assert_eq!(session.project.nodes.len(), 2);
}

#[test]
fn remove_cleans_preview_edges_groups_and_cut_preserves_clipboard() {
    let mut session = small_demo();
    run(
        &mut session,
        "group.create",
        json!({"nodes":[2,3],"name":"Massif"}),
    );
    run(&mut session, "edit.cut", json!({"ids":[2,3]}));
    assert!(session.project.nodes.is_empty());
    assert!(session.project.edges.is_empty());
    assert!(session.project.groups.is_empty());
    assert!(session.project.preview.is_none());
    run(&mut session, "edit.undo", json!({}));
    assert_eq!(session.project.groups.len(), 1);
    run(&mut session, "edit.paste", json!({}));
    assert_eq!(session.project.nodes.len(), 4);
}

#[test]
fn tabs_portals_notes_and_modifiers_are_undoable() {
    let mut session = small_demo();
    let tab = run(&mut session, "tab.add", json!({"name":"Detail"}))["id"]
        .as_u64()
        .unwrap();
    run(&mut session, "tab.move", json!({"id":3,"tab":tab}));
    assert!(session.project.edges[0].portal);
    let edge = session.project.edges[0].id;
    assert!(session
        .execute("portal.toggle", json!({"id":edge,"value":false}))
        .is_err());
    let note = run(
        &mut session,
        "note.add",
        json!({"text":"Rock control","tab":tab}),
    )["id"]
        .as_u64()
        .unwrap();
    run(
        &mut session,
        "note.set",
        json!({"id":note,"text":"","x":420,"y":220}),
    );
    assert_eq!(session.project.notes[0].x, 420.0);
    run(&mut session, "note.remove", json!({"id":note}));
    assert!(session.project.notes.is_empty());
    run(
        &mut session,
        "modifier.add",
        json!({"id":3,"kind":"Blur","value":2}),
    );
    run(
        &mut session,
        "modifier.set",
        json!({"id":3,"index":0,"enabled":false}),
    );
    assert!(!session.project.nodes[1].modifiers[0].enabled);
    run(&mut session, "modifier.remove", json!({"id":3,"index":0}));
    assert!(session.project.nodes[1].modifiers.is_empty());
    run(&mut session, "edit.undo", json!({}));
    assert_eq!(session.project.nodes[1].modifiers.len(), 1);
}

#[test]
fn selectors_are_scalar_inputs_but_generators_cannot_be_bypassed() {
    let mut session = Session::new();
    let mask = add(&mut session, "Height");
    let warp = add(&mut session, "Warp");
    connect(&mut session, 2, mask);
    connect(&mut session, 2, warp);
    run(
        &mut session,
        "graph.connect",
        json!({"from":mask,"to":warp,"to_port":"Mask"}),
    );
    Session::validate(&session.project).unwrap();
    assert!(session.execute("node.bypass", json!({"id":2})).is_err());
}

#[test]
fn cache_ignores_layout_and_invalidates_semantic_changes() {
    let mut session = small_demo();
    let mut engine = TerrainEngine::new();
    let first = engine.evaluate(&session.project, 3, "Out").unwrap();
    assert_eq!(first.cache_hits, 0);
    let second = engine.evaluate(&session.project, 3, "Out").unwrap();
    assert_eq!(second.cache_hits, 2);
    assert_eq!(first.field, second.field);
    run(&mut session, "node.move", json!({"id":2,"x":1000,"y":1000}));
    assert_eq!(
        engine
            .evaluate(&session.project, 3, "Out")
            .unwrap()
            .cache_hits,
        2
    );
    run(
        &mut session,
        "node.set_param",
        json!({"id":3,"key":"strength","value":0.8}),
    );
    assert_eq!(
        engine
            .evaluate(&session.project, 3, "Out")
            .unwrap()
            .cache_hits,
        1
    );
    run(
        &mut session,
        "node.set_param",
        json!({"id":2,"key":"seed","value":99}),
    );
    let changed = engine.evaluate(&session.project, 3, "Out").unwrap();
    assert_eq!(changed.cache_hits, 0);
    assert_ne!(first.field, changed.field);
}

#[test]
fn erosion_is_deterministic_and_approximately_conserves_material() {
    let session = small_demo();
    let mut engine = TerrainEngine::new();
    let input = engine.evaluate(&session.project, 2, "Out").unwrap().field;
    let out = engine.evaluate(&session.project, 3, "Out").unwrap().field;
    let wear = engine.evaluate(&session.project, 3, "Wear").unwrap().field;
    let deposits = engine
        .evaluate(&session.project, 3, "Deposits")
        .unwrap()
        .field;
    assert_eq!(
        out,
        TerrainEngine::new()
            .evaluate(&session.project, 3, "Out")
            .unwrap()
            .field
    );
    let total = |f: &Heightfield| f.data.iter().map(|v| *v as f64).sum::<f64>();
    assert!((total(&input) - total(&out)).abs() < 0.001);
    assert!((total(&wear) - total(&deposits)).abs() < 0.001);
    assert!(total(&wear) > 0.0);
    assert_ne!(input, out);
    assert!(out.data.iter().all(|v| v.is_finite()));
}

#[test]
fn zero_strength_and_bypass_are_identity_outputs() {
    let mut session = small_demo();
    let mut engine = TerrainEngine::new();
    run(
        &mut session,
        "node.set_param",
        json!({"id":3,"key":"strength","value":0}),
    );
    let input = engine.evaluate(&session.project, 2, "Out").unwrap().field;
    assert_eq!(
        input,
        engine.evaluate(&session.project, 3, "Out").unwrap().field
    );
    run(&mut session, "node.bypass", json!({"id":3,"value":true}));
    assert_eq!(
        input,
        engine.evaluate(&session.project, 3, "Out").unwrap().field
    );
    assert!(engine
        .evaluate(&session.project, 3, "Wear")
        .unwrap()
        .field
        .data
        .iter()
        .all(|v| *v == 0.0));
}

#[test]
fn missing_inputs_unknown_ports_and_color_output_fail_clearly() {
    let mut session = Session::new();
    let out = add(&mut session, "Output");
    let color = add(&mut session, "SatMap");
    let mut engine = TerrainEngine::new();
    assert!(engine
        .evaluate(&session.project, out, "Out")
        .unwrap_err()
        .contains("connect"));
    assert!(engine
        .evaluate(&session.project, 2, "Flow")
        .unwrap_err()
        .contains("Unknown output"));
    assert!(engine
        .evaluate(&session.project, color, "Out")
        .unwrap_err()
        .contains("Color"));
}

#[test]
fn slope_of_flat_terrain_and_height_masks_have_expected_bounds() {
    let mut session = Session::new();
    let flat = add(&mut session, "Constant");
    let slope = add(&mut session, "Slope");
    let height = add(&mut session, "Height");
    connect(&mut session, flat, slope);
    connect(&mut session, flat, height);
    run(&mut session, "project.settings", json!({"resolution":16}));
    let mut engine = TerrainEngine::new();
    let slope = engine
        .evaluate(&session.project, slope, "Out")
        .unwrap()
        .field;
    assert!(slope.data.iter().all(|v| *v == 0.0));
    let height = engine
        .evaluate(&session.project, height, "Out")
        .unwrap()
        .field;
    assert!(height.data.iter().all(|v| (*v - 1.0).abs() < 0.00001));
}

#[test]
fn all_supported_scalar_kernels_produce_finite_fields() {
    for kind in [
        "Perlin",
        "Mountain",
        "Constant",
        "Warp",
        "Terrace",
        "Height",
        "Slope",
        "Output",
        "Chokepoint",
        "Erosion",
        "Erosion2",
    ] {
        let mut session = Session::new();
        run(&mut session, "project.settings", json!({"resolution":16}));
        let node = add(&mut session, kind);
        if !definition(kind).unwrap().inputs.is_empty() {
            connect(&mut session, 2, node);
        }
        let field = TerrainEngine::new()
            .evaluate(&session.project, node, "Out")
            .unwrap()
            .field;
        field.validate().unwrap();
        assert_eq!(field.data.len(), 256);
    }
}

#[test]
fn exports_quantize_endianness_and_reject_malformed_fields() {
    let field = Heightfield {
        width: 3,
        height: 1,
        data: vec![-0.5, 0.5, 1.5],
    };
    assert_eq!(encode_raw16(&field).unwrap(), [0, 0, 0, 128, 255, 255]);
    let mut expected = b"P5\n3 1\n65535\n".to_vec();
    expected.extend([0, 0, 128, 0, 255, 255]);
    assert_eq!(encode_pgm16(&field).unwrap(), expected);
    assert!(encode_raw16(&Heightfield {
        width: 2,
        height: 1,
        data: vec![0.0]
    })
    .is_err());
    assert!(encode_pgm16(&Heightfield {
        width: 1,
        height: 1,
        data: vec![f32::NAN]
    })
    .is_err());
}

#[test]
fn preview_budget_rejects_oversized_branches_before_allocation() {
    let mut session = Session::new();
    run(&mut session, "project.settings", json!({"resolution":2048}));
    let mut previous = 2;
    for _ in 0..9 {
        let node = add(&mut session, "Output");
        connect(&mut session, previous, node);
        previous = node;
    }
    assert!(TerrainEngine::new()
        .evaluate(&session.project, previous, "Out")
        .unwrap_err()
        .contains("budget"));
}
