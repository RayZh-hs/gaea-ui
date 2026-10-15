//! Composable native UI for node-based applications.
//!
//! Use [`widgets`] for individual controls, [`graph`] for a backend-independent
//! graph canvas, [`layout`] for rearrangeable panels, and [`presets`] for complete
//! Gaea-derived editor arrangements. Applications own their data and execution.
#![forbid(unsafe_code)]
pub use egui;
pub mod graph;
pub mod icons;
pub mod layout;
pub mod presets;
pub mod theme;
pub mod tree;
pub mod widgets;

/// Frequently used building blocks at all three composition levels.
pub mod prelude {
    pub use crate::graph::{
        Edge, GraphCanvas, GraphEvent, GraphScene, GraphState, Node, NodeId, NodeSize, Port,
        PortRef,
    };
    pub use crate::layout::{DockLayout, DockNode, DockSide, PaneId, SplitAxis, TabPlacement};
    pub use crate::presets::{Workbench, WorkbenchPreset};
    pub use crate::theme::{Theme, Tokens};
}
