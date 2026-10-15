# Gaea UI

A composable native Rust UI suite for node-based applications, derived from QuadSpinner Gaea’s interface. The reusable library is the main product of this repository. The terrain editor is a demo and an integration example for a future Minecraft landscape application.

The implementation uses **egui on wgpu**, following PhotoCraft’s native Rust approach. The library depends on `egui` and `serde`; windowing, file dialogs, processing algorithms and application commands belong to the host.

The visual defaults come from Gaea’s actual WPF resource measurements and official interface references: node size variants, ports, connection leads, category colors, text roles, flat menus, property controls and panel arrangements. This is original Rust code. See [the evidence and fidelity notes](docs/research/gaea-visual-spec.md) for what was measured and what remains unverified.

![The reusable suite gallery with node search, hierarchy and property controls](docs/images/gallery.png)

## Try it

Use Rust 1.95 or later:

```sh
# Suite gallery: image-workflow nodes, every widget, rearrangeable panels.
cargo run -p gaea-ui --example gallery

# Small standalone node editor: a starting point for your application.
cargo run -p gaea-ui --example minimal_graph

# Terrain application built with the suite.
cargo run -p gaea-ui-demo
```

In the gallery, drag panel tabs onto another panel. Edge drops create a split; center drops create tabs. The Layout menu supplies alternate arrangements and floating properties. File → Save workspace / Load workspace writes and reads a layout JSON file in the system temporary directory; the status line displays its location. These operations preserve panel identifiers and active tabs.

Drag nodes and ports, pan with the middle button or Space-drag, zoom with the wheel, and use Home to frame the graph. Tab or a double-click opens node search. The Controls tab exposes the standalone widgets, including a modal dialog. Compact controls retain the same typography scale.

Linux requires a working wgpu graphics adapter and X11 or Wayland. Software Vulkan works for offscreen captures. Windows and macOS are supported by the native framework; runtime validation in this workspace was performed on Linux.

## Three composition levels

| Level | Public modules | What applications can build |
| --- | --- | --- |
| Foundation | `theme`, `icons` | Shared typography, colors, spacing, node metrics, original vector glyphs and custom drawing. |
| Widgets | `widgets`, `graph` | Flat buttons, icon buttons, slider rows, section frames, individual tree rows, search popups, modal dialogs and a standalone node canvas. |
| Presets | `tree`, `layout`, `presets` | Hierarchical tree views, serializable split/tab/floating panel layouts, menu bars, property inspectors and complete workbench arrangements. |

Every level is public and usable independently. A workbench renders host-provided pane closures. A graph draws a presentation model and returns semantic events; it does not execute nodes or mutate a document. You decide connection rules, undo/redo, node types, persistence, preview rendering and processing.

Add the library to another Rust project:

```toml
[dependencies]
gaea-ui = { path = "../GaeaNodeSystem/crates/gaea-ui" }
```

```rust
use gaea_ui::{egui, prelude::*};

// Install once, after any application fonts.
Theme::default().apply(ctx);

// Your backend can produce this small presentation model each frame.
let scene = GraphScene {
    nodes: vec![
        Node::new(1, "Source", egui::pos2(40.0, 80.0))
            .output(Port::new("Image").kind("image")),
        Node::new(2, "Process", egui::pos2(400.0, 160.0))
            .input(Port::new("Image").kind("image")),
    ],
    ..Default::default()
};
let response = GraphCanvas::new("editor", &scene, graph_state)
    .show(ui, ui.max_rect());
for event in response.events {
    // Route requests to your own document/command layer.
    handle_graph_event(event);
}
```

For a complete, compilable version see [minimal_graph.rs](crates/gaea-ui/examples/minimal_graph.rs). For layouts, inspectors, custom drawing and dialogs see [gallery.rs](crates/gaea-ui/examples/gallery.rs). The [composition guide](docs/composition.md) explains state ownership, adaptation and extension.

## Workspace

```text
crates/gaea-ui/            Reusable library, examples and composition tests
  src/theme.rs            Typography, palettes, spacing and node metrics
  src/icons.rs            Original vector glyphs
  src/widgets/            Standalone controls and transient UI
  src/graph.rs            Backend-independent node canvas and events
  src/tree.rs             Hierarchical tree preset
  src/layout.rs           Dock layout model and renderer
  src/presets.rs          Workbench, menus and inspector presets
demos/terrain/
  core/                   Independent document, commands and terrain evaluator
  ui/                     Terrain adapter and application-specific panels
  app/                    Native window, file services and automation host
docs/research/            Artifact findings, measurements and algorithm notes
scripts/                  Artifact inspection and literal image comparison
```

The terrain demo consumes the library graph, search, tree, slider and theme APIs. Its application-specific fixed arrangement remains useful for reference-image calibration. The gallery demonstrates the freely rearrangeable workbench preset. Terrain node algorithms and Minecraft export behavior can evolve under `demos/terrain` without adding dependencies to the UI library.

## Verify and capture

```sh
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc -p gaea-ui --no-deps

cargo run -p gaea-ui --example gallery -- --snapshot /tmp/gallery.png
cargo run -p gaea-ui --example gallery -- --snapshot /tmp/search.png --popup
cargo run -p gaea-ui --example gallery -- --snapshot /tmp/dialog.png --dialog --scale 2
cargo run -p gaea-ui-demo -- --snapshot /tmp/terrain.png --size 1600x1000
```

Tests exercise real pointer wiring and node movement, custom connection validation, tab docking, splitter resizing, tree expansion/range selection, popup keyboard navigation, theme customization, layout serialization and terrain-demo workflows. The terrain host also exposes a local JSON-lines control channel and headless scripts; see [the control protocol](docs/control-protocol.md).

## Research and fidelity

- [Recovered visual specification](docs/research/gaea-visual-spec.md) and [machine-readable measurements](docs/research/gaea-visual-tokens.json).
- [Artifact findings](docs/research/gaea-artifacts.md), including hashes, managed graph contracts and REA evidence identifiers.
- [Official reference provenance](docs/research/visual-reference.json), including release and scale differences.
- [Architecture and boundaries](docs/architecture.md).
- [Terrain algorithm outline](docs/research/terrain-algorithms.md), separating documented behavior from independent implementations.

Pixel-level fidelity is a target, assessed for specific controls and states. Matching measured dimensions does not establish complete pixel parity: WPF and egui text rasterization, installed fonts, DPI, reference versions and unmeasured dynamic states still affect the result. The suite shares one typography scale across popups, trees, menus and controls, and ordinary menu labels have no inactive button boxes. Applications may install a system Segoe UI face; this library does not read or redistribute fonts.

Vendor packages, decoded resource payloads and the early web prototype remain in ignored local research storage. They are not build dependencies. The inspection scripts accept independently obtained official artifacts. The terrain demo uses independent approximate kernels and exports RAW16/PGM16 heightmaps; it does not contain Gaea’s native solver or write Minecraft region files.

Original code is [MIT licensed](LICENSE). This project is independent of QuadSpinner and does not redistribute Gaea’s implementation or assets.
