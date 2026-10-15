use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type NodeId = u64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub kind: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub tab: u64,
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    #[serde(default)]
    pub bypassed: bool,
    #[serde(default)]
    pub exporting: bool,
    #[serde(default)]
    pub modifiers: Vec<Modifier>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: u64,
    pub from: NodeId,
    pub to: NodeId,
    pub from_port: String,
    pub to_port: String,
    #[serde(default)]
    pub portal: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    #[serde(default = "project_format")]
    pub format: String,
    #[serde(default = "project_version")]
    pub version: u32,
    pub name: String,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub tabs: Vec<GraphTab>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub notes: Vec<Note>,
    pub settings: Settings,
    #[serde(default)]
    pub preview: Option<NodeId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphTab {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub nodes: Vec<NodeId>,
    pub color: [u8; 3],
    pub collapsed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub tab: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Modifier {
    pub kind: String,
    pub enabled: bool,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub resolution: usize,
    pub world_size: f64,
    pub min_y: i32,
    /// Exclusive upper block coordinate. A normal Overworld profile uses 320.
    pub max_y: i32,
    pub sea_level: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            resolution: 256,
            world_size: 2048.0,
            min_y: -64,
            max_y: 320,
            sea_level: 63,
        }
    }
}

impl Project {
    pub fn empty(name: impl Into<String>) -> Self {
        Self {
            format: project_format(),
            version: project_version(),
            name: name.into(),
            nodes: Vec::new(),
            edges: Vec::new(),
            tabs: vec![GraphTab {
                id: 1,
                name: "Graph 1".into(),
            }],
            groups: Vec::new(),
            notes: Vec::new(),
            settings: Settings::default(),
            preview: None,
        }
    }
}

fn project_format() -> String {
    "gaea-node-system".into()
}
fn project_version() -> u32 {
    1
}

impl Default for Project {
    fn default() -> Self {
        let mut project = Self::empty("Alpine Landscape");
        if let Ok(mountain) = crate::create_node(2, "Mountain", 140.0, 190.0, 1) {
            project.nodes.push(mountain);
        }
        if let Ok(erosion) = crate::create_node(3, "Erosion2", 390.0, 190.0, 1) {
            project.nodes.push(erosion);
        }
        project.edges.push(Edge {
            id: 4,
            from: 2,
            to: 3,
            from_port: "Out".into(),
            to_port: "In".into(),
            portal: false,
        });
        project.preview = Some(3);
        project
    }
}
