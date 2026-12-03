use crate::input::drive_ranged;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui, Widget};
use std::ops::RangeInclusive;

/// Vertical fader in a recessed slot with a machined cap.
pub struct Fader<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    default: Option<f32>,
    size: egui::Vec2,
    accent: Accent,
    label: String,
}

impl<'a> Fader<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self { value, lo, hi, default: None, size: vec2(54.0, 200.0), accent: Accent::Amber, label: "Fader".into() }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.default = Some(v);
        self
    }
    /// Accessible name.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
}

impl Widget for Fader<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let travel = rect.height() - 36.0;
        let default = self.default.unwrap_or(self.lo);
        let top = rect.top() + 18.0;
        // click on the slot jumps the cap there
        if resp.drag_started() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let cur = top + (1.0 - norm(*self.value, self.lo, self.hi)) * travel;
                if (pos.y - cur).abs() > 11.0 {
                    *self.value = denorm(1.0 - (pos.y - top) / travel, self.lo, self.hi);
                    resp.mark_changed();
                }
            }
        }
        drive_ranged(ui, &mut resp, self.value, self.lo, self.hi, default, true, travel);
        let n = norm(*self.value, self.lo, self.hi);
        let val = *self.value as f64;
        let name = self.label.clone();
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, name.clone()));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let cx = rect.center().x;
        let slot = Rect::from_min_max(pos2(cx - 8.0, rect.top() + 6.0), pos2(cx + 8.0, rect.bottom() - 6.0));
        sk.well(p, slot, 8.0);
        p.line_segment([pos2(cx, slot.top() + 12.0), pos2(cx, slot.bottom() - 12.0)], Stroke::new(2.0, black(0.8)));
        for i in 0..5 {
            let y = rect.top() + 14.0 + i as f32 * (rect.height() - 28.0) / 4.0;
            p.circle_filled(pos2(cx - 20.0, y), 1.6, sk.icon_off);
            p.circle_filled(pos2(cx + 20.0, y), 1.6, sk.icon_off);
        }
        let cy = top + (1.0 - n) * travel;
        if !sk.is_skeuo() {
            let acc = sk.accent(self.accent).solid;
            p.line_segment([pos2(cx, cy), pos2(cx, slot.bottom() - 12.0)], Stroke::new(3.0, acc));
        }
        let cap = Rect::from_center_size(pos2(cx, cy), vec2(38.0, 18.0));
        if sk.is_skeuo() {
            shadow_rect(p, cap, 5.0, vec2(0.0, 3.0), 5.0, 0.5 * sk.shadow);
        }
        sk.grad_rect(p, cap, sk.r(5.0), sk.cap);
        sk.outline_rect(p, cap, sk.r(5.0));
        for dy in [-4.0, 0.0, 4.0] {
            p.line_segment([pos2(cx - 13.0, cy + dy), pos2(cx + 13.0, cy + dy)], Stroke::new(1.3, black(0.7)));
            if sk.is_skeuo() {
                p.line_segment([pos2(cx - 13.0, cy + dy + 1.3), pos2(cx + 13.0, cy + dy + 1.3)], Stroke::new(1.0, white(0.1)));
            }
        }
        resp
    }
}
