//! Higher-level presets made from the public widgets and layouts.
//! Every pane is a caller-provided UI closure; no application backend is required.
use crate::{
    layout::{DockLayout, DockNode, DockResponse, PaneId},
    theme::{FontRole, tokens},
    widgets::{SliderRowOptions, property_section, slider_row},
};
use egui::{Color32, Id, Rect, Stroke, Ui, UiBuilder, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkbenchPreset {
    pub title: String,
    pub layout: DockLayout,
    pub header_height: f32,
    pub status_height: f32,
    pub margin: f32,
}
impl Default for WorkbenchPreset {
    fn default() -> Self {
        Self::gaea()
    }
}
impl WorkbenchPreset {
    pub fn gaea() -> Self {
        Self {
            title: "Node Workbench".into(),
            layout: DockLayout::new(DockNode::horizontal(
                0.83,
                DockNode::vertical(
                    0.5,
                    DockNode::pane("Viewport"),
                    DockNode::horizontal(
                        0.8,
                        DockNode::tabs(["Graph 1"]),
                        DockNode::tabs_bottom(["Terrain", "Build", "Stats", "Vars"]),
                    ),
                ),
                DockNode::tabs(["Properties", "Modifiers"]),
            )),
            header_height: 41.0,
            status_height: 20.0,
            margin: 6.0,
        }
    }
    pub fn graph_focused() -> Self {
        Self {
            layout: DockLayout::new(DockNode::horizontal(
                0.76,
                DockNode::tabs(["Graph 1"]),
                DockNode::vertical(
                    0.5,
                    DockNode::pane("Viewport"),
                    DockNode::tabs(["Properties", "Terrain"]),
                ),
            )),
            ..Self::gaea()
        }
    }
}
#[derive(Clone, Debug)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
}
impl MenuItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            enabled: true,
        }
    }
    pub fn shortcut(mut self, text: impl Into<String>) -> Self {
        self.shortcut = Some(text.into());
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
}
#[derive(Clone, Debug)]
pub struct Menu {
    pub label: String,
    pub items: Vec<MenuItem>,
}
impl Menu {
    pub fn new(label: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self {
            label: label.into(),
            items,
        }
    }
}
/// Flat top-level menus and command data; the host decides what commands do.
pub fn menu_bar(ui: &mut Ui, menus: &[Menu]) -> Vec<String> {
    let t = tokens(ui.ctx());
    let mut commands = vec![];
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
        ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
        ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        for menu in menus {
            ui.menu_button(
                egui::RichText::new(&menu.label).font(t.font(FontRole::Label)),
                |ui| {
                    ui.set_min_width(190.0);
                    for item in &menu.items {
                        if item.label == "—" {
                            ui.separator();
                            continue;
                        }
                        let mut text =
                            egui::RichText::new(&item.label).font(t.font(FontRole::Body));
                        if !item.enabled {
                            text = text.color(t.muted);
                        }
                        let button = egui::Button::new(text)
                            .frame(false)
                            .shortcut_text(item.shortcut.as_deref().unwrap_or(""));
                        if ui.add_enabled(item.enabled, button).clicked() {
                            commands.push(item.id.clone());
                            ui.close();
                        }
                    }
                },
            );
        }
    });
    commands
}
pub struct Workbench<'a> {
    preset: &'a mut WorkbenchPreset,
    menus: &'a [Menu],
    status: &'a str,
}
pub struct WorkbenchResponse {
    pub commands: Vec<String>,
    pub dock: DockResponse,
    pub header: Rect,
    pub status: Rect,
}
impl<'a> Workbench<'a> {
    pub fn new(preset: &'a mut WorkbenchPreset) -> Self {
        Self {
            preset,
            menus: &[],
            status: "",
        }
    }
    pub fn menus(mut self, menus: &'a [Menu]) -> Self {
        self.menus = menus;
        self
    }
    pub fn status(mut self, status: &'a str) -> Self {
        self.status = status;
        self
    }
    pub fn show(self, ui: &mut Ui, content: impl FnMut(&PaneId, &mut Ui)) -> WorkbenchResponse {
        let t = tokens(ui.ctx());
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, t.window);
        let header = Rect::from_min_size(
            all.min,
            vec2(all.width(), self.preset.header_height.clamp(24.0, 100.0)),
        );
        let status = Rect::from_min_max(
            pos2(
                all.left(),
                all.bottom() - self.preset.status_height.clamp(0.0, 60.0),
            ),
            all.max,
        );
        let margin = self.preset.margin.clamp(0.0, 30.0);
        let body = Rect::from_min_max(
            header.left_bottom() + vec2(margin, 2.0),
            status.right_top() - vec2(margin, 2.0),
        );
        let mut commands = vec![];
        ui.scope_builder(
            UiBuilder::new().max_rect(header.shrink2(vec2(12.0, 0.0))),
            |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        egui::RichText::new(&self.preset.title)
                            .font(t.font(FontRole::Title))
                            .color(t.accent),
                    );
                    ui.add_space(16.0);
                    commands = menu_bar(ui, self.menus);
                });
            },
        );
        ui.painter().text(
            status.left_center() + vec2(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            self.status,
            t.font(FontRole::Caption),
            t.muted,
        );
        let dock = self.preset.layout.show(ui, body, content);
        WorkbenchResponse {
            commands,
            dock,
            header,
            status,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
    Number(f64),
    Boolean(bool),
    Choice(usize),
    Text(String),
    Color(Color32),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PropertyKind {
    Number {
        min: f64,
        max: f64,
        step: f64,
        decimals: usize,
        logarithmic: bool,
    },
    Boolean,
    Choice(Vec<String>),
    Text,
    Color,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Property {
    pub id: String,
    pub label: String,
    pub value: PropertyValue,
    pub kind: PropertyKind,
    pub enabled: bool,
    pub color: Option<Color32>,
}
impl Property {
    pub fn number(
        id: impl Into<String>,
        label: impl Into<String>,
        value: f64,
        min: f64,
        max: f64,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: PropertyValue::Number(value),
            kind: PropertyKind::Number {
                min,
                max,
                step: 0.01,
                decimals: 2,
                logarithmic: false,
            },
            enabled: true,
            color: None,
        }
    }
    pub fn boolean(id: impl Into<String>, label: impl Into<String>, value: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: PropertyValue::Boolean(value),
            kind: PropertyKind::Boolean,
            enabled: true,
            color: None,
        }
    }
    pub fn choices(
        id: impl Into<String>,
        label: impl Into<String>,
        value: usize,
        choices: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: PropertyValue::Choice(value),
            kind: PropertyKind::Choice(choices.into_iter().map(Into::into).collect()),
            enabled: true,
            color: None,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PropertySection {
    pub id: String,
    pub title: String,
    pub fields: Vec<Property>,
    pub collapsible: bool,
}
impl PropertySection {
    pub fn new(id: impl Into<String>, title: impl Into<String>, fields: Vec<Property>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            fields,
            collapsible: false,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InspectorState {
    pub collapsed: BTreeSet<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyChange {
    pub id: String,
    pub value: PropertyValue,
}
pub struct Inspector<'a> {
    sections: &'a [PropertySection],
    state: &'a mut InspectorState,
}
impl<'a> Inspector<'a> {
    pub fn new(sections: &'a [PropertySection], state: &'a mut InspectorState) -> Self {
        Self { sections, state }
    }
    pub fn show(self, ui: &mut Ui) -> Vec<PropertyChange> {
        let mut changes = vec![];
        for section in self.sections {
            if section.collapsible {
                let mut open = !self.state.collapsed.contains(&section.id);
                crate::widgets::section_header(ui, &section.title, Some(&mut open));
                if open {
                    self.state.collapsed.remove(&section.id);
                } else {
                    self.state.collapsed.insert(section.id.clone());
                    continue;
                }
            }
            property_section(
                ui,
                if section.collapsible {
                    ""
                } else {
                    &section.title
                },
                |ui| {
                    for field in &section.fields {
                        ui.push_id(Id::new(&field.id), |ui| {
                            ui.add_enabled_ui(field.enabled, |ui| {
                                let mut value = field.value.clone();
                                let changed = match (&field.kind, &mut value) {
                                    (
                                        PropertyKind::Number {
                                            min,
                                            max,
                                            step,
                                            decimals,
                                            logarithmic,
                                        },
                                        PropertyValue::Number(value),
                                    ) => {
                                        let mut options =
                                            SliderRowOptions::new(&field.label, *min, *max)
                                                .step(*step)
                                                .decimals(*decimals)
                                                .logarithmic(*logarithmic);
                                        options.color = field.color;
                                        slider_row(ui, value, options).changed()
                                    }
                                    (PropertyKind::Boolean, PropertyValue::Boolean(value)) => {
                                        ui.checkbox(value, &field.label).changed()
                                    }
                                    (
                                        PropertyKind::Choice(choices),
                                        PropertyValue::Choice(value),
                                    ) => {
                                        let old = *value;
                                        ui.label(&field.label);
                                        egui::ComboBox::from_id_salt("choice")
                                            .selected_text(
                                                choices
                                                    .get(*value)
                                                    .map(String::as_str)
                                                    .unwrap_or("—"),
                                            )
                                            .show_ui(ui, |ui| {
                                                for (index, label) in choices.iter().enumerate() {
                                                    ui.selectable_value(value, index, label);
                                                }
                                            });
                                        old != *value
                                    }
                                    (PropertyKind::Text, PropertyValue::Text(value)) => {
                                        ui.label(&field.label);
                                        ui.text_edit_singleline(value).changed()
                                    }
                                    (PropertyKind::Color, PropertyValue::Color(value)) => {
                                        ui.label(&field.label);
                                        ui.color_edit_button_srgba(value).changed()
                                    }
                                    _ => {
                                        ui.add_enabled(false, egui::Label::new(&field.label));
                                        false
                                    }
                                };
                                if changed {
                                    changes.push(PropertyChange {
                                        id: field.id.clone(),
                                        value,
                                    });
                                }
                            });
                        });
                    }
                },
            );
            ui.add_space(8.0);
        }
        changes
    }
}
