use crate::theme::{FontRole, tokens};
use egui::{
    Align2, Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, vec2,
};

#[derive(Clone, Debug)]
pub struct SliderRowOptions<'a> {
    pub label: &'a str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub color: Option<Color32>,
    pub decimals: usize,
    pub logarithmic: bool,
    pub width: Option<f32>,
}
impl<'a> SliderRowOptions<'a> {
    pub fn new(label: &'a str, min: f64, max: f64) -> Self {
        Self {
            label,
            min,
            max,
            step: 0.01,
            color: None,
            decimals: 2,
            logarithmic: false,
            width: None,
        }
    }
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }
    pub fn logarithmic(mut self, value: bool) -> Self {
        self.logarithmic = value;
        self
    }
}
pub struct SliderRow<'a> {
    pub value: &'a mut f64,
    pub options: SliderRowOptions<'a>,
}
impl<'a> SliderRow<'a> {
    pub fn new(value: &'a mut f64, options: SliderRowOptions<'a>) -> Self {
        Self { value, options }
    }
    pub fn show(self, ui: &mut Ui) -> Response {
        slider_row(ui, self.value, self.options)
    }
}
/// A single colored row with a normalized fill and a flat editable numeric cell.
/// Drag the row, use arrow keys while focused, or Ctrl-click the value to type.
pub fn slider_row(ui: &mut Ui, value: &mut f64, options: SliderRowOptions<'_>) -> Response {
    let t = tokens(ui.ctx());
    let color = options.color.unwrap_or(t.category_colors[2]);
    let (min, max) = if options.min.is_finite() && options.max.is_finite() {
        (options.min.min(options.max), options.min.max(options.max))
    } else {
        (0.0, 1.0)
    };
    let options = SliderRowOptions {
        decimals: options.decimals.min(12),
        ..options
    };
    let mut invalid = !value.is_finite();
    if invalid {
        *value = min;
    }
    let bounded = value.clamp(min, max);
    invalid |= bounded != *value;
    *value = bounded;
    let width = options.width.unwrap_or(ui.available_width()).max(60.0);
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(width, t.spacing.row_height), Sense::click_and_drag());
    let inner = rect.shrink(3.0);
    let fraction = normalized(*value, min, max, options.logarithmic);
    ui.painter().rect_filled(rect, t.corner_radius, t.control);
    ui.painter().rect_stroke(
        rect,
        t.corner_radius,
        Stroke::new(
            1.0,
            if response.has_focus() {
                t.focus
            } else {
                t.border
            },
        ),
        StrokeKind::Inside,
    );
    let filled = Rect::from_min_max(
        inner.min,
        pos2(
            inner.left() + inner.width() * fraction as f32,
            inner.bottom(),
        ),
    );
    ui.painter()
        .rect_filled(filled, 1, color.gamma_multiply(0.2));
    ui.painter().line_segment(
        [filled.right_top(), filled.right_bottom()],
        Stroke::new(1.0, color),
    );
    let mut next = None;
    if (response.dragged() || response.clicked())
        && !ui.input(|i| i.modifiers.ctrl)
        && let Some(point) = response.interact_pointer_pos()
    {
        next = Some(denormalized(
            ((point.x - inner.left()) / inner.width()).clamp(0.0, 1.0) as f64,
            min,
            max,
            options.logarithmic,
        ));
    }
    if response.has_focus() {
        let direction = ui.input(|i| {
            i.key_pressed(egui::Key::ArrowRight) as i8 - i.key_pressed(egui::Key::ArrowLeft) as i8
        });
        if direction != 0 {
            next = Some(*value + direction as f64 * options.step.max(f64::EPSILON));
        }
    }
    if let Some(next) = next {
        let quantized = quantize(next, min, max, options.step);
        if *value != quantized {
            *value = quantized;
            response.mark_changed();
        }
    }
    let formatted = format!("{:.*}", options.decimals, *value);
    let value_width = (formatted.chars().count() as f32 * 6.5 + 10.0).clamp(34.0, 100.0);
    let value_rect = Rect::from_min_max(
        pos2(rect.right() - value_width, rect.top() + 2.0),
        rect.right_bottom() - vec2(3.0, 2.0),
    );
    let label_clip = Rect::from_min_max(rect.min, value_rect.left_bottom());
    ui.painter().with_clip_rect(label_clip).text(
        inner.left_center() + vec2(4.0, 0.0),
        Align2::LEFT_CENTER,
        options.label,
        t.font(FontRole::Label),
        color,
    );
    let number = ui
        .scope_builder(UiBuilder::new().max_rect(value_rect), |ui| {
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
            ui.visuals_mut().override_text_color = Some(color);
            ui.spacing_mut().button_padding = Vec2::ZERO;
            ui.style_mut().drag_value_text_style = egui::TextStyle::Button;
            ui.put(
                value_rect,
                egui::DragValue::new(value)
                    .range(min..=max)
                    .speed(options.step.max(0.000001))
                    .min_decimals(options.decimals)
                    .max_decimals(options.decimals),
            )
        })
        .inner;
    if number.changed() {
        *value = quantize(*value, min, max, options.step);
        response.mark_changed();
    }
    if invalid {
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value, options.label));
    response
}
fn normalized(value: f64, min: f64, max: f64, logarithmic: bool) -> f64 {
    if max <= min {
        return 0.0;
    }
    if logarithmic && min > 0.0 {
        ((value.ln() - min.ln()) / (max.ln() - min.ln())).clamp(0.0, 1.0)
    } else {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    }
}
fn denormalized(fraction: f64, min: f64, max: f64, logarithmic: bool) -> f64 {
    if logarithmic && min > 0.0 {
        (min.ln() + fraction * (max.ln() - min.ln())).exp()
    } else {
        min + fraction * (max - min)
    }
}
fn quantize(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let value = if step.is_finite() && step > 0.0 {
        min + ((value - min) / step).round() * step
    } else {
        value
    };
    value.clamp(min, max)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalization_matches_range_and_log_endpoints() {
        assert_eq!(normalized(0.5, 0.0, 1.0, false), 0.5);
        assert!((normalized(10.0, 1.0, 100.0, true) - 0.5).abs() < 1e-9);
        assert_eq!(denormalized(1.0, 0.0001, 100.0, true), 100.0_f64.ln().exp());
    }
    #[test]
    fn quantization_uses_the_declared_origin() {
        assert!((quantize(0.24, 0.1, 1.0, 0.1) - 0.2).abs() < 1e-9);
        assert_eq!(quantize(4.0, 0.0, 3.0, 1.0), 3.0);
    }
}
