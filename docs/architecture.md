# UI suite architecture

`gaea-ui` is the product. Applications consume its public composition layers and adapt their own documents to its presentation models. The terrain application lives entirely under `demos/terrain`.

```mermaid
flowchart TB
    Theme[Theme tokens and vector icons] --> Widgets[Buttons / sliders / tree rows / search / dialogs]
    Theme --> Canvas[Graph canvas and semantic events]
    Widgets --> Presets[Tree / inspector / menus / workbench]
    Layout[Serializable split-tab dock layout] --> Presets
    Host[Application-owned panes and commands] --> Presets
    Canvas --> Events[Host handles requests]
    Events --> Document[Application document / undo / execution]
    Document --> Scene[Graph presentation model]
    Scene --> Canvas
```

| Package | Responsibility | Normal dependencies |
| --- | --- | --- |
| `crates/gaea-ui` | Public theme, icons, independent widgets, graph canvas, tree, layouts and composed editor presets. | egui, serde |
| `demos/terrain/core` (`gaea-terrain-core`) | Example document, registry, transactional command session, history, terrain evaluation and heightmap encoding. | serde, serde_json, thiserror |
| `demos/terrain/ui` (`gaea-terrain-demo`) | Converts terrain records into library scene/tree/search models; handles widget events through terrain commands; supplies preview and custom panels. | gaea-ui, demo core, egui/eframe, native dialogs |
| `demos/terrain/app` (`gaea-ui-demo`) | Native window, CLI, filesystem, loopback control, real viewport screenshots and offscreen snapshots. | demo UI/core, eframe and host utilities |

Examples and tests may depend on eframe and the wgpu snapshot harness. Those are development dependencies of the suite, not dependencies required by library consumers.

## Ownership and adaptation

`GraphScene` contains presentation nodes, named ports, edges, groups and notes. Applications can build a scene from another data model each frame, or own it directly in a small editor. The UI reads this scene. It returns `GraphEvent` requests for movement, connections, deletion, search, preview, portals, notes and grouping. Events do not imply that the application accepted a change.

`GraphState` owns selection, pan, zoom, node display size and transient gestures. `TreeState` owns selection/expansion. `InspectorState` owns section collapse state. These are distinct from processing data. Persistent state types use serde; pointer gestures and popup focus are transient. Applications choose their own file format/version and storage service.

Default port compatibility compares application-defined string kinds. A caller-provided validation callback can permit or reject a connection. A terrain DAG, a cyclic audio graph and a workflow editor can therefore use the same canvas. Domain rules such as cycle rejection and input cardinality belong to the host.

The canvas exposes rendered node/port geometry for inspection and automation. Custom node headers can use the painter callback. For more involved editors, compose egui controls around the canvas or use the low-level widgets directly. High-level presets do not prevent that composition.

## Layout and presets

`DockNode` is a recursive tree of panes, tab groups and horizontal/vertical splits. `DockLayout` adds floating panes, active/maximized state, validation, pointer resizing and drag docking. Moves validate a candidate layout before replacing the current tree. Stable pane IDs route rendering to host closures. Applications can add, close, activate, move or float their own panes.

`Workbench` adds a flat menu header and status line to that layout. `WorkbenchPreset::gaea()` reproduces the main viewport/graph/data/properties arrangement. `graph_focused()` supplies a different composition. All panels and commands remain caller-owned. The gallery demonstrates another arrangement using only public APIs.

The terrain demo retains its calibrated fixed arrangement and resizers, while using library widgets for graph interactions, search, the hierarchy and sliders. This makes the demo useful for comparing Gaea references without making the reusable library dependent on terrain-specific chrome.

## Appearance and evidence

Theme tokens centralize typography, category colors, node metrics, panel colors and density. Search and dialogs use the same text roles as persistent controls. Node titles/ports intentionally scale with graph zoom; popup text follows the application UI scale. Flat command/menu styling removes the previous inactive button boxes. Input and focus outlines are separate visual states.

Measured WPF resources establish node geometry, port positions, connection leads, declared text sizes and colors. Official screenshots provide layout/state references. [The research specification](research/gaea-visual-spec.md) records artifact identity, versions and static-versus-runtime limits. The implementation contains original Rust drawing code, not decoded vendor resources.

A system-installed Segoe UI face may improve a demo’s font match, but WPF and egui rasterization still differ. Matching tokens, matching a specific screenshot and full behavior parity require distinct verification. No complete pixel-parity claim is made by the current tests.

## Demo processing boundary

The terrain demo’s document/command layer handles validation, cycle rejection, undo/redo and versioned `.gns.json` persistence. Its scalar CPU kernels are independent approximations. Preview and RAW16/PGM16 export consume those fields. Gaea native compute kernels, Minecraft region generation, materials, biomes and large-world simulation are separate work, described in the [algorithm outline](research/terrain-algorithms.md).
