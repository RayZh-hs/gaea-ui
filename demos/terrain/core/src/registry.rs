use crate::Node;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataKind {
    Heightfield,
    Mask,
    Color,
}

impl DataKind {
    /// Heightfields and masks are scalar fields; color needs an explicit conversion.
    pub fn accepts(self, source: Self) -> bool {
        self == source || (self != Self::Color && source != Self::Color)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PortDef {
    pub name: &'static str,
    pub kind: DataKind,
    pub optional: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ParamDef {
    pub key: &'static str,
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub step: f64,
    pub choices: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NodeDefinition {
    pub kind: &'static str,
    pub name: &'static str,
    pub short: &'static str,
    pub category: &'static str,
    pub color: [u8; 3],
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub params: Vec<ParamDef>,
}

fn port(name: &'static str, kind: DataKind, optional: bool) -> PortDef {
    PortDef {
        name,
        kind,
        optional,
    }
}
fn num(
    key: &'static str,
    label: &'static str,
    default: f64,
    min: f64,
    max: f64,
    step: f64,
) -> ParamDef {
    ParamDef {
        key,
        label,
        min,
        max,
        default,
        step,
        choices: vec![],
    }
}
fn seed() -> ParamDef {
    num("seed", "Seed", 42.0, 0.0, 999999.0, 1.0)
}

pub fn definitions() -> Vec<NodeDefinition> {
    use DataKind::*;
    let terrain = || port("In", Heightfield, false);
    let mask = || port("Mask", Mask, true);
    let out = || port("Out", Heightfield, false);
    let definition = |kind, name, short, category, color, inputs, outputs, params| NodeDefinition {
        kind,
        name,
        short,
        category,
        color,
        inputs,
        outputs,
        params,
    };
    let erosion_params = || {
        vec![
            seed(),
            num("duration", "Duration", 12.0, 0.0, 48.0, 1.0),
            num("strength", "Strength", 0.5, 0.0, 1.0, 0.01),
            num("rock_softness", "Rock Softness", 0.6, 0.0, 1.0, 0.01),
            num("inertia", "Inertia", 0.12, 0.0, 0.8, 0.01),
            num("evaporation", "Evaporation", 0.035, 0.005, 0.2, 0.005),
        ]
    };
    let erosion_outputs = || {
        vec![
            out(),
            port("Flow", Mask, false),
            port("Wear", Mask, false),
            port("Deposits", Mask, false),
        ]
    };
    vec![
        definition(
            "Mountain",
            "Mountain",
            "m",
            "Terrain",
            [85, 160, 122],
            vec![],
            vec![out()],
            vec![
                seed(),
                num("scale", "Scale", 3.4, 0.5, 12.0, 0.1),
                num("height", "Height", 0.88, 0.05, 1.0, 0.01),
                num("roughness", "Roughness", 0.52, 0.15, 0.8, 0.01),
                num("falloff", "Falloff", 0.65, 0.0, 1.0, 0.01),
            ],
        ),
        definition(
            "Perlin",
            "Perlin",
            "p",
            "Primitive",
            [148, 172, 92],
            vec![port("In", Heightfield, true)],
            vec![out()],
            vec![
                num("seed", "Seed", 7016.0, 0.0, 999999.0, 1.0),
                ParamDef {
                    choices: vec!["FBM", "Ridged", "Billowy"],
                    ..num("type", "Type", 0.0, 0.0, 2.0, 1.0)
                },
                num("scale", "Scale", 0.5, 0.05, 8.0, 0.01),
                num("octaves", "Octaves", 10.0, 1.0, 10.0, 1.0),
                num("gain", "Gain", 0.5, 0.05, 0.9, 0.01),
                num("height", "Height", 1.0, 0.0, 1.0, 0.01),
                ParamDef {
                    choices: vec!["None", "Simple", "Complex"],
                    ..num("warp_type", "Type", 2.0, 0.0, 2.0, 1.0)
                },
                num("warp_frequency", "Frequency", 0.05, 0.0, 1.0, 0.01),
                num("warp_amplitude", "Amplitude", 0.5, 0.0, 1.0, 0.01),
                num("warp_octaves", "Octaves", 10.0, 1.0, 10.0, 1.0),
                num("scale_x", "Scale X", 1.0, 0.01, 4.0, 0.01),
                num("scale_y", "Scale Y", 1.0, 0.01, 4.0, 0.01),
                num("offset_x", "X", 0.5, 0.0, 1.0, 0.01),
                num("offset_y", "Y", 0.5, 0.0, 1.0, 0.01),
            ],
        ),
        definition(
            "Constant",
            "Constant",
            "k",
            "Primitive",
            [148, 172, 92],
            vec![],
            vec![out()],
            vec![num("height", "Height", 0.3, 0.0, 1.0, 0.01)],
        ),
        definition(
            "Combine",
            "Combine",
            "c",
            "Utility",
            [179, 144, 166],
            vec![
                port("A", Heightfield, false),
                port("B", Heightfield, false),
                mask(),
            ],
            vec![out()],
            vec![
                ParamDef {
                    choices: vec![
                        "Blend",
                        "Add",
                        "Subtract",
                        "Multiply",
                        "Max",
                        "Min",
                        "Difference",
                        "Screen",
                    ],
                    ..num("mode", "Mode", 0.0, 0.0, 7.0, 1.0)
                },
                num("ratio", "Ratio", 0.5, 0.0, 1.0, 0.01),
            ],
        ),
        definition(
            "Erosion2",
            "Erosion2",
            "e2",
            "Simulate",
            [211, 148, 103],
            vec![terrain(), mask()],
            erosion_outputs(),
            erosion_params(),
        ),
        definition(
            "Erosion",
            "Erosion",
            "ce",
            "Simulate",
            [211, 148, 103],
            vec![terrain(), mask()],
            erosion_outputs(),
            erosion_params(),
        ),
        definition(
            "Warp",
            "Warp",
            "w",
            "Modify",
            [88, 146, 165],
            vec![terrain(), mask()],
            vec![out()],
            vec![
                seed(),
                num("strength", "Strength", 0.065, 0.0, 0.3, 0.001),
                num("scale", "Size", 3.0, 0.1, 24.0, 0.1),
            ],
        ),
        definition(
            "Terrace",
            "Terrace",
            "st",
            "Modify",
            [88, 146, 165],
            vec![terrain(), mask()],
            vec![out()],
            vec![
                num("levels", "Levels", 12.0, 2.0, 64.0, 1.0),
                num("softness", "Softness", 0.25, 0.0, 1.0, 0.01),
            ],
        ),
        definition(
            "Height",
            "Height",
            "h",
            "Derive",
            [173, 85, 144],
            vec![terrain()],
            vec![port("Out", Mask, false)],
            vec![
                num("min", "Minimum", 0.3, 0.0, 1.0, 0.01),
                num("max", "Maximum", 0.75, 0.0, 1.0, 0.01),
                num("falloff", "Falloff", 0.08, 0.0, 0.5, 0.01),
            ],
        ),
        definition(
            "Slope",
            "Slope",
            "sl",
            "Derive",
            [173, 85, 144],
            vec![terrain()],
            vec![port("Out", Mask, false)],
            vec![
                num("min", "Minimum", 28.0, 0.0, 90.0, 1.0),
                num("max", "Maximum", 80.0, 0.0, 90.0, 1.0),
                num("falloff", "Falloff", 8.0, 0.0, 30.0, 0.1),
            ],
        ),
        definition(
            "Output",
            "Output",
            "out",
            "Output",
            [200, 98, 117],
            vec![terrain()],
            vec![out()],
            vec![],
        ),
        definition(
            "Chokepoint",
            "Chokepoint",
            "cp",
            "Utility",
            [179, 144, 166],
            vec![terrain()],
            vec![out()],
            vec![],
        ),
        definition(
            "SatMap",
            "SatMap",
            "sa",
            "Colorize",
            [96, 83, 143],
            vec![terrain()],
            vec![port("Out", Color, false)],
            vec![num("palette", "Palette", 0.0, 0.0, 5.0, 1.0)],
        ),
    ]
}

pub fn definition(kind: &str) -> Option<NodeDefinition> {
    definitions().into_iter().find(|d| d.kind == kind)
}

pub fn create_node(id: u64, kind: &str, x: f32, y: f32, tab: u64) -> Result<Node, String> {
    let def = definition(kind).ok_or_else(|| format!("Unknown node kind: {kind}"))?;
    Ok(Node {
        id,
        kind: def.kind.into(),
        name: def.name.into(),
        x,
        y,
        tab,
        params: def
            .params
            .iter()
            .map(|p| (p.key.to_string(), p.default))
            .collect(),
        bypassed: false,
        exporting: false,
        modifiers: vec![],
    })
}
