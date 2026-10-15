//! Small geometric glyphs drawn with egui primitives; independent of vendor assets.
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

pub fn category(p: &Painter, center: Pos2, size: f32, name: &str, color: Color32) {
    let r = size * 0.45;
    let stroke = Stroke::new((size / 13.0).clamp(1.1, 2.0), color);
    let c = center;
    match name {
        "Primitive" | "Perlin" | "Constant" => {
            let points: Vec<Pos2> = (0..6)
                .map(|i| {
                    let a = std::f32::consts::TAU * (i as f32 / 6.0) - std::f32::consts::FRAC_PI_2;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            p.add(Shape::closed_line(points, stroke));
            if name == "Primitive" {
                p.line_segment([c + vec2(-r * 0.85, -r * 0.5), c], stroke);
                p.line_segment([c + vec2(r * 0.85, -r * 0.5), c], stroke);
                p.line_segment([c, c + vec2(0.0, r)], stroke);
            }
        }
        "Terrain" | "Mountain" | "Ridge" => {
            p.add(Shape::closed_line(
                vec![
                    c + vec2(0.0, -r),
                    c + vec2(r, r * 0.65),
                    c + vec2(0.0, r),
                    c + vec2(-r, r * 0.65),
                ],
                stroke,
            ));
            p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r)], stroke);
            if name == "Terrain" {
                p.add(Shape::line(
                    vec![
                        c + vec2(-r * 0.8, r * 0.2),
                        c + vec2(-r * 0.3, -r * 0.2),
                        c + vec2(r * 0.2, r * 0.3),
                        c + vec2(r * 0.6, 0.0),
                    ],
                    stroke,
                ));
            }
        }
        "Modify" | "Warp" => {
            p.circle_stroke(c, r, stroke);
            p.line_segment([c + vec2(-r, -r * 0.3), c + vec2(-r, -r * 1.15)], stroke);
            p.line_segment(
                [c + vec2(-r * 1.4, -r * 0.7), c + vec2(-r * 0.6, -r * 0.7)],
                stroke,
            );
            p.circle_filled(c + vec2(r * 0.25, -r * 0.25), size * 0.06, color);
            p.add(Shape::line(
                vec![
                    c + vec2(-r * 0.2, r * 0.4),
                    c + vec2(r * 0.4, r * 0.2),
                    c + vec2(r * 0.5, -r * 0.3),
                ],
                stroke,
            ));
        }
        "Surface" | "Terrace" => {
            p.circle_stroke(c, r, stroke);
            p.line_segment(
                [c + vec2(-r * 0.8, r * 0.6), c + vec2(r * 0.5, -r * 0.8)],
                stroke,
            );
            p.line_segment(
                [c + vec2(-r * 0.3, r * 0.9), c + vec2(r * 0.9, -r * 0.3)],
                stroke,
            );
        }
        "Simulate" | "Erosion2" => {
            p.add(Shape::line(
                vec![
                    c + vec2(-r, r * 0.2),
                    c + vec2(-r, -r * 0.15),
                    c + vec2(-r * 0.5, -r * 0.35),
                    c + vec2(-r * 0.15, -r * 0.8),
                    c + vec2(r * 0.45, -r * 0.7),
                    c + vec2(r * 0.65, -r * 0.2),
                    c + vec2(r * 0.9, 0.0),
                ],
                stroke,
            ));
            p.line_segment([c + vec2(-r, r * 0.2), c + vec2(r * 0.2, r * 0.2)], stroke);
            p.line_segment(
                [c + vec2(r * 0.5, r * 0.15), c + vec2(r * 0.5, r * 0.9)],
                stroke,
            );
            p.line_segment([c + vec2(r * 0.9, r * 0.3), c + vec2(r * 0.9, r)], stroke);
        }
        "Derive" | "Height" | "Slope" => {
            for (i, height) in [0.4, 0.8, 1.0, 0.6, 0.85].into_iter().enumerate() {
                let x = c.x + (i as f32 - 2.0) * r * 0.4;
                p.line_segment(
                    [pos2(x, c.y - r * height), pos2(x, c.y + r * height)],
                    stroke,
                );
            }
        }
        "Colorize" => {
            p.circle_stroke(c, r, stroke);
            for offset in [
                vec2(-0.35, -0.3),
                vec2(0.3, -0.3),
                vec2(0.5, 0.25),
                vec2(-0.2, 0.4),
            ] {
                p.circle_filled(c + offset * r, size * 0.06, color);
            }
        }
        "Output" => {
            category(p, c, size, "Primitive", color);
            p.line_segment(
                [c + vec2(-r * 0.8, r * 0.4), c + vec2(r * 0.8, -r * 0.5)],
                stroke,
            );
        }
        "Combine" | "Utility" | "Chokepoint" => {
            for y in [-r * 0.75, 0.0, r * 0.75] {
                p.circle_stroke(c + vec2(-r * 0.65, y), size * 0.11, stroke);
                p.line_segment([c + vec2(-r * 0.4, y), c + vec2(r * 0.25, 0.0)], stroke);
            }
            p.line_segment([c + vec2(r * 0.25, 0.0), c + vec2(r * 0.9, 0.0)], stroke);
            p.line_segment(
                [c + vec2(r * 0.65, -r * 0.25), c + vec2(r * 0.9, 0.0)],
                stroke,
            );
            p.line_segment(
                [c + vec2(r * 0.65, r * 0.25), c + vec2(r * 0.9, 0.0)],
                stroke,
            );
        }
        _ => {
            p.circle_stroke(c, r * 0.7, stroke);
        }
    }
}

pub fn small(p: &Painter, c: Pos2, name: &str, color: Color32) {
    let s = Stroke::new(1.2, color);
    let r = 5.0;
    match name {
        "random" => {
            for (offset, size) in [
                (vec2(-2.0, -1.0), 4.0),
                (vec2(4.0, -4.0), 2.0),
                (vec2(3.0, 4.0), 2.2),
            ] {
                let a = c + offset;
                p.add(Shape::closed_line(
                    vec![
                        a - vec2(0.0, size),
                        a + vec2(size, 0.0),
                        a + vec2(0.0, size),
                        a - vec2(size, 0.0),
                    ],
                    s,
                ));
            }
        }
        "minus" => {
            p.line_segment([c - vec2(r, 0.0), c + vec2(r, 0.0)], s);
        }
        "graph" => {
            for offset in [vec2(0.0, -5.0), vec2(-5.0, 4.0), vec2(5.0, 4.0)] {
                p.line_segment([c, c + offset], s);
                p.circle_filled(c + offset, 1.5, color);
            }
            p.circle_filled(c, 1.8, color);
        }
        "plus" => {
            p.line_segment([c - vec2(r, 0.0), c + vec2(r, 0.0)], s);
            p.line_segment([c - vec2(0.0, r), c + vec2(0.0, r)], s);
        }
        "close" => {
            p.line_segment([c - Vec2::splat(r * 0.7), c + Vec2::splat(r * 0.7)], s);
            p.line_segment(
                [c + vec2(-r * 0.7, r * 0.7), c + vec2(r * 0.7, -r * 0.7)],
                s,
            );
        }
        "menu" => {
            for y in [-4.0, 0.0, 4.0] {
                p.line_segment([c + vec2(-r, y), c + vec2(r, y)], s);
            }
        }
        "chevron" => {
            p.line_segment([c + vec2(-2.0, -4.0), c + vec2(2.0, 0.0)], s);
            p.line_segment([c + vec2(2.0, 0.0), c + vec2(-2.0, 4.0)], s);
        }
        "down" => {
            p.line_segment([c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0)], s);
            p.line_segment([c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], s);
        }
        "frame" => {
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let a = c + vec2(x * r, y * r);
                p.line_segment([a, a - vec2(x * 3.0, 0.0)], s);
                p.line_segment([a, a - vec2(0.0, y * 3.0)], s);
            }
        }
        "save" => {
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(11.0)),
                1,
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_center_size(c + vec2(0.0, -2.0), vec2(5.0, 4.0)),
                0,
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_center_size(c + vec2(0.0, 3.0), vec2(6.0, 4.0)),
                0,
                s,
                egui::StrokeKind::Inside,
            );
        }
        "lock" => {
            p.rect_stroke(
                Rect::from_center_size(c + vec2(0.0, 2.0), vec2(9.0, 7.0)),
                1,
                s,
                egui::StrokeKind::Inside,
            );
            p.circle_stroke(c - vec2(0.0, 2.5), 3.0, s);
        }
        "grid" => {
            for i in -1..=1 {
                let v = i as f32 * 4.0;
                p.line_segment([c + vec2(-6.0, v), c + vec2(6.0, v)], s);
                p.line_segment([c + vec2(v, -6.0), c + vec2(v, 6.0)], s);
            }
        }
        "sun" => {
            p.circle_stroke(c, 3.0, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 5.0, c + d * 7.0], s);
            }
        }
        "undo" => {
            p.add(Shape::line(
                vec![
                    c + vec2(4.0, 3.0),
                    c + vec2(4.0, -1.0),
                    c + vec2(0.0, -3.0),
                    c + vec2(-5.0, -3.0),
                ],
                s,
            ));
            p.line_segment([c + vec2(-5.0, -3.0), c + vec2(-2.0, -6.0)], s);
            p.line_segment([c + vec2(-5.0, -3.0), c + vec2(-2.0, 0.0)], s);
        }
        _ => {
            p.circle_stroke(c, 5.0, s);
            p.line_segment([c, c - vec2(0.0, 3.0)], s);
            p.line_segment([c, c + vec2(3.0, 1.0)], s);
        }
    }
}
