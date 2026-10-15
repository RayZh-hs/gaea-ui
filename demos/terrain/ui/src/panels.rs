use crate::{GaeaApp, icons, theme};
use egui::{
    Align2, Color32, FontId, Key, Pos2, Rect, Sense, Stroke, StrokeKind, UiBuilder, Vec2, pos2,
    vec2,
};
use gaea_core::definition;
use serde_json::json;
use std::collections::BTreeSet;

impl GaeaApp {
    pub(super) fn header(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 0, theme::WINDOW);
        ui.painter().text(
            rect.min + vec2(15.0, 21.0),
            Align2::LEFT_CENTER,
            "GAEA",
            FontId::proportional(14.0),
            Color32::from_rgb(234, 207, 26),
        );
        let menus = Rect::from_min_max(
            rect.min + vec2(72.0, 0.0),
            pos2(rect.right() - 320.0, rect.bottom()),
        );
        ui.scope_builder(UiBuilder::new().max_rect(menus), |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
                ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                ui.spacing_mut().button_padding.x = 4.0;
                for (menu_index, menu) in [
                    "File", "Edit", "Graph", "Node", "Preview", "Project", "Tools", "Help",
                ]
                .into_iter()
                .enumerate()
                {
                    ui.allocate_space(vec2(
                        (76.0 + menu_index as f32 * 48.0 - ui.next_widget_position().x).max(0.0),
                        0.0,
                    ));
                    ui.menu_button(
                        egui::RichText::new(menu).size(11.0).color(theme::LIGHT),
                        |ui| {
                            ui.set_min_width(220.0);
                            let items: Vec<(&str, &str, &str)> = match menu {
                                "File" => vec![
                                    ("New", "file.new", "Ctrl+N"),
                                    ("Open…", "file.open", "Ctrl+O"),
                                    ("Save", "file.save", "Ctrl+S"),
                                    ("Save As…", "file.save_as", "Ctrl+Shift+S"),
                                    ("—", "", ""),
                                    ("Export RAW16…", "file.export_raw", ""),
                                    ("Export PGM16…", "file.export_pgm", ""),
                                    ("—", "", ""),
                                    ("Exit", "file.exit", ""),
                                ],
                                "Edit" => vec![
                                    ("Undo", "edit.undo", "Ctrl+Z"),
                                    ("Redo", "edit.redo", "Ctrl+Y"),
                                    ("—", "", ""),
                                    ("Cut", "edit.cut", "Ctrl+X"),
                                    ("Copy", "edit.copy", "Ctrl+C"),
                                    ("Paste", "edit.paste", "Ctrl+V"),
                                    ("Duplicate", "node.duplicate", "Ctrl+D"),
                                    ("Delete", "node.remove", "Del"),
                                    ("Select All", "edit.select_all", "Ctrl+A"),
                                ],
                                "Graph" => vec![
                                    ("Add Node…", "graph.add", "Tab"),
                                    ("Frame All", "graph.frame", "Home"),
                                    ("Create Group", "group.create", "Ctrl+G"),
                                    ("Add Note", "note.add", ""),
                                    ("New Graph Tab", "tab.add", ""),
                                    ("—", "", ""),
                                    ("Expanded Nodes", "graph.expanded", ""),
                                    ("Compact Nodes", "graph.compact", ""),
                                    ("Small Nodes", "graph.small", ""),
                                    ("Toggle Grid", "graph.grid", ""),
                                    ("Toggle Toolbox", "graph.toolbox", ""),
                                ],
                                "Node" => vec![
                                    ("Lock Preview", "preview.lock", "F"),
                                    ("Bypass", "node.bypass", "B"),
                                    ("Mark for Export", "node.export", "E"),
                                    ("Duplicate", "node.duplicate", "Ctrl+D"),
                                    ("Delete", "node.remove", "Del"),
                                    ("—", "", ""),
                                    ("Modifiers", "node.modifiers", ""),
                                    ("Create Group", "group.create", "Ctrl+G"),
                                ],
                                "Preview" => vec![
                                    ("2D Viewport", "preview.2d", ""),
                                    ("3D Viewport", "preview.3d", ""),
                                    ("Clay Render", "preview.clay", "2"),
                                    ("Realistic Render", "preview.realistic", "3"),
                                    ("Toggle Grid", "preview.grid", ""),
                                    ("Wireframe", "preview.wireframe", ""),
                                    ("Lock Preview", "preview.lock", "F"),
                                    ("Frame All", "preview.frame", ""),
                                ],
                                "Project" => vec![
                                    ("Build Settings", "project.settings", ""),
                                    ("Example Terrain", "project.demo", ""),
                                    ("New Graph Tab", "tab.add", ""),
                                    ("—", "", ""),
                                    ("Preview 128", "resolution.128", ""),
                                    ("Preview 256", "resolution.256", ""),
                                    ("Preview 512", "resolution.512", ""),
                                ],
                                "Tools" => vec![
                                    ("Node Tree", "view.tree", ""),
                                    ("Modifiers", "node.modifiers", ""),
                                    ("Build Settings", "project.settings", ""),
                                    ("Keyboard Shortcuts", "help.shortcuts", ""),
                                ],
                                _ => vec![
                                    ("Keyboard Shortcuts", "help.shortcuts", ""),
                                    ("About Gaea Node System", "help.about", ""),
                                ],
                            };
                            for (label, command, shortcut) in items {
                                if command.is_empty() {
                                    ui.separator();
                                    continue;
                                }
                                if ui
                                    .add(egui::Button::new(label).shortcut_text(shortcut))
                                    .clicked()
                                {
                                    self.menu_action(command);
                                    ui.close();
                                }
                            }
                        },
                    );
                }
            });
        });
        let title_x = (menus.left() + 392.0)
            .min(rect.right() - 405.0)
            .max(rect.left() + 464.0);
        let title = Rect::from_min_size(pos2(title_x, rect.top() + 6.0), vec2(266.0, 29.0));
        ui.painter().rect_filled(title, 2, Color32::from_gray(40));
        ui.painter().text(
            title.min + vec2(11.0, 15.0),
            Align2::LEFT_CENTER,
            res_label(self.session.project.settings.resolution),
            FontId::proportional(9.0),
            theme::color("Primitive"),
        );
        ui.painter().text(
            title.min + vec2(33.0, 15.0),
            Align2::LEFT_CENTER,
            &self.session.project.name,
            FontId::monospace(11.0),
            theme::TEXT,
        );
        let save = Rect::from_min_size(
            pos2(title.right() - 67.0, title.top() + 3.0),
            vec2(24.0, 23.0),
        );
        if icon_button(ui, save, "save", "Save project", theme::TEXT).clicked() {
            self.menu_action("file.save");
        }
        let autosave = Rect::from_min_size(
            pos2(title.right() - 39.0, title.top() + 3.0),
            vec2(24.0, 23.0),
        );
        if icon_button(ui, autosave, "clock", "Save As", theme::TEXT).clicked() {
            self.menu_action("file.save_as");
        }
        let undo = Rect::from_min_size(
            pos2(title.right() + 9.0, title.top() + 2.0),
            vec2(25.0, 24.0),
        );
        if icon_button(ui, undo, "undo", "Undo", theme::MUTED).clicked() {
            self.queue("edit.undo", json!({}));
        }
        let version = Rect::from_min_size(
            pos2(rect.right() - 223.0, rect.top() + 10.0),
            vec2(130.0, 22.0),
        );
        ui.painter().rect_stroke(
            version,
            1,
            Stroke::new(1.0, Color32::from_gray(45)),
            StrokeKind::Inside,
        );
        ui.painter().text(
            version.center(),
            Align2::CENTER_CENTER,
            "Gaea Node System 0.1",
            FontId::proportional(9.0),
            theme::TEXT,
        );
        for (offset, glyph, tip) in [
            (76.0, "minus", "Minimize"),
            (49.0, "frame", "Maximize"),
            (20.0, "close", "Close"),
        ] {
            let r = Rect::from_center_size(
                pos2(rect.right() - offset, rect.center().y),
                vec2(23.0, 23.0),
            );
            if icon_button(
                ui,
                r,
                glyph,
                tip,
                if glyph == "close" {
                    Color32::from_rgb(130, 60, 60)
                } else {
                    theme::MUTED
                },
            )
            .clicked()
            {
                ui.ctx().send_viewport_cmd(match glyph {
                    "minus" => egui::ViewportCommand::Minimized(true),
                    "frame" => egui::ViewportCommand::Maximized(
                        !ui.input(|i| i.viewport().maximized.unwrap_or(false)),
                    ),
                    _ => egui::ViewportCommand::Close,
                });
            }
        }
    }
    pub(super) fn viewport(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 4, Color32::BLACK);
        ui.painter()
            .rect_stroke(rect, 4, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let controls = Rect::from_min_max(
            pos2(rect.right() - 38.0, rect.top() + 1.0),
            rect.max - vec2(1.0, 1.0),
        );
        let content = Rect::from_min_max(
            rect.min + Vec2::splat(2.0),
            pos2(controls.left() - 2.0, rect.bottom() - 2.0),
        );
        self.layout.insert("terrain".into(), content);
        ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
            crate::terrain_view::show(
                ui,
                self.evaluation.as_ref().map(|e| &e.field),
                &mut self.terrain_state,
            );
        });
        ui.painter().rect_filled(controls, 3, theme::TILE);
        let res = Rect::from_min_size(controls.min + vec2(1.0, 5.0), vec2(35.0, 30.0));
        ui.painter().text(
            res.center(),
            Align2::CENTER_CENTER,
            res_label(self.session.project.settings.resolution),
            FontId::proportional(10.0),
            theme::color("Primitive"),
        );
        if ui
            .interact(res, ui.id().with("resolution"), Sense::click())
            .on_hover_text("Preview resolution")
            .clicked()
        {
            self.inspect_tab = 2;
        }
        let mut y = controls.top() + 43.0;
        for (glyph, tip, command, color) in [
            ("sun", "Lighting Options", "preview.clay", theme::MUTED),
            (
                "clock",
                "2D / 3D viewport",
                "preview.toggle",
                theme::color("Primitive"),
            ),
            ("grid", "Toggle viewport grid", "preview.grid", theme::MUTED),
            ("frame", "Frame terrain", "preview.frame", theme::MUTED),
        ] {
            let r = Rect::from_min_size(pos2(controls.left() + 3.0, y), vec2(30.0, 31.0));
            if icon_button(ui, r, glyph, tip, color).clicked() {
                self.menu_action(command);
            }
            y += 34.0;
        }
        let r = Rect::from_min_size(
            pos2(controls.left() + 3.0, controls.bottom() - 34.0),
            vec2(30.0, 28.0),
        );
        let response = icon_button(ui, r, "menu", "Viewport options", theme::MUTED);
        response.context_menu(|ui| {
            for (label, cmd) in [
                ("2D Viewport", "preview.2d"),
                ("Clay Render", "preview.clay"),
                ("Wireframe", "preview.wireframe"),
                ("Toggle Grid", "preview.grid"),
            ] {
                if ui.button(label).clicked() {
                    self.menu_action(cmd);
                    ui.close();
                }
            }
        });
        if let Some(error) = &self.error {
            ui.painter().text(
                content.left_bottom() + vec2(12.0, -14.0),
                Align2::LEFT_BOTTOM,
                error,
                FontId::proportional(11.0),
                Color32::from_rgb(186, 133, 105),
            );
        }
        if self.locked {
            let r = Rect::from_min_size(content.min + vec2(12.0, 12.0), vec2(19.0, 18.0));
            icons::small(ui.painter(), r.center(), "lock", theme::GOLD);
        }
    }
    pub(super) fn graph_toolbar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 4, theme::TILE);
        ui.painter()
            .rect_stroke(rect, 4, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let mut y = rect.top() + 7.0;
        for (glyph, tip, command) in [
            ("chevron", "Toggle data view", "view.tree"),
            ("grid", "Node Tree", "view.tree"),
            ("graph", "Add node", "graph.add"),
            ("clock", "Build Settings", "project.settings"),
        ] {
            let r = Rect::from_min_size(pos2(rect.left() + 3.0, y), vec2(30.0, 34.0));
            if icon_button(ui, r, glyph, tip, theme::MUTED).clicked() {
                self.menu_action(command);
            }
            y += 41.0;
        }
        for (i, (glyph, tip, command)) in [
            ("undo", "Frame graph", "graph.frame"),
            ("clock", "Modifiers", "node.modifiers"),
            ("lock", "Lock Preview", "preview.lock"),
            ("menu", "Graph options", "graph.add"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Rect::from_min_size(
                pos2(
                    rect.left() + 3.0,
                    rect.bottom() - 33.0 - (3 - i) as f32 * 37.0,
                ),
                vec2(30.0, 28.0),
            );
            if icon_button(
                ui,
                r,
                glyph,
                tip,
                if glyph == "lock" && self.locked {
                    theme::GOLD
                } else {
                    theme::MUTED
                },
            )
            .clicked()
            {
                self.menu_action(command);
            }
        }
    }
    pub(super) fn data_view(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 4, theme::GRAPH);
        ui.painter().rect_stroke(
            rect,
            4,
            Stroke::new(1.0, Color32::from_rgb(69, 60, 81)),
            StrokeKind::Inside,
        );
        let header =
            Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(rect.width() - 12.0, 33.0));
        ui.painter().rect_filled(header, 3, theme::TILE);
        if icon_button(
            ui,
            Rect::from_center_size(header.min + vec2(14.0, 17.0), vec2(24.0, 25.0)),
            "frame",
            "Frame selected nodes",
            theme::color("Primitive"),
        )
        .clicked()
        {
            self.frame_next = true;
        }
        if icon_button(
            ui,
            Rect::from_center_size(header.min + vec2(39.0, 17.0), vec2(24.0, 25.0)),
            "frame",
            "Clear node selection",
            theme::color("Output"),
        )
        .clicked()
        {
            self.selected.clear();
        }
        icons::small(
            ui.painter(),
            header.right_center() - vec2(15.0, 0.0),
            "down",
            theme::MUTED,
        );
        let body = Rect::from_min_max(
            header.left_bottom() + vec2(5.0, 7.0),
            pos2(rect.right() - 7.0, rect.bottom() - 31.0),
        );
        ui.scope_builder(UiBuilder::new().max_rect(body),|ui|{
            egui::ScrollArea::vertical().id_salt(("data-view",self.data_tab)).show(ui,|ui|{
                ui.set_width(body.width()-5.0);
                match self.data_tab {
                    0=>{
                        use gaea_ui::{tree::{TreeItem,TreeView,TreeEvent},icons::Glyph};
                        let items:Vec<_>=self.session.project.tabs.iter().map(|tab| {
                            let mut parent=TreeItem::new(format!("tab:{}",tab.id),&tab.name);
                            parent.children=self.session.project.nodes.iter().filter(|n|n.tab==tab.id).map(|node| {
                                let mut item=TreeItem::new(node.id.to_string(),&node.name);
                                if let Some(def)=definition(&node.kind){item.icon=Some(Glyph::from_name(&node.kind));item.color=Some(theme::color(def.category));}
                                item
                            }).collect();
                            parent
                        }).collect();
                        self.suite_tree.selected=self.selected.iter().map(u64::to_string).collect();
                        let response=TreeView::new("terrain-tree",&items,&mut self.suite_tree).show(ui);
                        for event in response.events {
                            if let TreeEvent::SelectionChanged{selected,..}=event {
                                self.selected=selected.iter().filter_map(|s|s.parse::<u64>().ok()).collect();
                                if let Some(node)=self.selected_node(){self.active_tab=node.tab;}
                                if !self.locked{self.dirty=true;}
                            }
                        }
                    }
                    1=>{
                        section_title(ui,"Build");
                        ui.label(egui::RichText::new("Preview resolution").size(10.0));
                        ui.horizontal(|ui|{for resolution in [128usize,256,512,1024]{if ui.selectable_label(self.session.project.settings.resolution==resolution,resolution.to_string()).clicked(){self.queue("project.settings",json!({"resolution":resolution}));}}});
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("Marked for export").size(11.0).color(theme::LIGHT));
                        let marked:Vec<_>=self.session.project.nodes.iter().filter(|n|n.exporting).cloned().collect();
                        if marked.is_empty(){ui.label(egui::RichText::new("Press E on a selected node to mark it for export.").size(10.0).color(theme::MUTED));}
                        for node in marked{ui.horizontal(|ui|{ui.label(&node.name);if ui.small_button("Preview").clicked(){self.selected=BTreeSet::from([node.id]);self.locked=false;self.preview_port="Out".into();self.dirty=true;}});}
                        ui.add_space(15.0);
                        if ui.button("Build preview").clicked(){self.dirty=true;}
                        ui.add_space(8.0);
                        ui.add_enabled_ui(self.evaluation.is_some()&&self.error.is_none(),|ui|{if ui.button("Export RAW16…").clicked(){self.menu_action("file.export_raw");}
 if ui.button("Export PGM16…").clicked(){self.menu_action("file.export_pgm");}});
                        ui.add_space(10.0);ui.label(egui::RichText::new("Exports the preview output and a JSON block-range mapping sidecar.").size(10.0).color(theme::MUTED));
                    }
                    2=>{
                        section_title(ui,"Statistics");
                        if let Some(evaluation)=&self.evaluation{
                            let min=evaluation.field.data.iter().copied().fold(f32::INFINITY,f32::min);
                            let max=evaluation.field.data.iter().copied().fold(f32::NEG_INFINITY,f32::max);
                            let settings=&self.session.project.settings;
                            let block=|v:f32|settings.min_y as f32+v*(settings.max_y-settings.min_y-1)as f32;
                            for(label,value)in[("Resolution",format!("{} × {}",evaluation.field.width,evaluation.field.height)),("Minimum",format!("{min:.6}")),("Maximum",format!("{max:.6}")),("Range",format!("{:.6}",max-min)),("Block minimum",format!("{:.0}",block(min))),("Block maximum",format!("{:.0}",block(max))),("Compute",format!("{:.2} ms",evaluation.elapsed_ms)),("Cache hits",evaluation.cache_hits.to_string()),("Field memory",format!("{} KiB",evaluation.field.data.len()*4/1024))]{ui.horizontal(|ui|{ui.label(egui::RichText::new(label).size(11.0).color(theme::TEXT));ui.label(egui::RichText::new(value).size(11.0).color(theme::LIGHT));});}
                        }else{ui.label("No evaluated terrain.");}
                        ui.add_space(14.0);section_title(ui,"Graph");
                        ui.label(format!("{} nodes · {} connections",self.session.project.nodes.len(),self.session.project.edges.len()));
                        if let Some(node)=self.selected_node(){ui.label(format!("Selected: {} #{}",node.kind,node.id));ui.label(format!("{} · {} modifiers",if node.bypassed{"Bypassed"}else{"Enabled"},node.modifiers.len()));}
                        if let Some(error)=&self.error{ui.colored_label(theme::color("Simulate"),error);}
                    }
                    _=>{
                        section_title(ui,"Node parameters");
                        ui.label(egui::RichText::new("Editable scalar parameters of the selected node.").size(10.0).color(theme::MUTED));
                        ui.add_space(8.0);
                        if let Some(node)=self.selected_node().cloned(){
                            ui.label(egui::RichText::new(&node.name).color(theme::LIGHT));
                            if let Some(def)=definition(&node.kind){for param in def.params{let mut value=*node.params.get(param.key).unwrap_or(&param.default);ui.horizontal(|ui|{ui.label(egui::RichText::new(param.key).size(10.0));let response=ui.add(egui::DragValue::new(&mut value).range(param.min..=param.max).speed(param.step).max_decimals(if param.step>=1.0{0}else{4}));if response.changed(){self.queue("node.set_param",json!({"id":node.id,"key":param.key,"value":if param.step>=1.0{value.round()}else{value}}));}});}}
                        }else{ui.label("Select a node to edit its parameters.");}
                    }
                }
            });
        });
        for (index, label) in ["Terrain", "Build", "Stats", "Vars"]
            .into_iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                pos2(
                    rect.left() + 5.0 + index as f32 * (rect.width() - 10.0) / 4.0,
                    rect.bottom() - 24.0,
                ),
                vec2((rect.width() - 10.0) / 4.0, 24.0),
            );
            self.layout
                .insert(format!("data_tab_{}", label.to_lowercase()), r);
            let response = ui.interact(r, ui.id().with(("data-tab", index)), Sense::click());
            if index == self.data_tab {
                ui.painter().rect_filled(r, 3, theme::GRAPH);
                ui.painter().line_segment(
                    [r.left_top(), r.right_top()],
                    Stroke::new(1.0, Color32::from_rgb(94, 78, 108)),
                );
            }
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(10.0),
                if index == self.data_tab {
                    theme::LIGHT
                } else {
                    theme::MUTED
                },
            );
            if response.clicked() {
                self.data_tab = index;
            }
        }
    }
    pub(super) fn properties(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 4, theme::GRAPH);
        ui.painter()
            .rect_stroke(rect, 4, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
        let node = self.selected_node().cloned();
        let header =
            Rect::from_min_size(rect.min + vec2(7.0, 4.0), vec2(rect.width() - 14.0, 35.0));
        ui.painter().rect_filled(header, 3, theme::TILE);
        if let Some(node) = &node {
            let color = definition(&node.kind)
                .map(|d| Color32::from_rgb(d.color[0], d.color[1], d.color[2]))
                .unwrap_or(theme::TEXT);
            icons::category(
                ui.painter(),
                header.min + vec2(18.0, 17.0),
                16.0,
                &node.kind,
                color,
            );
            ui.painter().text(
                header.min + vec2(35.0, 17.0),
                Align2::LEFT_CENTER,
                &node.name,
                FontId::proportional(12.0),
                theme::LIGHT,
            );
        } else {
            ui.painter().text(
                header.min + vec2(13.0, 17.0),
                Align2::LEFT_CENTER,
                "Properties",
                FontId::proportional(12.0),
                theme::TEXT,
            );
        }
        if icon_button(
            ui,
            Rect::from_center_size(header.right_center() - vec2(16.0, 0.0), vec2(24.0, 25.0)),
            "menu",
            "Property options",
            theme::MUTED,
        )
        .clicked()
        {
            self.show_modifiers = !self.show_modifiers;
        }
        let footer = Rect::from_min_max(
            pos2(rect.left() + 7.0, rect.bottom() - 39.0),
            rect.max - vec2(7.0, 7.0),
        );
        let scroll = Rect::from_min_max(
            pos2(rect.left() + 8.0, header.bottom() + 5.0),
            pos2(rect.right() - 8.0, footer.top() - 7.0),
        );
        ui.scope_builder(UiBuilder::new().max_rect(scroll),|ui|{
            egui::ScrollArea::vertical().id_salt("properties").show(ui,|ui|{
                ui.set_width(scroll.width()-7.0);
                if self.inspect_tab==2{self.settings_panel(ui);return;}
                if let Some(node)=&node{
                    let Some(def)=definition(&node.kind)else{return;};
                    let color=Color32::from_rgb(def.color[0],def.color[1],def.color[2]);
                    let(r,response)=ui.allocate_exact_size(vec2(ui.available_width(),29.0),Sense::click());ui.painter().rect_filled(r,2,theme::TILE);icons::small(ui.painter(),r.min+vec2(15.0,14.0),"graph",theme::color("Utility"));ui.painter().text(r.min+vec2(30.0,14.0),Align2::LEFT_CENTER,if self.show_modifiers{"Modifiers"}else{"Toggle Gizmo"},FontId::proportional(10.0),theme::TEXT);if response.clicked(){self.show_modifiers = !self.show_modifiers;}
                    ui.add_space(7.0);
                    if self.show_modifiers{self.modifier_panel(ui,node);return;}
                    let heading=match node.kind.as_str(){"Perlin"=>"Noise","Mountain"=>"Mountain","Erosion2"=>"General","Combine"=>"Combine","Height"=>"Height","Slope"=>"Slope",_=>def.name};
                    if node.kind == "Perlin" {
                        for (name, keys, palette) in [
                            ("Noise",vec!["type","scale","octaves","gain","height","seed"],0),
                            ("Warp",vec!["warp_type","warp_frequency","warp_amplitude","warp_octaves"],2),
                            ("Transform",vec!["scale_x","scale_y","offset_x","offset_y"],1),
                        ] {
                            let params = keys.iter().filter_map(|key|def.params.iter().find(|param|param.key==*key)).collect();
                            self.property_group(ui,node,name,params,palette);
                        }
                    } else {
                        self.property_group(ui,node,heading,def.params.iter().collect(),0);
                    }
                    ui.add_space(9.0);
                    if !node.modifiers.is_empty(){egui::Frame::new().fill(theme::SECTION).inner_margin(13).show(ui,|ui|{section_title(ui,"Modifiers");for(index,modifier)in node.modifiers.iter().enumerate(){ui.horizontal(|ui|{let mut enabled=modifier.enabled;if ui.checkbox(&mut enabled,&modifier.kind).changed(){self.queue("modifier.set",json!({"id":node.id,"index":index,"enabled":enabled}));}ui.label(format!("{:0.2}",modifier.value));});}});}
                    egui::CollapsingHeader::new("Node").default_open(false).show(ui,|ui|{
                        let mut name=node.name.clone();if ui.text_edit_singleline(&mut name).changed()&&!name.trim().is_empty(){self.queue("node.rename",json!({"id":node.id,"name":name}));}
                        let mut bypass=node.bypassed;if ui.checkbox(&mut bypass,"Bypass").changed(){self.queue("node.bypass",json!({"id":node.id,"value":bypass}));}
                        let mut exporting=node.exporting;if ui.checkbox(&mut exporting,"Mark for export").changed(){self.queue("node.export",json!({"id":node.id,"value":exporting}));}
                        ui.label(egui::RichText::new(format!("{} · #{}",def.name,node.id)).size(10.0).color(color));
                    });
                }else{ui.add_space(25.0);ui.label("Select a node to edit its properties.");}
            });
        });
        let icons = [
            ("plus", "Add Modifier", "node.modifiers"),
            ("graph", "Properties", "node.properties"),
            ("grid", "Build Settings", "project.settings"),
            ("down", "Export Heightmap", "file.export_raw"),
            ("frame", "Frame Graph", "graph.frame"),
        ];
        for (i, (glyph, tip, cmd)) in icons.into_iter().enumerate() {
            let r = Rect::from_min_size(footer.min + vec2(i as f32 * 42.0, 0.0), vec2(36.0, 31.0));
            ui.painter().rect_filled(r, 3, theme::TILE);
            if icon_button(ui, r, glyph, tip, theme::MUTED).clicked() {
                self.menu_action(cmd);
            }
        }
    }
    fn property_group(
        &mut self,
        ui: &mut egui::Ui,
        node: &gaea_core::Node,
        title: &str,
        params: Vec<&gaea_core::ParamDef>,
        palette: usize,
    ) {
        let width = ui.available_width();
        egui::Frame::new()
            .fill(theme::SECTION)
            .inner_margin(10)
            .corner_radius(2)
            .show(ui, |ui| {
                ui.set_width(width - 20.0);
                ui.spacing_mut().item_spacing.y = 1.0;
                section_title(ui, title);
                let mut ordinal = if node.kind == "Perlin" {
                    match title {
                        "Warp" => 6,
                        "Transform" => 10,
                        _ => 0,
                    }
                } else {
                    0
                };
                for param in params.iter() {
                    let mut value = *node.params.get(param.key).unwrap_or(&param.default);
                    let label = match param.key {
                        "warp_type" => "Type",
                        "warp_frequency" => "Frequency",
                        "warp_amplitude" => "Amplitude",
                        "warp_octaves" => "Octaves",
                        "offset_x" => "X",
                        "offset_y" => "Y",
                        _ => param.label,
                    };
                    if !param.choices.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add_space(16.0);
                            ui.label(egui::RichText::new(label).size(10.0));
                            let width = (ui.available_width() / param.choices.len().max(1) as f32
                                - 3.0)
                                .max(22.0);
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for (i, label) in param.choices.iter().enumerate() {
                                let response = ui.add_sized(
                                    vec2(width, 23.0),
                                    egui::Button::new(egui::RichText::new(*label).size(10.0))
                                        .fill(if value as usize == i {
                                            Color32::from_gray(67)
                                        } else {
                                            theme::GRAPH
                                        })
                                        .stroke(Stroke::NONE),
                                );
                                if response.clicked() {
                                    self.queue(
                                        "node.set_param",
                                        json!({"id":node.id,"key":param.key,"value":i}),
                                    );
                                }
                            }
                        });
                        ui.add_space(7.0);
                        ordinal += 1;
                        continue;
                    }
                    if param.key == "seed" {
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.add_space(45.0);
                            ui.label(egui::RichText::new("Seed").size(10.0));
                            let response = ui.add_sized(
                                vec2(137.0, 22.0),
                                egui::DragValue::new(&mut value)
                                    .range(param.min..=param.max)
                                    .speed(1.0)
                                    .max_decimals(0),
                            );
                            if response.changed() {
                                self.queue(
                                    "node.set_param",
                                    json!({"id":node.id,"key":param.key,"value":value.round()}),
                                );
                            }
                            let (random_rect, random_response) =
                                ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                            icons::small(ui.painter(), random_rect.center(), "random", theme::TEXT);
                            if random_response.on_hover_text("Randomize seed").clicked() {
                                let random = std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .map(|d| d.subsec_nanos() as f64)
                                    .unwrap_or(42.0)
                                    % param.max.max(1.0);
                                self.queue(
                                    "node.set_param",
                                    json!({"id":node.id,"key":param.key,"value":random.round()}),
                                );
                            }
                        });
                        continue;
                    }
                    if parameter_row(
                        ui,
                        label,
                        &mut value,
                        param.min,
                        param.max,
                        param.step,
                        parameter_palette(ordinal, palette),
                    )
                    .changed()
                    {
                        self.queue(
                            "node.set_param",
                            json!({"id":node.id,"key":param.key,"value":value}),
                        );
                    }
                    ordinal += 1;
                    ui.add_space(5.0);
                }
                if params.is_empty() {
                    ui.label(
                        egui::RichText::new("Pass the terrain to a heightmap export.")
                            .size(11.0)
                            .color(theme::TEXT),
                    );
                }
                ui.add_space(5.0);
            });
        ui.add_space(8.0);
    }
    fn modifier_panel(&mut self, ui: &mut egui::Ui, node: &gaea_core::Node) {
        section_title(ui, "Modifiers");
        for (index, modifier) in node.modifiers.iter().enumerate() {
            egui::Frame::new()
                .fill(theme::SECTION)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut enabled = modifier.enabled;
                        if ui.checkbox(&mut enabled, &modifier.kind).changed() {
                            self.queue(
                                "modifier.set",
                                json!({"id":node.id,"index":index,"enabled":enabled}),
                            );
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text("Remove modifier")
                            .clicked()
                        {
                            self.queue("modifier.remove", json!({"id":node.id,"index":index}));
                        }
                    });
                    let mut value = modifier.value;
                    if parameter_row(
                        ui,
                        "Amount",
                        &mut value,
                        0.0,
                        1.0,
                        0.01,
                        theme::color("Modify"),
                    )
                    .changed()
                    {
                        self.queue(
                            "modifier.set",
                            json!({"id":node.id,"index":index,"value":value}),
                        );
                    }
                });
            ui.add_space(5.0);
        }
        ui.menu_button("+ Add Modifier", |ui| {
            for kind in ["Clamp", "Invert", "Autolevel", "Blur", "Height", "Shaper"] {
                if ui.button(kind).clicked() {
                    self.queue("modifier.add", json!({"id":node.id,"kind":kind}));
                    ui.close();
                }
            }
        });
        ui.add_space(15.0);
        ui.label(
            egui::RichText::new("Modifiers process a node's output in stack order.")
                .size(10.0)
                .color(theme::MUTED),
        );
    }
    fn settings_panel(&mut self, ui: &mut egui::Ui) {
        section_title(ui, "Build Settings");
        let settings = self.session.project.settings.clone();
        ui.label("Preview resolution");
        ui.horizontal(|ui| {
            for res in [64usize, 128, 256, 512] {
                if ui
                    .selectable_label(settings.resolution == res, res.to_string())
                    .clicked()
                {
                    self.queue("project.settings", json!({"resolution":res}));
                }
            }
        });
        ui.add_space(18.0);
        section_title(ui, "Minecraft Terrain");
        for (label, key, current, min, max, step) in [
            (
                "World Size",
                "world_size",
                settings.world_size,
                16.0,
                65536.0,
                1.0,
            ),
            (
                "Minimum Y",
                "min_y",
                settings.min_y as f64,
                -2048.0,
                (settings.max_y - 1) as f64,
                1.0,
            ),
            (
                "Maximum Y",
                "max_y",
                settings.max_y as f64,
                (settings.min_y + 1) as f64,
                2048.0,
                1.0,
            ),
            (
                "Sea Level",
                "sea_level",
                settings.sea_level as f64,
                settings.min_y as f64,
                (settings.max_y - 1) as f64,
                1.0,
            ),
        ] {
            let mut value = current;
            if parameter_row(
                ui,
                label,
                &mut value,
                min,
                max,
                step,
                theme::color("Modify"),
            )
            .changed()
            {
                self.queue("project.settings", json!({key:value}));
            }
            ui.add_space(8.0);
        }
        ui.add_space(13.0);
        ui.label(egui::RichText::new("Maximum Y is exclusive. RAW16 uses little-endian samples; PGM16 uses big-endian samples. Heightmaps map the selected block range without writing Minecraft chunks.").size(10.0).color(theme::TEXT));
    }
    pub(super) fn status_bar(&self, ui: &egui::Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 0, theme::WINDOW);
        ui.painter().text(
            rect.left_center() + vec2(9.0, 0.0),
            Align2::LEFT_CENTER,
            &self.status,
            FontId::proportional(10.0),
            if self.error.is_some() {
                Color32::from_rgb(190, 139, 103)
            } else {
                theme::TEXT
            },
        );
        ui.painter().text(
            rect.right_center() - vec2(15.0, 0.0),
            Align2::RIGHT_CENTER,
            format!(
                "{}  /  {}    {} × {}",
                self.session.project.nodes.len(),
                self.session.project.edges.len(),
                self.session.project.settings.resolution,
                self.session.project.settings.resolution
            ),
            FontId::monospace(9.0),
            Color32::from_rgb(64, 151, 158),
        );
    }
    pub(super) fn graph_context(&mut self, ctx: &egui::Context) {
        let Some(position) = self.graph_menu else {
            return;
        };
        let screen = ctx.content_rect();
        let position = pos2(
            position.x.min(screen.right() - 225.0),
            position.y.min(screen.bottom() - 350.0).max(screen.top()),
        );
        let mut close = false;
        egui::Area::new("graph-context-menu".into())
            .order(egui::Order::Foreground)
            .fixed_pos(position)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(210.0);
                    let items = if self.context_node.is_some() {
                        vec![
                            ("Lock Preview", "preview.lock", "F"),
                            ("Bypass", "node.bypass", "B"),
                            ("Mark for Export", "node.export", "E"),
                            ("Duplicate", "node.duplicate", "Ctrl+D"),
                            ("Copy", "edit.copy", "Ctrl+C"),
                            ("Cut", "edit.cut", "Ctrl+X"),
                            ("Create Group", "group.create", "Ctrl+G"),
                            ("Modifiers", "node.modifiers", ""),
                            ("Delete", "node.remove", "Delete"),
                        ]
                    } else {
                        vec![
                            ("Add Node…", "graph.add", "Tab"),
                            ("Paste", "edit.paste", "Ctrl+V"),
                            ("Add Note", "note.add", ""),
                            ("Create Group", "group.create", "Ctrl+G"),
                            ("Frame All", "graph.frame", "Home"),
                            ("Small Nodes", "graph.small", ""),
                            ("Expanded Nodes", "graph.expanded", ""),
                            ("Compact Nodes", "graph.compact", ""),
                            ("Toggle Grid", "graph.grid", ""),
                        ]
                    };
                    for (label, cmd, shortcut) in items {
                        if ui
                            .add(egui::Button::new(label).shortcut_text(shortcut))
                            .clicked()
                        {
                            self.menu_action(cmd);
                            close = true;
                        }
                    }
                });
            });
        if close || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.graph_menu = None;
        }
    }
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if self.help {
            let mut open = true;
            egui::Window::new("Gaea Node System").open(&mut open).resizable(false).show(ctx,|ui|{ui.label("Independent native Rust terrain graph workbench");ui.add_space(10.0);for(action,key)in[("Find / add a node","Tab or double-click graph"),("Lock / unlock preview","F"),("Bypass selected","B"),("Mark node for export","E"),("Copy / Paste / Duplicate","Ctrl+C / Ctrl+V / Ctrl+D"),("Group selected nodes","Ctrl+G"),("Frame graph","Home"),("Pan graph","Middle-drag / Space-drag"),("Zoom graph","Wheel"),("Wire ports","Drag port to port"),("Node drop insertion","Drop an unconnected node on a wire"),("Connection portal","Double-click a wire"),("Disconnect wire","Alt-click wire")]{ui.horizontal(|ui|{ui.label(action);ui.label(egui::RichText::new(key).color(theme::LIGHT));});}ui.add_space(10.0);ui.label(egui::RichText::new("UI reconstructed from observed layout and measured styles. Terrain algorithms are independent approximations. No vendor code or artwork is included.").size(10.0));});
            self.help = open;
        }
        if let Some((id, mut text)) = self.note_editor.take() {
            let mut keep = true;
            egui::Window::new("Note")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .desired_width(300.0)
                            .desired_rows(5),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            self.queue("note.set", json!({"id":id,"text":text}));
                            keep = false;
                        }
                        if ui.button("Delete").clicked() {
                            self.queue("note.remove", json!({"id":id}));
                            keep = false;
                        }
                        if ui.button("Cancel").clicked() {
                            keep = false;
                        }
                    });
                });
            if keep {
                self.note_editor = Some((id, text));
            }
        }
    }
    pub(super) fn handle_keys(&mut self, ctx: &egui::Context) {
        if self.search.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let keys = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|event| {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = event
                    {
                        Some((*key, *modifiers))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        });
        for (key, mods) in keys {
            let command = if mods.command {
                match key {
                    Key::N => Some("file.new"),
                    Key::O => Some("file.open"),
                    Key::S => Some(if mods.shift {
                        "file.save_as"
                    } else {
                        "file.save"
                    }),
                    Key::Z => Some(if mods.shift { "edit.redo" } else { "edit.undo" }),
                    Key::Y => Some("edit.redo"),
                    Key::C => Some("edit.copy"),
                    Key::X => Some("edit.cut"),
                    Key::V => Some("edit.paste"),
                    Key::D => Some("node.duplicate"),
                    Key::A => Some("edit.select_all"),
                    Key::G => Some("group.create"),
                    _ => None,
                }
            } else {
                match key {
                    Key::Tab => Some("graph.add"),
                    Key::F => Some("preview.lock"),
                    Key::B => Some("node.bypass"),
                    Key::E => Some("node.export"),
                    Key::Delete | Key::Backspace => Some("node.remove"),
                    Key::Home => Some("graph.frame"),
                    Key::Num2 => Some("preview.clay"),
                    Key::Num3 => Some("preview.realistic"),
                    Key::Escape => {
                        self.graph_menu = None;
                        self.suite_graph.cancel_gesture();
                        None
                    }
                    _ => None,
                }
            };
            if let Some(command) = command {
                self.menu_action(command);
            }
        }
    }
    pub(super) fn menu_action(&mut self, command: &str) {
        let ids: Vec<_> = self.selected.iter().copied().collect();
        match command {
            "file.new" => {
                self.project_path = None;
                self.queue("project.new", json!({}));
            }
            "file.open" => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Gaea Node System", &["json", "terrain"])
                    .pick_file()
                {
                    match std::fs::read_to_string(&path) {
                        Ok(text) => match self.dispatch("project.open", json!({"json":text})) {
                            Ok(_) => {
                                self.project_path = Some(path);
                            }
                            Err(error) => self.status = error,
                        },
                        Err(error) => self.status = error.to_string(),
                    }
                }
            }
            "file.save" | "file.save_as" => {
                let path = if command == "file.save" {
                    self.project_path.clone()
                } else {
                    None
                }
                .or_else(|| {
                    rfd::FileDialog::new()
                        .add_filter("Gaea Node System", &["json"])
                        .set_file_name(format!("{}.gaea.json", self.session.project.name))
                        .save_file()
                });
                if let Some(path) = path {
                    match self
                        .session
                        .execute("project.save", json!({}))
                        .and_then(|_| {
                            serde_json::to_vec_pretty(&self.session.project)
                                .map_err(|e| e.to_string())
                        })
                        .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string()))
                    {
                        Ok(()) => {
                            self.project_path = Some(path);
                            self.status = "Saved".into();
                        }
                        Err(error) => self.status = error,
                    }
                }
            }
            "file.export_raw" | "file.export_pgm" => {
                self.evaluate();
                let Some(evaluation) = &self.evaluation else {
                    self.status = "No computed heightmap to export".into();
                    return;
                };
                let raw = command == "file.export_raw";
                let result = if raw {
                    gaea_core::encode_raw16(&evaluation.field)
                } else {
                    gaea_core::encode_pgm16(&evaluation.field)
                };
                match result {
                    Ok(bytes) => {
                        let extension = if raw { "r16" } else { "pgm" };
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name(format!(
                                "{}-{}.{}",
                                self.session.project.name, evaluation.field.width, extension
                            ))
                            .save_file()
                        {
                            match std::fs::write(&path, bytes) {
                                Ok(()) => {
                                    let meta = json!({"width":evaluation.field.width,"height":evaluation.field.height,"encoding":if raw{"uint16-le"}else{"P5 uint16-be"},"sample_order":"row-major X, then Z","settings":self.session.project.settings,"node":self.preview_node(),"port":self.preview_port});
                                    let sidecar = path.with_extension("mapping.json");
                                    match serde_json::to_vec_pretty(&meta)
                                        .map_err(|e| e.to_string())
                                        .and_then(|bytes| {
                                            std::fs::write(sidecar, bytes)
                                                .map_err(|e| e.to_string())
                                        }) {
                                        Ok(()) => {
                                            self.status = format!("Exported {}", path.display())
                                        }
                                        Err(error) => {
                                            self.status = format!(
                                                "Heightmap exported; mapping metadata failed: {error}"
                                            )
                                        }
                                    }
                                }
                                Err(error) => self.status = error.to_string(),
                            }
                        }
                    }
                    Err(error) => self.status = error,
                }
            }
            "file.exit" => self.exit_requested = true,
            "edit.copy" | "edit.cut" => self.queue(command, json!({"ids":ids})),
            "edit.paste" => {
                let p = self
                    .layout
                    .get("graph_canvas")
                    .map(Rect::center)
                    .unwrap_or(Pos2::ZERO);
                let canvas = self
                    .layout
                    .get("graph_canvas")
                    .copied()
                    .unwrap_or(Rect::NOTHING);
                let g = ((p - canvas.min - self.pan) / self.zoom).to_pos2();
                self.queue(command, json!({"x":g.x,"y":g.y,"tab":self.active_tab}));
            }
            "edit.undo" | "edit.redo" => self.queue(command, json!({})),
            "edit.select_all" => {
                self.selected = self
                    .session
                    .project
                    .nodes
                    .iter()
                    .filter(|n| n.tab == self.active_tab)
                    .map(|n| n.id)
                    .collect();
            }
            "node.remove" | "node.duplicate" | "node.bypass" | "node.export" => {
                for id in ids {
                    self.queue(command, json!({"id":id}));
                }
            }
            "preview.lock" => {
                let id = if self.locked {
                    None
                } else {
                    self.selected.first().copied()
                };
                self.queue("preview.lock", json!({"id":id}));
            }
            "graph.add" => {
                let position = self
                    .graph_menu
                    .or_else(|| self.layout.get("graph").map(Rect::center))
                    .unwrap_or(pos2(400.0, 400.0));
                self.open_search(position, None, None);
            }
            "graph.frame" => self.frame_next = true,
            "graph.small" => {
                self.compact = true;
                self.compact_cards = false;
                self.frame_next = true;
            }
            "graph.compact" => {
                self.compact = false;
                self.compact_cards = true;
                self.frame_next = true;
            }
            "graph.expanded" => {
                self.compact = false;
                self.compact_cards = false;
                self.frame_next = true;
            }
            "graph.grid" => self.show_grid = !self.show_grid,
            "graph.toolbox" => self.show_toolbox = !self.show_toolbox,
            "view.tree" => self.show_data = !self.show_data,
            "view.terrain" => {
                self.show_data = true;
                self.data_tab = 0;
            }
            "view.build" => {
                self.show_data = true;
                self.data_tab = 1;
            }
            "view.stats" => {
                self.show_data = true;
                self.data_tab = 2;
            }
            "view.vars" => {
                self.show_data = true;
                self.data_tab = 3;
            }
            "group.create" => {
                if !ids.is_empty() {
                    self.queue(command, json!({"nodes":ids}));
                }
            }
            "note.add" => {
                let position = self
                    .graph_menu
                    .or_else(|| self.layout.get("graph").map(Rect::center))
                    .unwrap_or(pos2(400.0, 400.0));
                let canvas = self
                    .layout
                    .get("graph_canvas")
                    .copied()
                    .unwrap_or(Rect::NOTHING);
                let p = ((position - canvas.min - self.pan) / self.zoom).to_pos2();
                self.queue(command,json!({"text":"Double-click to edit this note","x":p.x,"y":p.y,"tab":self.active_tab}));
            }
            "tab.add" => self.queue(command, json!({})),
            "node.modifiers" => {
                self.show_modifiers = true;
                self.inspect_tab = 0;
            }
            "node.properties" => {
                self.show_modifiers = false;
                self.inspect_tab = 0;
            }
            "project.settings" => self.inspect_tab = 2,
            "project.demo" => self.queue(command, json!({})),
            "resolution.128" => self.queue("project.settings", json!({"resolution":128})),
            "resolution.256" => self.queue("project.settings", json!({"resolution":256})),
            "resolution.512" => self.queue("project.settings", json!({"resolution":512})),
            "preview.2d" => self.terrain_state.heightmap = true,
            "preview.3d" => self.terrain_state.heightmap = false,
            "preview.toggle" => self.terrain_state.heightmap = !self.terrain_state.heightmap,
            "preview.clay" => self.terrain_state.clay = true,
            "preview.realistic" => self.terrain_state.clay = false,
            "preview.grid" => self.terrain_state.grid = !self.terrain_state.grid,
            "preview.wireframe" => self.terrain_state.wireframe = !self.terrain_state.wireframe,
            "preview.frame" => {
                self.terrain_state.yaw = 0.05;
                self.terrain_state.pitch = 0.85;
                self.terrain_state.zoom = 1.0;
            }
            "help.shortcuts" | "help.about" => self.help = true,
            _ => self.status = format!("Unknown menu action: {command}"),
        }
    }
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    icons::small(ui.painter(), r.min + vec2(3.0, 12.0), "down", theme::TEXT);
    ui.painter().text(
        r.min + vec2(21.0, 12.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.0),
        theme::TEXT,
    );
    ui.add_space(7.0);
}
fn parameter_palette(index: usize, palette: usize) -> Color32 {
    let palettes = [
        [
            0xe4ba4a, 0xc5bf51, 0xa7c25f, 0x8ac271, 0x70c185, 0x59be97, 0x4abaa7, 0x47b4b3,
        ],
        [
            0xe4ba4a, 0xeaa649, 0xec924e, 0xea7f55, 0xe36e5e, 0xd85f68, 0xc95371, 0xb64a79,
        ],
        [
            0x99e9f2, 0x66d9e8, 0x22b8cf, 0x15aabf, 0x1098ad, 0x0c8599, 0x0b7285, 0x456f7d,
        ],
    ];
    let value = palettes[palette % 3][index % 8];
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}
fn parameter_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    min: f64,
    max: f64,
    step: f64,
    color: Color32,
) -> egui::Response {
    gaea_ui::widgets::slider_row(
        ui,
        value,
        gaea_ui::widgets::SliderRowOptions::new(label, min, max)
            .step(step)
            .color(color)
            .decimals(if step >= 1.0 { 0 } else { 2 }),
    )
}
fn icon_button(ui: &egui::Ui, r: Rect, glyph: &str, tip: &str, color: Color32) -> egui::Response {
    let response = ui.interact(
        r,
        ui.id().with((tip, r.min.x.to_bits(), r.min.y.to_bits())),
        Sense::click(),
    );
    if response.hovered() {
        ui.painter().rect_filled(r, 2, Color32::from_gray(53));
    }
    icons::small(ui.painter(), r.center(), glyph, color);
    response.on_hover_text(tip)
}
fn res_label(resolution: usize) -> String {
    if resolution >= 1024 {
        format!("{}K", resolution / 1024)
    } else if resolution == 512 {
        "½K".into()
    } else {
        format!("{resolution}")
    }
}
