//! Original vector glyphs drawn at the caller's scale; no font glyph dependency.
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glyph {
    #[default]
    Circle,
    Node,
    GenericNode,
    Hexagon,
    Cube,
    Landscape,
    Adjust,
    Layers,
    Rain,
    Derive,
    Palette,
    Output,
    Route,
    Plus,
    Minus,
    Close,
    ChevronRight,
    ChevronDown,
    Menu,
    Frame,
    Save,
    Lock,
    Grid,
    Sun,
    Undo,
    Redo,
    Search,
    Copy,
    Folder,
    Check,
    Sparkles,
    Settings,
    Warning,
}
impl Glyph {
    /// Resolve a Gaea-derived node glyph or a category. Custom applications can
    /// instead use any Glyph directly or paint their own graph node header.
    pub fn from_name(name: &str) -> Self {
        match name {
            "Perlin" | "Constant" => Self::Hexagon,
            "Mountain" | "Ridge" => Self::Landscape,
            "Warp" => Self::Adjust,
            "Terrace" => Self::Layers,
            "Erosion" | "Erosion2" => Self::Rain,
            "Height" | "Slope" => Self::Derive,
            "Combine" | "Chokepoint" => Self::Route,
            _ => Self::from_category(name),
        }
    }
    pub fn from_category(name: &str) -> Self {
        match name {
            "Primitive" => Self::Cube,
            "Terrain" => Self::Landscape,
            "Modify" => Self::Adjust,
            "Surface" => Self::Layers,
            "Simulate" => Self::Rain,
            "Derive" => Self::Derive,
            "Colorize" => Self::Palette,
            "Output" => Self::Output,
            "Utility" => Self::Route,
            _ => Self::Circle,
        }
    }
}
pub fn paint_icon(p: &Painter, rect: Rect, glyph: Glyph, color: Color32) {
    let size = rect.width().min(rect.height());
    let c = rect.center();
    let r = size * 0.4;
    let s = Stroke::new((size / 13.0).clamp(1.0, 2.0), color);
    let line = |a: Vec2, b: Vec2| {
        p.line_segment([c + a * r, c + b * r], s);
    };
    let poly = |points: &[(f32, f32)], closed: bool| {
        let points = points.iter().map(|(x, y)| c + vec2(*x, *y) * r).collect();
        p.add(if closed {
            Shape::closed_line(points, s)
        } else {
            Shape::line(points, s)
        });
    };
    match glyph {
        Glyph::Node | Glyph::GenericNode | Glyph::Hexagon => poly(
            &[
                (0.0, -1.0),
                (0.86, -0.5),
                (0.86, 0.5),
                (0.0, 1.0),
                (-0.86, 0.5),
                (-0.86, -0.5),
            ],
            true,
        ),
        Glyph::Cube | Glyph::Output => {
            poly(
                &[
                    (0.0, -1.0),
                    (0.86, -0.5),
                    (0.86, 0.5),
                    (0.0, 1.0),
                    (-0.86, 0.5),
                    (-0.86, -0.5),
                ],
                true,
            );
            line(vec2(-0.86, -0.5), Vec2::ZERO);
            line(vec2(0.86, -0.5), Vec2::ZERO);
            line(Vec2::ZERO, vec2(0.0, 1.0));
            if glyph == Glyph::Output {
                line(vec2(-0.8, 0.4), vec2(0.8, -0.5));
            }
        }
        Glyph::Landscape => {
            poly(&[(0.0, -1.0), (1.0, 0.65), (0.0, 1.0), (-1.0, 0.65)], true);
            line(vec2(0.0, -1.0), vec2(0.0, 1.0));
        }
        Glyph::Adjust => {
            p.circle_stroke(c, r, s);
            line(vec2(-1.0, -0.3), vec2(-1.0, -1.2));
            line(vec2(-1.4, -0.7), vec2(-0.6, -0.7));
            poly(&[(-0.2, 0.4), (0.4, 0.2), (0.5, -0.3)], false);
        }
        Glyph::Layers => {
            p.circle_stroke(c, r, s);
            line(vec2(-0.8, 0.6), vec2(0.5, -0.8));
            line(vec2(-0.3, 0.9), vec2(0.9, -0.3));
        }
        Glyph::Rain => {
            poly(
                &[
                    (-1.0, 0.2),
                    (-1.0, -0.15),
                    (-0.5, -0.35),
                    (-0.15, -0.8),
                    (0.45, -0.7),
                    (0.65, -0.2),
                    (0.9, 0.0),
                ],
                false,
            );
            line(vec2(-1.0, 0.2), vec2(0.2, 0.2));
            line(vec2(0.5, 0.15), vec2(0.5, 0.9));
            line(vec2(0.9, 0.3), vec2(0.9, 1.0));
        }
        Glyph::Derive => {
            for (i, h) in [0.4, 0.8, 1.0, 0.6, 0.85].into_iter().enumerate() {
                let x = (i as f32 - 2.0) * 0.4;
                line(vec2(x, -h), vec2(x, h));
            }
        }
        Glyph::Palette => {
            p.circle_stroke(c, r, s);
            for offset in [
                vec2(-0.35, -0.3),
                vec2(0.3, -0.3),
                vec2(0.5, 0.25),
                vec2(-0.2, 0.4),
            ] {
                p.circle_filled(c + offset * r, size * 0.05, color);
            }
        }
        Glyph::Route => {
            for y in [-0.75, 0.0, 0.75] {
                p.circle_stroke(c + vec2(-0.65, y) * r, size * 0.09, s);
                line(vec2(-0.4, y), vec2(0.25, 0.0));
            }
            line(vec2(0.25, 0.0), vec2(0.9, 0.0));
            line(vec2(0.65, -0.25), vec2(0.9, 0.0));
            line(vec2(0.65, 0.25), vec2(0.9, 0.0));
        }
        Glyph::Plus => {
            line(vec2(-1.0, 0.0), vec2(1.0, 0.0));
            line(vec2(0.0, -1.0), vec2(0.0, 1.0));
        }
        Glyph::Minus => line(vec2(-1.0, 0.0), vec2(1.0, 0.0)),
        Glyph::Close => {
            line(vec2(-0.7, -0.7), vec2(0.7, 0.7));
            line(vec2(-0.7, 0.7), vec2(0.7, -0.7));
        }
        Glyph::ChevronRight => poly(&[(-0.3, -0.6), (0.3, 0.0), (-0.3, 0.6)], false),
        Glyph::ChevronDown => poly(&[(-0.6, -0.3), (0.0, 0.3), (0.6, -0.3)], false),
        Glyph::Menu => {
            for y in [-0.65, 0.0, 0.65] {
                line(vec2(-0.9, y), vec2(0.9, y));
            }
        }
        Glyph::Frame => {
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let a = vec2(x, y);
                line(a, a - vec2(x * 0.5, 0.0));
                line(a, a - vec2(0.0, y * 0.5));
            }
        }
        Glyph::Save => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(r * 1.8)),
                1,
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_center_size(c - vec2(0.0, r * 0.4), vec2(r * 0.9, r * 0.6)),
                0,
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_center_size(c + vec2(0.0, r * 0.5), vec2(r, r * 0.7)),
                0,
                s,
                egui::StrokeKind::Inside,
            );
        }
        Glyph::Lock => {
            p.circle_stroke(c - vec2(0.0, r * 0.4), r * 0.5, s);
            p.rect_filled(
                Rect::from_center_size(c + vec2(0.0, r * 0.1), vec2(r * 1.3, r * 0.5)),
                0,
                egui::Color32::TRANSPARENT,
            );
            p.rect_stroke(
                Rect::from_center_size(c + vec2(0.0, r * 0.35), vec2(r * 1.5, r * 1.1)),
                1,
                s,
                egui::StrokeKind::Inside,
            );
        }
        Glyph::Grid => {
            for i in -1..=1 {
                let v = i as f32 * 0.65;
                line(vec2(-1.0, v), vec2(1.0, v));
                line(vec2(v, -1.0), vec2(v, 1.0));
            }
        }
        Glyph::Sun => {
            p.circle_stroke(c, r * 0.45, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                line(d * 0.75, d * 1.1);
            }
        }
        Glyph::Undo | Glyph::Redo => {
            let sign = if glyph == Glyph::Redo { -1.0 } else { 1.0 };
            let pts = [(0.7, 0.5), (0.7, -0.1), (0.0, -0.5), (-0.8, -0.5)];
            let pts: Vec<_> = pts.into_iter().map(|(x, y)| (x * sign, y)).collect();
            poly(&pts, false);
            line(vec2(-0.8 * sign, -0.5), vec2(-0.3 * sign, -1.0));
            line(vec2(-0.8 * sign, -0.5), vec2(-0.3 * sign, 0.0));
        }
        Glyph::Search => {
            p.circle_stroke(c - vec2(r * 0.2, r * 0.2), r * 0.6, s);
            line(vec2(0.25, 0.25), vec2(0.95, 0.95));
        }
        Glyph::Copy => {
            p.rect_stroke(
                Rect::from_center_size(c + vec2(r * 0.2, r * 0.2), Vec2::splat(r * 1.3)),
                1,
                s,
                egui::StrokeKind::Inside,
            );
            poly(
                &[
                    (-0.4, 0.5),
                    (-0.8, 0.5),
                    (-0.8, -0.8),
                    (0.5, -0.8),
                    (0.5, -0.4),
                ],
                false,
            );
        }
        Glyph::Folder => poly(
            &[
                (-1.0, 0.8),
                (-1.0, -0.8),
                (-0.25, -0.8),
                (0.0, -0.4),
                (1.0, -0.4),
                (1.0, 0.8),
            ],
            true,
        ),
        Glyph::Check => poly(&[(-0.9, 0.0), (-0.3, 0.6), (0.9, -0.7)], false),
        Glyph::Sparkles => {
            for (offset, size) in [
                (vec2(-0.3, -0.1), 0.55),
                (vec2(0.6, -0.6), 0.3),
                (vec2(0.5, 0.6), 0.3),
            ] {
                let a = c + offset * r;
                p.add(Shape::closed_line(
                    vec![
                        a - vec2(0.0, size * r),
                        a + vec2(size * r, 0.0),
                        a + vec2(0.0, size * r),
                        a - vec2(size * r, 0.0),
                    ],
                    s,
                ));
            }
        }
        Glyph::Settings => {
            for (x, y) in [(-0.6, -0.35), (0.0, 0.4), (0.6, -0.15)] {
                line(vec2(x, -1.0), vec2(x, 1.0));
                p.circle_filled(c + vec2(x, y) * r, size * 0.09, color);
            }
        }
        Glyph::Warning => {
            poly(&[(0.0, -1.0), (1.0, 0.8), (-1.0, 0.8)], true);
            line(vec2(0.0, -0.35), vec2(0.0, 0.15));
            p.circle_filled(c + vec2(0.0, r * 0.5), size * 0.045, color);
        }
        Glyph::Circle => {
            p.circle_stroke(c, r * 0.8, s);
        }
    }
}
pub fn paint_at(p: &Painter, center: Pos2, size: f32, glyph: Glyph, color: Color32) {
    paint_icon(
        p,
        Rect::from_center_size(center, Vec2::splat(size)),
        glyph,
        color,
    );
}

/// Compatibility helper for category-oriented applications. Unknown names use a neutral node glyph.
pub fn category(painter: &Painter, center: Pos2, size: f32, name: &str, color: Color32) {
    let glyph = Glyph::from_name(name);
    paint_at(painter, center, size, glyph, color);
}
