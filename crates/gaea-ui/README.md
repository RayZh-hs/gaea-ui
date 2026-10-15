# gaea-ui

Composable native egui widgets and workbench presets derived from Gaea’s measured interface. Normal dependencies: **egui + serde**. No terrain engine, window host, filesystem access, font files or processing backend is required.

Use individual controls, a standalone graph canvas, a hierarchical tree, a serializable dock layout, or a complete workbench. All modules are public. Hosts own their document, commands, connection validation, processing and file services.

```sh
cargo run -p gaea-ui --example minimal_graph
cargo run -p gaea-ui --example gallery
```

```rust,ignore
use gaea_ui::{egui, prelude::*};

Theme::default().apply(ctx);
let response = GraphCanvas::new("graph", &scene, &mut graph_state)
    .show(ui, ui.max_rect());
for request in response.events {
    document.handle(request);
}
```

`widgets` provides flat buttons, icon buttons, colored slider rows, property sections, tree rows, searchable popups and modal dialogs. `graph` supplies scene/view types, geometry and semantic interaction events. `tree`, `layout` and `presets` compose those primitives into higher-level controls.

Customize `Theme::tokens` before applying it. Install application fonts first; applying a theme preserves those fonts. Port kinds are application-defined strings. Default wiring accepts matching or empty kinds; `GraphCanvas::validate_connection` lets a host supply another rule. `GraphCanvas::node_header` accepts custom painting without replacing selection, movement or ports.

`WorkbenchPreset::gaea()` and `graph_focused()` provide editable layouts. `DockLayout` supports drag docking, tabs, splits, floating panels, programmatic moves, close/add/activate and serde persistence. Every pane is a host UI closure. `Inspector` renders property sections and returns changed values instead of changing application objects.

See the repository [composition guide](../../docs/composition.md), [architecture](../../docs/architecture.md) and [visual evidence](../../docs/research/gaea-visual-spec.md). Default metrics are evidence-derived; complete WPF pixel/behavior parity is not claimed.
