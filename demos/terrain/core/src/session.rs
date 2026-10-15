use crate::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const COMMANDS: &[&str] = &[
    "project.new",
    "project.open",
    "project.save",
    "project.demo",
    "project.perlin",
    "settings.set",
    "project.settings",
    "node.add",
    "node.remove",
    "node.move",
    "node.rename",
    "node.set_param",
    "node.bypass",
    "node.export",
    "node.duplicate",
    "graph.connect",
    "graph.disconnect",
    "edit.copy",
    "edit.cut",
    "edit.paste",
    "edit.undo",
    "edit.redo",
    "preview.lock",
    "group.create",
    "group.collapse",
    "tab.add",
    "tab.move",
    "portal.toggle",
    "note.add",
    "note.set",
    "note.remove",
    "modifier.add",
    "modifier.set",
    "modifier.remove",
];

#[derive(Clone, Default)]
struct Clipboard {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

pub struct Session {
    pub project: Project,
    undo: Vec<Project>,
    redo: Vec<Project>,
    clipboard: Clipboard,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self {
            project: perlin_project(),
            undo: vec![],
            redo: vec![],
            clipboard: Clipboard::default(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Commands are transactional. A malformed request or invariant failure leaves
    /// the project and its undo history unchanged. File I/O belongs to the caller;
    /// project.open/save exchange JSON values through this boundary.
    pub fn execute(&mut self, id: &str, params: Value) -> Result<Value, String> {
        if !params.is_object() && !params.is_null() {
            return Err("Command parameters must be a JSON object".into());
        }
        match id {
            "project.save" => {
                return serde_json::to_value(&self.project).map_err(|e| e.to_string())
            }
            "edit.undo" => {
                let previous = self.undo.pop().ok_or("Nothing to undo")?;
                self.redo
                    .push(std::mem::replace(&mut self.project, previous));
                return Ok(json!(true));
            }
            "edit.redo" => {
                let next = self.redo.pop().ok_or("Nothing to redo")?;
                self.undo.push(std::mem::replace(&mut self.project, next));
                return Ok(json!(true));
            }
            "edit.copy" => {
                self.clipboard = copy_selection(&self.project, &selected_ids(&params)?)?;
                return Ok(json!({"count": self.clipboard.nodes.len()}));
            }
            _ => {}
        }
        let mut candidate = self.project.clone();
        let mut next_clipboard = None;
        let result = match id {
            "project.new" => {
                candidate = Project::empty(params["name"].as_str().unwrap_or("Untitled"));
                json!(true)
            }
            "project.demo" => {
                candidate = Project::default();
                json!(true)
            }
            "project.perlin" => {
                candidate = perlin_project();
                json!(true)
            }
            "project.open" => {
                candidate = if let Some(text) = params["json"].as_str() {
                    if text.len() > 8 * 1024 * 1024 {
                        return Err("Project exceeds the 8 MiB JSON limit".into());
                    }
                    serde_json::from_str(text).map_err(|e| format!("Invalid project JSON: {e}"))?
                } else {
                    serde_json::from_value(
                        params
                            .get("project")
                            .cloned()
                            .ok_or("Expected project or json")?,
                    )
                    .map_err(|e| format!("Invalid project: {e}"))?
                };
                json!(true)
            }
            "settings.set" | "project.settings" => {
                if let Some(v) = params.get("resolution") {
                    candidate.settings.resolution = usize::try_from(
                        v.as_u64().ok_or("resolution must be an unsigned integer")?,
                    )
                    .map_err(|_| "resolution is too large")?;
                }
                if let Some(v) = params.get("world_size") {
                    candidate.settings.world_size =
                        v.as_f64().ok_or("world_size must be numeric")?;
                }
                for key in ["min_y", "max_y", "sea_level"] {
                    if let Some(v) = params.get(key) {
                        let value =
                            i32::try_from(v.as_i64().ok_or("Height setting must be an integer")?)
                                .map_err(|_| "Height setting is too large")?;
                        match key {
                            "min_y" => candidate.settings.min_y = value,
                            "max_y" => candidate.settings.max_y = value,
                            _ => candidate.settings.sea_level = value,
                        }
                    }
                }
                json!(&candidate.settings)
            }
            "node.add" => {
                let node = create_node(
                    next_id(&candidate)?,
                    required_str(&params, "kind")?,
                    optional_num(&params, "x", 100.0)? as f32,
                    optional_num(&params, "y", 100.0)? as f32,
                    optional_id(&params, "tab", first_tab(&candidate)?)?,
                )?;
                let result = json!(&node);
                candidate.nodes.push(node);
                result
            }
            "node.remove" => {
                let ids = selected_ids(&params)?;
                ensure_nodes(&candidate, &ids)?;
                remove_nodes(&mut candidate, &ids);
                json!(true)
            }
            "node.move" => {
                let node = find_node_mut(&mut candidate, required_id(&params, "id")?)?;
                node.x = required_num(&params, "x")? as f32;
                node.y = required_num(&params, "y")? as f32;
                json!(true)
            }
            "node.rename" => {
                find_node_mut(&mut candidate, required_id(&params, "id")?)?.name =
                    required_str(&params, "name")?.into();
                json!(true)
            }
            "node.set_param" => {
                let node = find_node_mut(&mut candidate, required_id(&params, "id")?)?;
                node.params.insert(
                    required_str(&params, "key")?.into(),
                    required_num(&params, "value")?,
                );
                json!(true)
            }
            "node.bypass" | "node.export" => {
                let node = find_node_mut(&mut candidate, required_id(&params, "id")?)?;
                let state = if id == "node.bypass" {
                    &mut node.bypassed
                } else {
                    &mut node.exporting
                };
                *state = optional_bool(&params, "value", !*state)?;
                json!(*state)
            }
            "node.duplicate" => {
                let node_id = required_id(&params, "id")?;
                let original = candidate
                    .nodes
                    .iter()
                    .find(|n| n.id == node_id)
                    .cloned()
                    .ok_or("Node does not exist")?;
                let mut node = original;
                node.id = next_id(&candidate)?;
                node.x += 32.0;
                node.y += 32.0;
                let result = json!(&node);
                candidate.nodes.push(node);
                result
            }
            "graph.connect" => {
                let from = required_id(&params, "from")?;
                let to = required_id(&params, "to")?;
                let source = candidate
                    .nodes
                    .iter()
                    .find(|n| n.id == from)
                    .ok_or("Source node does not exist")?;
                let target = candidate
                    .nodes
                    .iter()
                    .find(|n| n.id == to)
                    .ok_or("Target node does not exist")?;
                let edge = Edge {
                    id: next_id(&candidate)?,
                    from,
                    to,
                    from_port: params["from_port"].as_str().unwrap_or("Out").into(),
                    to_port: params["to_port"].as_str().unwrap_or("In").into(),
                    portal: optional_bool(&params, "portal", source.tab != target.tab)?,
                };
                let result = json!(&edge);
                candidate.edges.push(edge);
                result
            }
            "graph.disconnect" => {
                let edge_id = required_id(&params, "id")?;
                let previous = candidate.edges.len();
                candidate.edges.retain(|e| e.id != edge_id);
                if previous == candidate.edges.len() {
                    return Err("Connection does not exist".into());
                }
                json!(true)
            }
            "edit.cut" => {
                let ids = selected_ids(&params)?;
                next_clipboard = Some(copy_selection(&candidate, &ids)?);
                remove_nodes(&mut candidate, &ids);
                json!(true)
            }
            "edit.paste" => {
                if self.clipboard.nodes.is_empty() {
                    return Err("Clipboard has no nodes".into());
                }
                let min_x = self
                    .clipboard
                    .nodes
                    .iter()
                    .map(|n| n.x)
                    .fold(f32::INFINITY, f32::min);
                let min_y = self
                    .clipboard
                    .nodes
                    .iter()
                    .map(|n| n.y)
                    .fold(f32::INFINITY, f32::min);
                let x = optional_num(&params, "x", (min_x + 32.0) as f64)? as f32;
                let y = optional_num(&params, "y", (min_y + 32.0) as f64)? as f32;
                let tab = optional_id(&params, "tab", first_tab(&candidate)?)?;
                let mut ids = BTreeMap::new();
                for original in &self.clipboard.nodes {
                    let mut node = original.clone();
                    node.id = next_id(&candidate)?;
                    ids.insert(original.id, node.id);
                    node.x = x + original.x - min_x;
                    node.y = y + original.y - min_y;
                    node.tab = tab;
                    candidate.nodes.push(node);
                }
                for original in &self.clipboard.edges {
                    if let (Some(from), Some(to)) = (ids.get(&original.from), ids.get(&original.to))
                    {
                        let mut edge = original.clone();
                        edge.id = next_id(&candidate)?;
                        edge.from = *from;
                        edge.to = *to;
                        candidate.edges.push(edge);
                    }
                }
                json!({"ids": ids.values().copied().collect::<Vec<_>>()})
            }
            "preview.lock" => {
                candidate.preview = if params["id"].is_null() {
                    None
                } else {
                    Some(required_id(&params, "id")?)
                };
                json!(candidate.preview)
            }
            "group.create" => {
                let nodes = selected_ids(&params)?;
                ensure_nodes(&candidate, &nodes)?;
                let color = if let Some(v) = params.get("color") {
                    serde_json::from_value(v.clone())
                        .map_err(|_| "color must be three byte values")?
                } else {
                    [88, 111, 124]
                };
                let group = Group {
                    id: next_id(&candidate)?,
                    name: params["name"].as_str().unwrap_or("Group").into(),
                    nodes,
                    color,
                    collapsed: false,
                };
                let result = json!(&group);
                candidate.groups.push(group);
                result
            }
            "group.collapse" => {
                let group_id = required_id(&params, "id")?;
                let group = candidate
                    .groups
                    .iter_mut()
                    .find(|g| g.id == group_id)
                    .ok_or("Group does not exist")?;
                group.collapsed = optional_bool(&params, "value", !group.collapsed)?;
                json!(group.collapsed)
            }
            "tab.add" => {
                let tab = GraphTab {
                    id: next_id(&candidate)?,
                    name: params["name"].as_str().unwrap_or("Graph").into(),
                };
                let result = json!(&tab);
                candidate.tabs.push(tab);
                result
            }
            "tab.move" => {
                let node_id = required_id(&params, "id")?;
                let tab = required_id(&params, "tab")?;
                find_node_mut(&mut candidate, node_id)?.tab = tab;
                for group in &mut candidate.groups {
                    group.nodes.retain(|id| *id != node_id);
                }
                candidate.groups.retain(|g| !g.nodes.is_empty());
                let tabs: BTreeMap<_, _> = candidate.nodes.iter().map(|n| (n.id, n.tab)).collect();
                for edge in &mut candidate.edges {
                    if tabs.get(&edge.from) != tabs.get(&edge.to) {
                        edge.portal = true;
                    }
                }
                json!(true)
            }
            "portal.toggle" => {
                let edge_id = required_id(&params, "id")?;
                let edge = candidate
                    .edges
                    .iter_mut()
                    .find(|e| e.id == edge_id)
                    .ok_or("Connection does not exist")?;
                edge.portal = optional_bool(&params, "value", !edge.portal)?;
                json!(edge.portal)
            }
            "note.add" => {
                let note = Note {
                    id: next_id(&candidate)?,
                    text: required_str(&params, "text")?.into(),
                    x: optional_num(&params, "x", 100.0)? as f32,
                    y: optional_num(&params, "y", 100.0)? as f32,
                    tab: optional_id(&params, "tab", first_tab(&candidate)?)?,
                };
                let result = json!(&note);
                candidate.notes.push(note);
                result
            }
            "note.set" => {
                let note_id = required_id(&params, "id")?;
                let note = candidate
                    .notes
                    .iter_mut()
                    .find(|n| n.id == note_id)
                    .ok_or("Note does not exist")?;
                if params.get("text").is_some() {
                    note.text = required_str(&params, "text")?.into();
                }
                if params.get("x").is_some() {
                    note.x = required_num(&params, "x")? as f32;
                }
                if params.get("y").is_some() {
                    note.y = required_num(&params, "y")? as f32;
                }
                json!(true)
            }
            "note.remove" => {
                let note_id = required_id(&params, "id")?;
                let previous = candidate.notes.len();
                candidate.notes.retain(|n| n.id != note_id);
                if candidate.notes.len() == previous {
                    return Err("Note does not exist".into());
                }
                json!(true)
            }
            "modifier.add" => {
                let node = find_node_mut(&mut candidate, required_id(&params, "id")?)?;
                let kind = required_str(&params, "kind")?;
                let default = if kind == "Blur" { 1.0 } else { 0.0 };
                let modifier = Modifier {
                    kind: kind.into(),
                    enabled: optional_bool(&params, "enabled", true)?,
                    value: optional_num(&params, "value", default)?,
                };
                node.modifiers.push(modifier);
                json!(true)
            }
            "modifier.set" | "modifier.remove" => {
                let node = find_node_mut(&mut candidate, required_id(&params, "id")?)?;
                let index = usize::try_from(required_id(&params, "index")?)
                    .map_err(|_| "Modifier index is too large")?;
                if index >= node.modifiers.len() {
                    return Err("Modifier index does not exist".into());
                }
                if id == "modifier.remove" {
                    node.modifiers.remove(index);
                } else {
                    let modifier = &mut node.modifiers[index];
                    if params.get("value").is_some() {
                        modifier.value = required_num(&params, "value")?;
                    }
                    if params.get("enabled").is_some() {
                        modifier.enabled = optional_bool(&params, "enabled", modifier.enabled)?;
                    }
                }
                json!(true)
            }
            _ => return Err(format!("Unknown command: {id}")),
        };
        Self::validate(&candidate)?;
        if candidate != self.project {
            self.undo
                .push(std::mem::replace(&mut self.project, candidate));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        if let Some(clipboard) = next_clipboard {
            self.clipboard = clipboard;
        }
        Ok(result)
    }

    pub fn validate(project: &Project) -> Result<(), String> {
        if project.format != "gaea-node-system" || project.version != 1 {
            return Err(format!(
                "Unsupported project format/version: {} v{}",
                project.format, project.version
            ));
        }
        text_bound(&project.name, "Project name", 256)?;
        if project.nodes.len() > 4096
            || project.edges.len() > 16384
            || project.tabs.len() > 64
            || project.groups.len() > 4096
            || project.notes.len() > 4096
        {
            return Err("Project exceeds supported graph item limits".into());
        }
        if project.tabs.is_empty() {
            return Err("Project needs at least one graph tab".into());
        }
        let settings = &project.settings;
        if !(16..=2048).contains(&settings.resolution) {
            return Err("Resolution must be between 16 and 2048".into());
        }
        if !settings.world_size.is_finite() || !(1.0..=1e9).contains(&settings.world_size) {
            return Err("World size must be finite and between 1 and 1,000,000,000".into());
        }
        if settings.min_y < -1_000_000
            || settings.max_y > 1_000_000
            || settings.min_y >= settings.max_y
            || settings.sea_level < settings.min_y
            || settings.sea_level >= settings.max_y
        {
            return Err("Invalid height bounds or sea level (max_y is exclusive)".into());
        }
        let mut all_ids = BTreeSet::new();
        for id in project
            .tabs
            .iter()
            .map(|v| v.id)
            .chain(project.nodes.iter().map(|v| v.id))
            .chain(project.edges.iter().map(|v| v.id))
            .chain(project.groups.iter().map(|v| v.id))
            .chain(project.notes.iter().map(|v| v.id))
        {
            if id == 0 || id == u64::MAX || !all_ids.insert(id) {
                return Err(format!("Duplicate or invalid entity ID: {id}"));
            }
        }
        let tabs: BTreeSet<_> = project.tabs.iter().map(|v| v.id).collect();
        for tab in &project.tabs {
            text_bound(&tab.name, "Tab name", 256)?;
        }
        let registry: BTreeMap<_, _> = definitions().into_iter().map(|d| (d.kind, d)).collect();
        let nodes: BTreeMap<_, _> = project.nodes.iter().map(|n| (n.id, n)).collect();
        for node in &project.nodes {
            let def = registry
                .get(node.kind.as_str())
                .ok_or_else(|| format!("Unknown node kind: {}", node.kind))?;
            text_bound(&node.name, "Node name", 256)?;
            position(node.x, node.y)?;
            if !tabs.contains(&node.tab) {
                return Err(format!("Node {} has an unknown tab", node.id));
            }
            if node.bypassed
                && (def.inputs.iter().all(|p| p.optional)
                    || def.outputs.first().map(|p| p.kind) == Some(DataKind::Color))
            {
                return Err(format!("{} cannot be bypassed", node.name));
            }
            for (key, value) in &node.params {
                let param = def
                    .params
                    .iter()
                    .find(|p| p.key == key)
                    .ok_or_else(|| format!("{}: unknown parameter {key}", node.name))?;
                if !value.is_finite()
                    || *value < param.min
                    || *value > param.max
                    || (param.step == 1.0 && value.fract() != 0.0)
                {
                    return Err(format!(
                        "{}: {key} is outside its supported range",
                        node.name
                    ));
                }
            }
            if node.modifiers.len() > 32 {
                return Err("A node can have at most 32 modifiers".into());
            }
            for modifier in &node.modifiers {
                let bounds = match modifier.kind.as_str() {
                    "Clamp" | "Invert" | "Autolevel" => (0.0, 1.0),
                    "Blur" => (0.0, 16.0),
                    "Height" | "Shaper" => (-1.0, 1.0),
                    _ => return Err(format!("Unknown modifier: {}", modifier.kind)),
                };
                if !modifier.value.is_finite()
                    || modifier.value < bounds.0
                    || modifier.value > bounds.1
                {
                    return Err(format!("Invalid {} modifier value", modifier.kind));
                }
            }
        }
        let mut input_ports = BTreeSet::new();
        let mut indegree: BTreeMap<_, usize> = nodes.keys().map(|id| (*id, 0)).collect();
        let mut downstream: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for edge in &project.edges {
            let source = nodes
                .get(&edge.from)
                .ok_or("Connection source does not exist")?;
            let target = nodes
                .get(&edge.to)
                .ok_or("Connection target does not exist")?;
            if source.tab != target.tab && !edge.portal {
                return Err("Connections between tabs must use portals".into());
            }
            let from_def = registry
                .get(source.kind.as_str())
                .ok_or("Unknown source node")?;
            let to_def = registry
                .get(target.kind.as_str())
                .ok_or("Unknown target node")?;
            let from = from_def
                .outputs
                .iter()
                .find(|p| p.name == edge.from_port)
                .ok_or_else(|| format!("Unknown output port: {}", edge.from_port))?;
            let to = to_def
                .inputs
                .iter()
                .find(|p| p.name == edge.to_port)
                .ok_or_else(|| format!("Unknown input port: {}", edge.to_port))?;
            if !to.kind.accepts(from.kind) {
                return Err("Cannot connect color and scalar ports without conversion".into());
            }
            if !input_ports.insert((edge.to, edge.to_port.as_str())) {
                return Err(format!("Input {} already has a connection", edge.to_port));
            }
            if let Some(count) = indegree.get_mut(&edge.to) {
                *count += 1;
            }
            downstream.entry(edge.from).or_default().push(edge.to);
        }
        let mut ready: VecDeque<_> = indegree
            .iter()
            .filter(|(_, count)| **count == 0)
            .map(|(id, _)| *id)
            .collect();
        let mut visited = 0;
        while let Some(id) = ready.pop_front() {
            visited += 1;
            if let Some(children) = downstream.get(&id) {
                for child in children {
                    if let Some(count) = indegree.get_mut(child) {
                        *count -= 1;
                        if *count == 0 {
                            ready.push_back(*child);
                        }
                    }
                }
            }
        }
        if visited != nodes.len() {
            return Err("Connection would create a graph cycle".into());
        }
        if project.preview.is_some_and(|id| !nodes.contains_key(&id)) {
            return Err("Preview node does not exist".into());
        }
        for group in &project.groups {
            text_bound(&group.name, "Group name", 256)?;
            if group.nodes.is_empty() {
                return Err("Groups must contain at least one node".into());
            }
            ensure_nodes(project, &group.nodes)?;
            let distinct: BTreeSet<_> = group.nodes.iter().collect();
            if distinct.len() != group.nodes.len() {
                return Err("Duplicate group member".into());
            }
            let member_tabs: BTreeSet<_> = group
                .nodes
                .iter()
                .filter_map(|id| nodes.get(id).map(|n| n.tab))
                .collect();
            if member_tabs.len() > 1 {
                return Err("A group cannot span graph tabs".into());
            }
        }
        for note in &project.notes {
            if note.text.len() > 65536 {
                return Err("Note exceeds the 65,536-byte text limit".into());
            }
            position(note.x, note.y)?;
            if !tabs.contains(&note.tab) {
                return Err("Note has an unknown tab".into());
            }
        }
        Ok(())
    }
}

fn perlin_project() -> Project {
    let mut project = Project::empty("Untitled");
    if let Ok(node) = create_node(2, "Perlin", 160.0, 180.0, 1) {
        project.nodes.push(node);
    }
    project.preview = Some(2);
    project
}
fn text_bound(value: &str, name: &str, max: usize) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > max {
        Err(format!("{name} must contain between 1 and {max} bytes"))
    } else {
        Ok(())
    }
}
fn position(x: f32, y: f32) -> Result<(), String> {
    if x.is_finite() && y.is_finite() && x.abs() <= 1e7 && y.abs() <= 1e7 {
        Ok(())
    } else {
        Err("Canvas position is invalid".into())
    }
}
fn required_id(value: &Value, key: &str) -> Result<u64, String> {
    value[key]
        .as_u64()
        .ok_or_else(|| format!("{key} must be an unsigned integer"))
}
fn optional_id(value: &Value, key: &str, default: u64) -> Result<u64, String> {
    if value.get(key).is_some() {
        required_id(value, key)
    } else {
        Ok(default)
    }
}
fn required_num(value: &Value, key: &str) -> Result<f64, String> {
    value[key]
        .as_f64()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("{key} must be finite numeric value"))
}
fn optional_num(value: &Value, key: &str, default: f64) -> Result<f64, String> {
    if value.get(key).is_some() {
        required_num(value, key)
    } else {
        Ok(default)
    }
}
fn optional_bool(value: &Value, key: &str, default: bool) -> Result<bool, String> {
    if value.get(key).is_some() {
        value[key]
            .as_bool()
            .ok_or_else(|| format!("{key} must be boolean"))
    } else {
        Ok(default)
    }
}
fn required_str<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("{key} must be a string"))
}
fn first_tab(project: &Project) -> Result<u64, String> {
    project
        .tabs
        .first()
        .map(|t| t.id)
        .ok_or_else(|| "Project has no tab".into())
}
fn next_id(project: &Project) -> Result<u64, String> {
    project
        .nodes
        .iter()
        .map(|n| n.id)
        .chain(project.edges.iter().map(|n| n.id))
        .chain(project.tabs.iter().map(|n| n.id))
        .chain(project.groups.iter().map(|n| n.id))
        .chain(project.notes.iter().map(|n| n.id))
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .filter(|v| *v < u64::MAX)
        .ok_or_else(|| "No entity IDs available".into())
}
fn find_node_mut(project: &mut Project, id: u64) -> Result<&mut Node, String> {
    project
        .nodes
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or_else(|| format!("Node {id} does not exist"))
}
fn selected_ids(params: &Value) -> Result<Vec<u64>, String> {
    let value = params.get("ids").or_else(|| params.get("nodes"));
    let mut ids = if let Some(value) = value {
        value
            .as_array()
            .ok_or("ids/nodes must be an array")?
            .iter()
            .map(|v| {
                v.as_u64()
                    .ok_or_else(|| "Node ID must be an unsigned integer".into())
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        vec![required_id(params, "id")?]
    };
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Err("Select at least one node".into());
    }
    Ok(ids)
}
fn ensure_nodes(project: &Project, ids: &[u64]) -> Result<(), String> {
    let existing: BTreeSet<_> = project.nodes.iter().map(|n| n.id).collect();
    for id in ids {
        if !existing.contains(id) {
            return Err(format!("Node {id} does not exist"));
        }
    }
    Ok(())
}
fn remove_nodes(project: &mut Project, ids: &[u64]) {
    let ids: BTreeSet<_> = ids.iter().copied().collect();
    project.nodes.retain(|n| !ids.contains(&n.id));
    project
        .edges
        .retain(|e| !ids.contains(&e.from) && !ids.contains(&e.to));
    for group in &mut project.groups {
        group.nodes.retain(|id| !ids.contains(id));
    }
    project.groups.retain(|g| !g.nodes.is_empty());
    if project.preview.is_some_and(|id| ids.contains(&id)) {
        project.preview = None;
    }
}
fn copy_selection(project: &Project, ids: &[u64]) -> Result<Clipboard, String> {
    ensure_nodes(project, ids)?;
    let ids: BTreeSet<_> = ids.iter().copied().collect();
    Ok(Clipboard {
        nodes: project
            .nodes
            .iter()
            .filter(|n| ids.contains(&n.id))
            .cloned()
            .collect(),
        edges: project
            .edges
            .iter()
            .filter(|e| ids.contains(&e.from) && ids.contains(&e.to))
            .cloned()
            .collect(),
    })
}
