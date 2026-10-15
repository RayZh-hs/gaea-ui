# Composing applications with gaea-ui

Start with the smallest level that helps. You can use the theme and one slider without a workbench, use the graph inside an existing application, or use all presets together. The library has no terrain or native window dependency.

## Theme and standalone controls

Apply a theme once after installing any fonts:

```rust,ignore
let mut theme = gaea_ui::theme::Theme::default();
theme.tokens.accent = egui::Color32::from_rgb(190, 171, 51);
theme.tokens.node.width = 230.0;
// Font families, each text role, spacing and every category color are public.
theme.apply(ctx);
```

`Theme::compact()` changes spacing while keeping text sizes consistent. Application DPI/UI scaling is handled by egui. Graph zoom scales canvas text and geometry together; it does not change popup or panel typography.

```rust,ignore
use gaea_ui::widgets::*;

if flat_button(ui, "Save").clicked() { save_document(); }
slider_row(ui, &mut amount,
    SliderRowOptions::new("Amount", 0.0, 1.0)
        .step(0.01).decimals(2).color(category_color));
property_section(ui, "Transform", |ui| {
    // Any ordinary egui content can be placed here.
});
```

`TreeRowOptions` and `tree_row` supply one hierarchy row if you already have a tree model. The composed `tree::TreeView` adds recursive hierarchy traversal, expansion, selection, Shift range selection, Command/Ctrl toggling and semantic activation/context events.

`SearchPopup` takes a slice of `SearchItem` records and returns the chosen string ID. Keep the popup instance between frames; call `open(screen_position)` to request focus. Fill `detail`, `shortcut`, `icon` and `color` to expose application metadata. Search supports multiple query words, prefix ranking, arrows, Enter, Escape, outside-click dismissal and viewport clamping.

`ModalDialog` supplies modality, frame, title, close button and dismissal. Its content is an arbitrary closure. Keep `open` in your application and call `ui.close()` from a content action to dismiss it.

## Standalone graph

Use a persistent `GraphState` and an application-owned `GraphScene` or an adapter that constructs one from your backend. Give the widget a stable unique ID. Render it into any rectangular region:

```rust,ignore
let response = GraphCanvas::new("material-editor", &scene, &mut graph_state)
    .validate_connection(&|from, to| document.can_connect(from, to))
    .show(ui, graph_rect);
for request in response.events {
    match request {
        GraphEvent::NodesMoved(positions) => document.move_nodes(positions),
        GraphEvent::ConnectionRequested { from, to } => document.connect(from, to),
        GraphEvent::SearchRequested { screen, canvas, origin } => {
            // Save the insertion position and optional source port in your host.
            node_search.open(screen);
        }
        _ => {}
    }
}
```

Applications must apply accepted requests to their document. The canvas does not create undo entries, run algorithms or enforce a DAG. Default string port kinds permit matching or empty tags. Your callback can supply different rules. Node and edge IDs are `u64`; port IDs are strings and can differ from displayed labels.

`node_header` replaces default title/icon painting with a caller-provided painter closure. Geometry, selection, wiring and gestures remain shared. `Node::size` can override the global display size for an individual node. Nodes also expose color, bypass, badge and footer presentation. Groups, notes and connection portals are optional scene elements.

`GraphResponse::nodes` contains node rectangles and port hit geometry. `error` reports malformed presentation data. The canvas checks references, duplicate IDs, coordinates and UI item limits before drawing. This validation concerns the view; the backend remains responsible for its own model rules. Use `keyboard_shortcuts(false)` when your host already routes global graph commands. Use `interactive(false)` for a passive preview or while host-owned overlays are active.

## Layout and workbench

Pane content is entirely yours:

```rust,ignore
let mut preset = WorkbenchPreset::gaea(); // Store this between frames.
preset.title = "My landscape editor".into();

let response = Workbench::new(&mut preset)
    .menus(&menus)
    .status("Ready")
    .show(ui, |pane, ui| match pane.0.as_str() {
        "Viewport" => draw_preview(ui),
        "Graph 1" => draw_graph(ui),
        "Properties" => draw_properties(ui),
        "Terrain" => draw_hierarchy(ui),
        _ => draw_custom_panel(pane, ui),
    });
for command_id in response.commands { dispatch(command_id); }
```

For an existing application header, use `DockLayout::show` directly. Build a different layout from `DockNode::horizontal`, `vertical`, `tabs` and `pane`. Use `tabs_bottom([...])` for the bottom tab strip in Gaea-style data views. Wrap a pane in `tabs([id])` to give it a draggable tab header; a bare `pane(id)` is a content area without extra chrome.

```rust,ignore
let mut layout = DockLayout::new(DockNode::horizontal(0.75,
    DockNode::tabs(["Graph"]),
    DockNode::vertical(0.5,
        DockNode::tabs(["Preview"]),
        DockNode::tabs(["Inspector", "Hierarchy"]))));
layout.dock("Hierarchy", "Graph", DockSide::Left)?;
layout.float("Inspector", egui::pos2(100.0, 100.0), egui::vec2(300.0, 450.0))?;
layout.activate("Preview");
```

Users drag tab headers into a destination panel: edges create splits, the center creates tabs. Splitters resize the layout. `add`, `close`, `dock`, `float` and `activate` support application menus. `maximized` can temporarily show one pane. `DockResponse` reports visible pane/tab rectangles, moves, resize events and errors.

Layout structures implement serde. Choose where to store them and give your saved workspace a version. Validate a deserialized layout before accepting it. Docking operations validate their candidate layout and preserve every other pane. Unknown pane IDs can be rendered as placeholder panels by your host rather than causing application object construction.

`Inspector` is a higher-level preset for `PropertySection` records. It returns `PropertyChange` IDs and values; the host applies them. Number, choice, boolean, text and color controls are available. For node-specific custom editors, compose `property_section`, `slider_row` and any other egui widgets directly instead of extending a global property enum.

## Examples and terrain adapter

[The minimal editor](../crates/gaea-ui/examples/minimal_graph.rs) contains a complete standalone host. [The gallery](../crates/gaea-ui/examples/gallery.rs) combines all levels and supplies its own image-workflow scene, commands, preview and layout storage.

The terrain adapter in `demos/terrain/ui` maps registry metadata into the public graph, search and hierarchy types. It translates graph events to its command session, where terrain-specific compatibility, cycles and history are handled. Its legacy package names were changed to `gaea-terrain-core`, `gaea-terrain-demo` and `gaea-ui-demo`; `gaea-ui` now exclusively means the reusable library. Earlier application embedding code should import `gaea_terrain_demo::GaeaApp`, while new applications should depend on `gaea-ui` directly.
