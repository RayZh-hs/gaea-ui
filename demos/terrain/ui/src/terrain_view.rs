//! Original preview renderer. UI geometry can match the reference while terrain
//! appearance remains independently generated. wgpu renders these egui meshes.
use egui::{Color32, Mesh, Pos2, Rect, Sense, Shape, Vec2, epaint::Vertex};
use gaea_core::Heightfield;

pub struct TerrainViewState {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub heightmap: bool,
    pub wireframe: bool,
    pub clay: bool,
    pub grid: bool,
    cache_key: Option<(usize, usize, usize, [u32; 7], bool, bool)>,
    mesh: Mesh,
}
impl Default for TerrainViewState {
    fn default() -> Self {
        Self {
            yaw: 0.05,
            pitch: 0.85,
            zoom: 1.0,
            heightmap: false,
            wireframe: false,
            clay: true,
            grid: false,
            cache_key: None,
            mesh: Mesh::default(),
        }
    }
}

pub fn show(ui: &mut egui::Ui, field: Option<&Heightfield>, state: &mut TerrainViewState) {
    let rect = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(rect, Sense::drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0, Color32::from_rgb(3, 3, 3));
    if response.dragged_by(egui::PointerButton::Primary)
        || response.dragged_by(egui::PointerButton::Middle)
    {
        let delta = ui.input(|i| i.pointer.delta());
        state.yaw += delta.x * 0.006;
        state.pitch = (state.pitch + delta.y * 0.005).clamp(0.15, 1.5);
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        state.zoom = (state.zoom * (scroll * 0.002).exp()).clamp(0.25, 3.0);
    }
    if response.double_clicked() {
        state.yaw = 0.05;
        state.pitch = 0.85;
        state.zoom = 1.0;
    }
    let Some(field) = field else {
        return;
    };
    if field.width < 2
        || field.height < 2
        || field.data.len() != field.width.saturating_mul(field.height)
    {
        return;
    }
    let bits = [
        state.yaw.to_bits(),
        state.pitch.to_bits(),
        state.zoom.to_bits(),
        rect.left().to_bits(),
        rect.top().to_bits(),
        rect.width().to_bits(),
        rect.height().to_bits(),
    ];
    let key = (
        field.data.as_ptr() as usize,
        field.width,
        field.height,
        bits,
        state.heightmap,
        state.clay,
    );
    if state.cache_key.as_ref() != Some(&key) {
        state.mesh = make_mesh(field, rect, state);
        state.cache_key = Some(key);
    }
    if state.grid {
        let center = rect.center();
        for k in -10..=10 {
            let y = center.y + k as f32 * 24.0;
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                (0.5, Color32::from_gray(20)),
            );
        }
    }
    painter.add(Shape::mesh(state.mesh.clone()));
    if state.wireframe {
        for face in state.mesh.indices.as_chunks::<3>().0.iter().step_by(8) {
            let a = state.mesh.vertices.get(face[0] as usize).map(|v| v.pos);
            let b = state.mesh.vertices.get(face[1] as usize).map(|v| v.pos);
            let c = state.mesh.vertices.get(face[2] as usize).map(|v| v.pos);
            if let (Some(a), Some(b), Some(c)) = (a, b, c) {
                painter.line_segment([a, b], (0.3, Color32::from_gray(90)));
                painter.line_segment([b, c], (0.3, Color32::from_gray(90)));
            }
        }
    }
}

fn make_mesh(field: &Heightfield, rect: Rect, state: &TerrainViewState) -> Mesh {
    let segments = (field.width - 1).min(128);
    let columns = segments + 1;
    let mut mesh = Mesh::default();
    let mut depths = Vec::with_capacity(columns * columns);
    let size = rect.height().min(rect.width() * 0.8) * 0.94 * state.zoom;
    let center = rect.center() + Vec2::new(0.0, rect.height() * 0.055);
    let sample = |x: usize, y: usize| -> f32 {
        field
            .data
            .get(y.min(field.height - 1) * field.width + x.min(field.width - 1))
            .copied()
            .unwrap_or(0.0)
    };
    let (sy, cy) = state.yaw.sin_cos();
    let (sp, cp) = state.pitch.sin_cos();
    for row in 0..columns {
        for col in 0..columns {
            let x = col * (field.width - 1) / segments;
            let y = row * (field.height - 1) / segments;
            let h = sample(x, y).clamp(0.0, 1.0);
            let px = col as f32 / segments as f32 - 0.5;
            let pz = row as f32 / segments as f32 - 0.5;
            let rx = px * cy - pz * sy;
            let rz = px * sy + pz * cy;
            let pos = if state.heightmap {
                center + Vec2::new(px, pz) * size
            } else {
                center + Vec2::new(rx, rz * sp - (h - 0.25) * 0.48 * cp) * size
            };
            let gradient_scale = field.width as f32 * 0.48 / 2.0;
            let dx =
                (sample(x.saturating_add(1), y) - sample(x.saturating_sub(1), y)) * gradient_scale;
            let dz =
                (sample(x, y.saturating_add(1)) - sample(x, y.saturating_sub(1))) * gradient_scale;
            let length = (dx * dx + dz * dz + 1.0).sqrt();
            let light = ((-dx * -0.45 + 0.78 - dz * -0.4) / length).max(0.0);
            let shade = if state.heightmap {
                h
            } else {
                (0.17 + light * 0.83).clamp(0.0, 1.0)
            };
            let color = if state.heightmap {
                Color32::from_gray((h * 255.0) as u8)
            } else if state.clay {
                Color32::from_rgb(
                    (shade * 174.0) as u8,
                    (shade * 187.0) as u8,
                    (shade * 199.0) as u8,
                )
            } else {
                Color32::from_rgb(
                    (shade * (85.0 + h * 105.0)) as u8,
                    (shade * (115.0 + h * 80.0)) as u8,
                    (shade * (75.0 + h * 110.0)) as u8,
                )
            };
            mesh.vertices.push(Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color,
            });
            depths.push(rz * cp + h * sp * 0.48);
        }
    }
    let mut faces = Vec::with_capacity(segments * segments * 2);
    for row in 0..segments {
        for col in 0..segments {
            let a = (row * columns + col) as u32;
            let b = a + 1;
            let c = a + columns as u32;
            let d = c + 1;
            for face in [[a, c, b], [b, c, d]] {
                let depth = face
                    .iter()
                    .filter_map(|i| depths.get(*i as usize))
                    .sum::<f32>();
                faces.push((depth, face));
            }
        }
    }
    if !state.heightmap {
        faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    for (_, face) in faces {
        mesh.indices.extend_from_slice(&face);
    }
    mesh
}
