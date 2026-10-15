use crate::{definition, DataKind, Node, NodeId, Project, Session};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

const EVALUATION_BUDGET: usize = 128 * 1024 * 1024;
const CACHE_BUDGET: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heightfield {
    pub width: usize,
    pub height: usize,
    /// Normalized scalar samples in row-major X then Z order.
    pub data: Vec<f32>,
}

impl Heightfield {
    pub fn validate(&self) -> Result<(), String> {
        let len = self
            .width
            .checked_mul(self.height)
            .ok_or("Heightfield dimensions overflow")?;
        if self.width == 0 || self.height == 0 || len != self.data.len() {
            return Err("Heightfield dimensions do not match its data".into());
        }
        if self.data.iter().any(|v| !v.is_finite()) {
            return Err("Heightfield contains non-finite samples".into());
        }
        Ok(())
    }
    fn blank(size: usize) -> Self {
        Self {
            width: size,
            height: size,
            data: vec![0.0; size * size],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Evaluation {
    pub field: Heightfield,
    pub elapsed_ms: f64,
    pub cache_hits: usize,
}

type Outputs = BTreeMap<String, Arc<Heightfield>>;
#[derive(Clone)]
struct CacheEntry {
    signature: String,
    revision: u64,
    outputs: Outputs,
    used: u64,
}

#[derive(Default)]
pub struct TerrainEngine {
    cache: BTreeMap<NodeId, CacheEntry>,
    revision: u64,
    clock: u64,
}

impl TerrainEngine {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    pub fn evaluate(
        &mut self,
        project: &Project,
        node_id: NodeId,
        port: &str,
    ) -> Result<Evaluation, String> {
        let start = Instant::now();
        Session::validate(project)?;
        let target = project
            .nodes
            .iter()
            .find(|n| n.id == node_id)
            .ok_or("Preview node does not exist")?;
        let def = definition(&target.kind).ok_or("Unknown node kind")?;
        let output_port = def
            .outputs
            .iter()
            .find(|p| p.name == port)
            .ok_or_else(|| format!("Unknown output: {port}"))?;
        if output_port.kind == DataKind::Color {
            return Err(
                "Color evaluation is not implemented; preview the upstream heightfield".into(),
            );
        }
        let ids: BTreeSet<_> = project.nodes.iter().map(|n| n.id).collect();
        self.cache.retain(|id, _| ids.contains(id));
        let mut context = EvaluationContext {
            engine: self,
            project,
            nodes: project.nodes.iter().map(|n| (n.id, n)).collect(),
            results: BTreeMap::new(),
            revisions: BTreeMap::new(),
            cache_hits: 0,
            bytes: 0,
        };
        let result = context.visit(node_id, 0).and_then(|outputs| {
            outputs
                .get(port)
                .cloned()
                .ok_or_else(|| format!("Output {port} was not produced"))
        });
        let hits = context.cache_hits;
        context.engine.trim_cache();
        let field = result?;
        Ok(Evaluation {
            field: (*field).clone(),
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.0,
            cache_hits: hits,
        })
    }

    fn trim_cache(&mut self) {
        let mut entries: Vec<_> = self.cache.iter().map(|(id, e)| (*id, e.used)).collect();
        entries.sort_unstable_by_key(|(_, used)| std::cmp::Reverse(*used));
        let mut bytes = 0usize;
        for (id, _) in entries {
            let cost = self
                .cache
                .get(&id)
                .map(|e| e.outputs.values().map(|f| f.data.len() * 4).sum::<usize>())
                .unwrap_or(0);
            if bytes.saturating_add(cost) > CACHE_BUDGET {
                self.cache.remove(&id);
            } else {
                bytes += cost;
            }
        }
    }
}

struct EvaluationContext<'a> {
    engine: &'a mut TerrainEngine,
    project: &'a Project,
    nodes: BTreeMap<NodeId, &'a Node>,
    results: BTreeMap<NodeId, Outputs>,
    revisions: BTreeMap<NodeId, u64>,
    cache_hits: usize,
    bytes: usize,
}

impl EvaluationContext<'_> {
    fn visit(&mut self, id: NodeId, depth: usize) -> Result<Outputs, String> {
        if depth > 256 {
            return Err("Preview branch exceeds the supported depth of 256 nodes".into());
        }
        if let Some(outputs) = self.results.get(&id) {
            return Ok(outputs.clone());
        }
        let node = *self.nodes.get(&id).ok_or("Node does not exist")?;
        let def = definition(&node.kind).ok_or("Unknown node kind")?;
        let cost = self.project.settings.resolution
            * self.project.settings.resolution
            * 4
            * def.outputs.len();
        self.bytes = self
            .bytes
            .checked_add(cost)
            .ok_or("Preview memory estimate overflow")?;
        if self.bytes > EVALUATION_BUDGET {
            return Err("Preview exceeds the 128 MiB field budget; reduce resolution or simplify this branch".into());
        }
        let mut inputs = BTreeMap::new();
        let mut dependencies = Vec::new();
        let required = if node.bypassed {
            def.inputs
                .iter()
                .filter(|p| !p.optional)
                .take(1)
                .collect::<Vec<_>>()
        } else {
            def.inputs.iter().collect::<Vec<_>>()
        };
        for port in required {
            let edge = self
                .project
                .edges
                .iter()
                .find(|e| e.to == id && e.to_port == port.name);
            if let Some(edge) = edge {
                let edge = edge.clone();
                let output = self.visit(edge.from, depth + 1)?;
                let field = output
                    .get(&edge.from_port)
                    .cloned()
                    .ok_or("Upstream port was not produced")?;
                let revision = *self
                    .revisions
                    .get(&edge.from)
                    .ok_or("Missing upstream revision")?;
                dependencies.push((port.name, edge.from, edge.from_port, revision));
                inputs.insert(port.name.to_string(), field);
            } else if !port.optional {
                return Err(format!("{}: connect the {} input", node.name, port.name));
            }
        }
        let signature = serde_json::to_string(&(
            &node.kind,
            &node.params,
            node.bypassed,
            &node.modifiers,
            &self.project.settings,
            dependencies,
        ))
        .map_err(|e| e.to_string())?;
        let mut entry = if let Some(prior) = self
            .engine
            .cache
            .get(&id)
            .filter(|e| e.signature == signature)
        {
            self.cache_hits += 1;
            prior.clone()
        } else {
            let outputs = compute(node, &inputs, self.project)?;
            for field in outputs.values() {
                field.validate()?;
            }
            self.engine.revision = self
                .engine
                .revision
                .checked_add(1)
                .ok_or("Cache revision overflow; create a new engine")?;
            CacheEntry {
                signature,
                revision: self.engine.revision,
                outputs,
                used: 0,
            }
        };
        self.engine.clock = self.engine.clock.saturating_add(1);
        entry.used = self.engine.clock;
        self.revisions.insert(id, entry.revision);
        self.results.insert(id, entry.outputs.clone());
        let outputs = entry.outputs.clone();
        self.engine.cache.insert(id, entry);
        Ok(outputs)
    }
}

fn value(node: &Node, key: &str) -> f64 {
    node.params
        .get(key)
        .copied()
        .or_else(|| {
            definition(&node.kind)
                .and_then(|d| d.params.iter().find(|p| p.key == key).map(|p| p.default))
        })
        .unwrap_or(0.0)
}
fn clamp(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}
fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    if b <= a {
        return if x >= b { 1.0 } else { 0.0 };
    }
    let t = clamp((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
fn sample(field: &Heightfield, x: f64, z: f64) -> f64 {
    let x = x.clamp(0.0, (field.width - 1) as f64);
    let z = z.clamp(0.0, (field.height - 1) as f64);
    let ix = (x.floor() as usize).min(field.width - 2);
    let iz = (z.floor() as usize).min(field.height - 2);
    let fx = x - ix as f64;
    let fz = z - iz as f64;
    let i = iz * field.width + ix;
    lerp(
        lerp(field.data[i] as f64, field.data[i + 1] as f64, fx),
        lerp(
            field.data[i + field.width] as f64,
            field.data[i + field.width + 1] as f64,
            fx,
        ),
        fz,
    )
}
fn normalize(data: &mut [f32], logarithmic: bool) {
    let mut max = 0.0f32;
    for v in data.iter_mut() {
        if logarithmic {
            *v = v.max(0.0).ln_1p();
        }
        max = max.max(*v);
    }
    if max > 0.0 {
        for v in data {
            *v /= max;
        }
    }
}

fn compute(node: &Node, inputs: &Outputs, project: &Project) -> Result<Outputs, String> {
    let size = project.settings.resolution;
    let terrain = inputs.get("In").or_else(|| inputs.get("A"));
    if node.bypassed {
        let source = terrain.ok_or("A generator cannot be bypassed")?;
        let mut outputs = BTreeMap::from([("Out".into(), Arc::clone(source))]);
        if node.kind == "Erosion" || node.kind == "Erosion2" {
            for name in ["Flow", "Wear", "Deposits"] {
                outputs.insert(name.into(), Arc::new(Heightfield::blank(size)));
            }
        }
        return Ok(outputs);
    }
    if node.kind == "SatMap" {
        return Err("Color evaluation is not implemented".into());
    }
    let mut result = Heightfield::blank(size);
    let mut params: BTreeMap<String, f64> = definition(&node.kind)
        .map(|d| {
            d.params
                .into_iter()
                .map(|p| (p.key.to_string(), p.default))
                .collect()
        })
        .unwrap_or_default();
    params.extend(node.params.iter().map(|(key, value)| (key.clone(), *value)));
    let n = |key: &str| params.get(key).copied().unwrap_or(0.0);
    let source = || terrain.ok_or_else(|| format!("{}: terrain input is missing", node.name));
    let mut auxiliary = BTreeMap::new();
    match node.kind.as_str() {
        "Mountain" | "Perlin" => {
            let seed = n("seed") as i64;
            let mountain = node.kind == "Mountain";
            let frequency = if mountain {
                12.0 / n("scale")
            } else {
                2.0 / n("scale")
            };
            for z in 0..size {
                for x in 0..size {
                    let u = x as f64 / (size - 1) as f64;
                    let v = z as f64 / (size - 1) as f64;
                    let height = if mountain {
                        let wx = fractal(u * 2.0, v * 2.0, seed + 13, 3, 0.5, 0) * 0.25;
                        let wz = fractal(u * 2.0, v * 2.0, seed + 79, 3, 0.5, 0) * 0.25;
                        let ridges = fractal(
                            (u + wx) * frequency + 31.7,
                            (v + wz) * frequency + 9.3,
                            seed,
                            7,
                            n("roughness"),
                            1,
                        );
                        let radius = ((u - 0.5) * 1.55).hypot((v - 0.5) * 1.7);
                        0.025
                            + ridges
                                * n("height")
                                * (1.0 - n("falloff") * smoothstep(0.05, 1.0, radius))
                    } else {
                        let mut pu = (u - 0.5) / n("scale_x") + n("offset_x");
                        let mut pv = (v - 0.5) / n("scale_y") + n("offset_y");
                        if n("warp_type") > 0.0 && n("warp_amplitude") > 0.0 {
                            let wf = n("warp_frequency") * 16.0;
                            let octaves = n("warp_octaves") as usize;
                            let mut wx =
                                fractal(pu * wf + 17.3, pv * wf + 8.9, seed + 137, octaves, 0.5, 0);
                            let mut wy = fractal(
                                pu * wf - 11.1,
                                pv * wf - 32.2,
                                seed + 761,
                                octaves,
                                0.5,
                                0,
                            );
                            if n("warp_type") == 2.0 {
                                wx += 0.5
                                    * fractal(
                                        (pu + wx) * wf * 2.0 + 31.7,
                                        (pv + wy) * wf * 2.0 + 9.3,
                                        seed + 883,
                                        octaves,
                                        0.5,
                                        0,
                                    );
                                wy += 0.5
                                    * fractal(
                                        (pu + wy) * wf * 2.0 - 3.1,
                                        (pv + wx) * wf * 2.0 + 7.9,
                                        seed + 1019,
                                        octaves,
                                        0.5,
                                        0,
                                    );
                            }
                            pu += wx * n("warp_amplitude");
                            pv += wy * n("warp_amplitude");
                        }
                        let style = n("type") as u8;
                        let noise = fractal(
                            pu * frequency + 10.3,
                            pv * frequency + 4.7,
                            seed,
                            n("octaves") as usize,
                            n("gain"),
                            style,
                        );
                        (if style == 0 { noise * 0.5 + 0.5 } else { noise }) * n("height")
                    };
                    result.data[z * size + x] = clamp(height) as f32;
                }
            }
            // Optional generator In is our explicit amplitude modulation
            // convention. Gaea's exact primitive-input semantics are unknown.
            if !mountain {
                if let Some(input) = inputs.get("In") {
                    for (out, modulation) in result.data.iter_mut().zip(&input.data) {
                        *out *= modulation.clamp(0.0, 1.0);
                    }
                }
            }
        }
        "Constant" => {
            result.data.fill(n("height") as f32);
        }
        "Output" | "Chokepoint" => {
            result = (**source()?).clone();
        }
        "Warp" => {
            let source = source()?;
            for z in 0..size {
                for x in 0..size {
                    let u = x as f64 / (size - 1) as f64 * n("scale");
                    let v = z as f64 / (size - 1) as f64 * n("scale");
                    let dx =
                        perlin(u + 17.3, v + 8.9, n("seed") as i64) * n("strength") * size as f64;
                    let dz = perlin(u - 11.1, v - 32.2, n("seed") as i64 + 100)
                        * n("strength")
                        * size as f64;
                    result.data[z * size + x] = sample(source, x as f64 + dx, z as f64 + dz) as f32;
                }
            }
        }
        "Combine" => {
            let a = inputs.get("A").ok_or("Combine needs input A")?;
            let b = inputs.get("B").ok_or("Combine needs input B")?;
            for i in 0..result.data.len() {
                let a = a.data[i] as f64;
                let b = b.data[i] as f64;
                let combined = match n("mode") as u8 {
                    1 => a + b,
                    2 => a - b,
                    3 => a * b,
                    4 => a.max(b),
                    5 => a.min(b),
                    6 => (a - b).abs(),
                    7 => 1.0 - (1.0 - a) * (1.0 - b),
                    _ => b,
                };
                let amount =
                    n("ratio") * inputs.get("Mask").map(|f| f.data[i] as f64).unwrap_or(1.0);
                result.data[i] = clamp(lerp(a, combined, amount)) as f32;
            }
        }
        "Erosion" | "Erosion2" => {
            let (height, flow, wear, deposits) = erode(source()?, node);
            result = height;
            auxiliary.insert("Flow".into(), Arc::new(flow));
            auxiliary.insert("Wear".into(), Arc::new(wear));
            auxiliary.insert("Deposits".into(), Arc::new(deposits));
        }
        "Terrace" => {
            let levels = n("levels").round() - 1.0;
            let softness = n("softness");
            for (i, v) in source()?.data.iter().enumerate() {
                let t = *v as f64 * levels;
                let whole = t.floor();
                let fraction = t - whole;
                result.data[i] = ((whole
                    + smoothstep(0.5 - softness / 2.0, 0.5 + softness / 2.0, fraction))
                    / levels) as f32;
            }
        }
        "Height" | "Slope" => {
            let data = &source()?.data;
            let low = n("min").min(n("max"));
            let high = n("max").max(n("min"));
            let feather = n("falloff");
            let spacing = project.settings.world_size / (size - 1) as f64;
            let vertical =
                (project.settings.max_y as f64 - project.settings.min_y as f64 - 1.0).max(1.0);
            let slope = node.kind == "Slope";
            let domain_max = if slope { 90.0 } else { 1.0 };
            for z in 0..size {
                for x in 0..size {
                    let i = z * size + x;
                    let v = if slope {
                        let left = x.saturating_sub(1);
                        let right = (x + 1).min(size - 1);
                        let top = z.saturating_sub(1);
                        let bottom = (z + 1).min(size - 1);
                        let dx = (data[z * size + right] as f64 - data[z * size + left] as f64)
                            * vertical
                            / ((right - left) as f64 * spacing);
                        let dz = (data[bottom * size + x] as f64 - data[top * size + x] as f64)
                            * vertical
                            / ((bottom - top) as f64 * spacing);
                        dx.hypot(dz).atan().to_degrees()
                    } else {
                        data[i] as f64
                    };
                    result.data[i] = ((if low <= 0.0 {
                        1.0
                    } else {
                        smoothstep(low - feather, low, v)
                    }) * (if high >= domain_max {
                        1.0
                    } else {
                        1.0 - smoothstep(high, high + feather, v)
                    })) as f32;
                }
            }
        }
        _ => return Err(format!("No scalar kernel implemented for {}", node.kind)),
    }
    if node.kind != "Combine" {
        if let (Some(mask), Some(input)) = (inputs.get("Mask"), terrain) {
            for i in 0..result.data.len() {
                result.data[i] = lerp(
                    input.data[i] as f64,
                    result.data[i] as f64,
                    clamp(mask.data[i] as f64),
                ) as f32;
            }
            for field in auxiliary.values_mut() {
                for (v, m) in Arc::make_mut(field).data.iter_mut().zip(&mask.data) {
                    *v *= m.clamp(0.0, 1.0);
                }
            }
        }
    }
    apply_modifiers(&mut result, node);
    auxiliary.insert("Out".into(), Arc::new(result));
    Ok(auxiliary)
}

fn apply_modifiers(field: &mut Heightfield, node: &Node) {
    for modifier in node.modifiers.iter().filter(|m| m.enabled) {
        match modifier.kind.as_str() {
            "Clamp" => {
                for v in &mut field.data {
                    *v = v.clamp(0.0, 1.0);
                }
            }
            "Invert" => {
                for v in &mut field.data {
                    *v = 1.0 - *v;
                }
            }
            "Height" => {
                for v in &mut field.data {
                    *v = clamp(*v as f64 + modifier.value) as f32;
                }
            }
            "Shaper" => {
                for v in &mut field.data {
                    *v = clamp(*v as f64).powf(2.0f64.powf(-2.0 * modifier.value)) as f32;
                }
            }
            "Autolevel" => {
                let min = field.data.iter().copied().fold(f32::INFINITY, f32::min);
                let max = field.data.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                if max > min {
                    for v in &mut field.data {
                        *v = (*v - min) / (max - min);
                    }
                }
            }
            "Blur" => {
                let radius = modifier.value.round() as usize;
                if radius == 0 {
                    continue;
                }
                let mut temp = vec![0.0f32; field.data.len()];
                for z in 0..field.height {
                    for x in 0..field.width {
                        let left = x.saturating_sub(radius);
                        let right = (x + radius).min(field.width - 1);
                        temp[z * field.width + x] = field.data
                            [z * field.width + left..=z * field.width + right]
                            .iter()
                            .sum::<f32>()
                            / (right - left + 1) as f32;
                    }
                }
                for z in 0..field.height {
                    for x in 0..field.width {
                        let top = z.saturating_sub(radius);
                        let bottom = (z + radius).min(field.height - 1);
                        field.data[z * field.width + x] = (top..=bottom)
                            .map(|row| temp[row * field.width + x])
                            .sum::<f32>()
                            / (bottom - top + 1) as f32;
                    }
                }
            }
            _ => {}
        }
    }
}

fn hash(x: i64, z: i64, seed: i64) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (z as u32).wrapping_mul(668_265_263)
        ^ (seed as u32).wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn gradient(hash: u32, x: f64, z: f64) -> f64 {
    let d = std::f64::consts::FRAC_1_SQRT_2;
    match hash & 7 {
        0 => x,
        1 => -x,
        2 => z,
        3 => -z,
        4 => (x + z) * d,
        5 => (x - z) * d,
        6 => (-x + z) * d,
        _ => (-x - z) * d,
    }
}
fn perlin(x: f64, z: f64, seed: i64) -> f64 {
    let ix = x.floor() as i64;
    let iz = z.floor() as i64;
    let fx = x - ix as f64;
    let fz = z - iz as f64;
    lerp(
        lerp(
            gradient(hash(ix, iz, seed), fx, fz),
            gradient(hash(ix + 1, iz, seed), fx - 1.0, fz),
            fade(fx),
        ),
        lerp(
            gradient(hash(ix, iz + 1, seed), fx, fz - 1.0),
            gradient(hash(ix + 1, iz + 1, seed), fx - 1.0, fz - 1.0),
            fade(fx),
        ),
        fade(fz),
    ) * 1.55
}
fn fractal(mut x: f64, mut z: f64, seed: i64, octaves: usize, gain: f64, style: u8) -> f64 {
    let (mut sum, mut amplitude, mut total) = (0.0, 1.0, 0.0);
    for octave in 0..octaves {
        let mut v = perlin(x, z, seed + octave as i64 * 1013);
        if style == 1 {
            v = (1.0 - v.abs().min(1.0)).powi(2);
        } else if style == 2 {
            v = v.abs().min(1.0);
        }
        sum += v * amplitude;
        total += amplitude;
        amplitude *= gain;
        x *= 2.03;
        z *= 2.03;
    }
    sum / total.max(f64::EPSILON)
}
struct Random(u32);
impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t));
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }
}

fn hydraulic_sample(field: &Heightfield, x: f64, z: f64) -> (f64, f64, f64) {
    let ix = x.floor() as usize;
    let iz = z.floor() as usize;
    let fx = x - ix as f64;
    let fz = z - iz as f64;
    let i = iz * field.width + ix;
    let a = field.data[i] as f64;
    let b = field.data[i + 1] as f64;
    let c = field.data[i + field.width] as f64;
    let d = field.data[i + field.width + 1] as f64;
    (
        lerp(lerp(a, b, fx), lerp(c, d, fx), fz),
        lerp(b - a, d - c, fz),
        lerp(c - a, d - b, fx),
    )
}
fn deposit(field: &mut Heightfield, map: &mut Heightfield, x: f64, z: f64, amount: f64) {
    if amount <= 0.0 {
        return;
    }
    let ix = x.floor() as usize;
    let iz = z.floor() as usize;
    let fx = x - ix as f64;
    let fz = z - iz as f64;
    let i = iz * field.width + ix;
    for (index, weight) in [
        (i, (1.0 - fx) * (1.0 - fz)),
        (i + 1, fx * (1.0 - fz)),
        (i + field.width, (1.0 - fx) * fz),
        (i + field.width + 1, fx * fz),
    ] {
        let value = (amount * weight) as f32;
        field.data[index] += value;
        map.data[index] += value;
    }
}
/// Independent deterministic artistic droplet solver, shared by the two erosion
/// node labels. It is neither Gaea's classic solver nor its Erosion_2 algorithm.
fn erode(input: &Heightfield, node: &Node) -> (Heightfield, Heightfield, Heightfield, Heightfield) {
    let size = input.width;
    let mut height = input.clone();
    let mut flow = Heightfield::blank(size);
    let mut wear = Heightfield::blank(size);
    let mut deposits = Heightfield::blank(size);
    let mut random = Random(value(node, "seed") as u32);
    let strength = value(node, "strength");
    let softness = value(node, "rock_softness");
    let inertia = value(node, "inertia");
    let evaporation = value(node, "evaporation");
    let droplets = (size * size) as f64 * value(node, "duration") / 12.0;
    for _ in 0..droplets.round() as usize {
        let mut x = random.next() * (size - 3) as f64 + 1.0;
        let mut z = random.next() * (size - 3) as f64 + 1.0;
        let (mut dx, mut dz, mut speed, mut water, mut sediment) = (0.0, 0.0, 0.02, 1.0, 0.0);
        for _ in 0..48 {
            let (old, gx, gz) = hydraulic_sample(&height, x, z);
            dx = dx * inertia - gx * (1.0 - inertia);
            dz = dz * inertia - gz * (1.0 - inertia);
            let mut length = dx.hypot(dz);
            if length < 1e-10 {
                let angle = random.next() * std::f64::consts::TAU;
                dx = angle.cos();
                dz = angle.sin();
                length = 1.0;
            }
            dx /= length;
            dz /= length;
            let nx = x + dx;
            let nz = z + dz;
            if nx < 0.0 || nz < 0.0 || nx >= (size - 1) as f64 || nz >= (size - 1) as f64 {
                break;
            }
            let delta = hydraulic_sample(&height, nx, nz).0 - old;
            flow.data[z.floor() as usize * size + x.floor() as usize] += water as f32;
            let capacity = (-delta).max(0.0001) * speed * water * strength * 80.0;
            if delta > 0.0 || sediment > capacity {
                let amount = if delta > 0.0 {
                    sediment.min(delta)
                } else {
                    (sediment - capacity) * 0.25
                };
                sediment -= amount;
                deposit(&mut height, &mut deposits, x, z, amount);
            } else {
                let amount = ((capacity - sediment) * 0.22 * softness).min((-delta).max(0.0));
                let ix = x.floor() as isize;
                let iz = z.floor() as isize;
                let mut weights = 0.0;
                for bz in -1isize..=1 {
                    for bx in -1isize..=1 {
                        if ix + bx >= 0
                            && ix + bx < size as isize
                            && iz + bz >= 0
                            && iz + bz < size as isize
                        {
                            weights += 1.0 / (1 + bx * bx + bz * bz) as f64;
                        }
                    }
                }
                for bz in -1isize..=1 {
                    for bx in -1isize..=1 {
                        if ix + bx < 0
                            || ix + bx >= size as isize
                            || iz + bz < 0
                            || iz + bz >= size as isize
                        {
                            continue;
                        }
                        let index = (iz + bz) as usize * size + (ix + bx) as usize;
                        let take = (height.data[index] as f64)
                            .max(0.0)
                            .min(amount / (1 + bx * bx + bz * bz) as f64 / weights)
                            as f32;
                        height.data[index] -= take;
                        wear.data[index] += take;
                        sediment += take as f64;
                    }
                }
            }
            speed = (speed * speed - delta * 4.0).max(0.0001).sqrt();
            water *= 1.0 - evaporation;
            x = nx;
            z = nz;
            if water < 0.02 {
                break;
            }
        }
        // Closed material boundary: all carried sediment settles at the last valid position.
        deposit(&mut height, &mut deposits, x, z, sediment);
    }
    normalize(&mut flow.data, true);
    // Wear and deposits retain actual normalized-height transfer, so cumulative
    // maps preserve material history; the renderer may remap them for display.
    (height, flow, wear, deposits)
}
