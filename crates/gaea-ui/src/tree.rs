//! Hierarchical tree preset built from the standalone `widgets::tree_row`.
use crate::{
    icons::Glyph,
    widgets::{TreeRowOptions, tree_row},
};
use egui::{Color32, Id, Rect, Ui};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct TreeItem {
    pub id: String,
    pub label: String,
    pub icon: Option<Glyph>,
    pub color: Option<Color32>,
    pub detail: Option<String>,
    pub children: Vec<TreeItem>,
}
impl TreeItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            color: None,
            detail: None,
            children: vec![],
        }
    }
    pub fn icon(mut self, icon: Glyph, color: Color32) -> Self {
        self.icon = Some(icon);
        self.color = Some(color);
        self
    }
    pub fn child(mut self, item: Self) -> Self {
        self.children.push(item);
        self
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TreeState {
    pub selected: BTreeSet<String>,
    pub expanded: BTreeSet<String>,
    pub anchor: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum TreeEvent {
    SelectionChanged {
        selected: BTreeSet<String>,
        primary: String,
    },
    Expanded {
        id: String,
        expanded: bool,
    },
    Activated(String),
    ContextRequested(String),
}
#[derive(Default)]
pub struct TreeViewResponse {
    pub events: Vec<TreeEvent>,
    pub rows: BTreeMap<String, Rect>,
    pub error: Option<String>,
}
pub struct TreeView<'a> {
    id: Id,
    items: &'a [TreeItem],
    state: &'a mut TreeState,
}
impl<'a> TreeView<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        items: &'a [TreeItem],
        state: &'a mut TreeState,
    ) -> Self {
        Self {
            id: Id::new(id),
            items,
            state,
        }
    }
    pub fn show(self, ui: &mut Ui) -> TreeViewResponse {
        let mut response = TreeViewResponse::default();
        let mut ids = BTreeSet::new();
        fn validate(
            items: &[TreeItem],
            depth: usize,
            ids: &mut BTreeSet<String>,
        ) -> Result<(), String> {
            if depth > 32 {
                return Err("Tree is too deeply nested".into());
            }
            for item in items {
                if !ids.insert(item.id.clone()) {
                    return Err("Tree identifiers must be unique".into());
                }
                if ids.len() > 16384 {
                    return Err("Tree exceeds the UI item limit".into());
                }
                validate(&item.children, depth + 1, ids)?;
            }
            Ok(())
        }
        if let Err(error) = validate(self.items, 0, &mut ids) {
            response.error = Some(error);
            return response;
        }
        self.state.selected.retain(|id| ids.contains(id));
        let mut visible = vec![];
        fn flatten<'a>(
            items: &'a [TreeItem],
            state: &TreeState,
            depth: usize,
            visible: &mut Vec<(&'a TreeItem, usize)>,
        ) {
            for item in items {
                visible.push((item, depth));
                if state.expanded.contains(&item.id) {
                    flatten(&item.children, state, depth + 1, visible);
                }
            }
        }
        flatten(self.items, self.state, 0, &mut visible);
        for (item, depth) in &visible {
            let mut options = TreeRowOptions::new(self.id.with(&item.id), &item.label);
            options.depth = *depth;
            options.icon = item.icon;
            options.color = item.color;
            options.detail = item.detail.as_deref();
            options.selected = self.state.selected.contains(&item.id);
            options.expanded =
                (!item.children.is_empty()).then(|| self.state.expanded.contains(&item.id));
            let result = tree_row(ui, options);
            response.rows.insert(item.id.clone(), result.response.rect);
            if result.toggle_requested {
                let expanded = if self.state.expanded.contains(&item.id) {
                    self.state.expanded.remove(&item.id);
                    false
                } else {
                    self.state.expanded.insert(item.id.clone());
                    true
                };
                response.events.push(TreeEvent::Expanded {
                    id: item.id.clone(),
                    expanded,
                });
            }
            if result.selection_requested {
                let modifiers = ui.input(|i| i.modifiers);
                if modifiers.shift {
                    let first = self
                        .state
                        .anchor
                        .as_ref()
                        .and_then(|a| visible.iter().position(|(item, _)| &item.id == a));
                    let last = visible.iter().position(|(i, _)| i.id == item.id);
                    if let (Some(first), Some(last)) = (first, last) {
                        self.state.selected = visible[first.min(last)..=first.max(last)]
                            .iter()
                            .map(|(i, _)| i.id.clone())
                            .collect();
                    } else {
                        self.state.selected = BTreeSet::from([item.id.clone()]);
                    }
                } else if modifiers.command {
                    if !self.state.selected.remove(&item.id) {
                        self.state.selected.insert(item.id.clone());
                    }
                    self.state.anchor = Some(item.id.clone());
                } else {
                    self.state.selected = BTreeSet::from([item.id.clone()]);
                    self.state.anchor = Some(item.id.clone());
                }
                response.events.push(TreeEvent::SelectionChanged {
                    selected: self.state.selected.clone(),
                    primary: item.id.clone(),
                });
            }
            if result.double_clicked() {
                response.events.push(TreeEvent::Activated(item.id.clone()));
            }
            if result.response.secondary_clicked() {
                response
                    .events
                    .push(TreeEvent::ContextRequested(item.id.clone()));
            }
        }
        response
    }
}
