use crate::input::drive_ranged;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui, Widget};
use std::ops::RangeInclusive;

/// Horizontal slider with a glowing fill and a raised cap.
pub struct HSlider<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    default: Option<f32>,
    width: Option<f32>,
    accent: Accent,
    bipolar: bool,
    label: String,
}

impl<'a> HSlider<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self { value, lo, hi, default: None, width: None, accent: Accent::Amber, bipolar: false, label: "Slider".into() }
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    /// Fill grows from the centre.
    pub fn bipolar(mut self, b: bool) -> Self {
        self.bipolar = b;
        self
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.default = Some(v);
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
}

impl Widget for HSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let w = self.width.unwrap_or_else(|| ui.available_width().min(300.0));
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click_and_drag());
        let (x0, x1) = (rect.left() + 14.0, rect.right() - 14.0);
        if resp.drag_started() {
            if let Some(pos) = resp.interact_pointer_pos() {
                *self.value = denorm((pos.x - x0) / (x1 - x0), self.lo, self.hi);
                resp.mark_changed();
            }
        }
        let default = self.default.unwrap_or(if self.bipolar { (self.lo + self.hi) * 0.5 } else { self.lo });
        drive_ranged(ui, &mut resp, self.value, self.lo, self.hi, default, false, x1 - x0);
        let n = norm(*self.value, self.lo, self.hi);
        let val = *self.value as f64;
        let name = self.label.clone();
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, name.clone()));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent);
        let cy = rect.center().y;
        let slot = Rect::from_min_max(pos2(rect.left() + 4.0, cy - 6.0), pos2(rect.right() - 4.0, cy + 6.0));
        sk.well(p, slot, 6.0);
        let cx = x0 + (x1 - x0) * n;
        let zero = if self.bipolar { (x0 + x1) / 2.0 } else { x0 };
        if self.bipolar {
            p.line_segment([pos2(zero, cy - 11.0), pos2(zero, cy + 11.0)], Stroke::new(1.0, sk.icon_off));
        }
        let fill = Rect::from_min_max(pos2(cx.min(zero), cy - 3.0), pos2(cx.max(zero), cy + 3.0));
        if fill.width() > 0.5 {
            glow_rect(p, fill, 3.0, acc.solid, sk.glow * 0.6);
            hgrad_rrect(p, fill, 3.0, acc.lo, acc.hi);
        }
        let c = pos2(cx, cy);
        sk.raised_disc(p, c, 12.0);
        sk.dial_face(p, c, 8.0);
        p.circle_filled(c, 2.3, acc.solid);
        resp
    }
}
