use crate::input::drive_ranged;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Response, Sense, Ui, Widget};
use std::ops::RangeInclusive;

/// Rotary knob with a glowing value arc.
///
/// Drag vertically to change, hold Shift for fine control, double-click to reset,
/// scroll or use the arrow keys when focused.
pub struct Knob<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    default: Option<f32>,
    size: f32,
    accent: Accent,
    label: Option<String>,
    readout: Option<String>,
    center: Option<(String, String)>,
    bipolar: bool,
    modulation: Option<(f32, f32)>,
    ticks: usize,
}

impl<'a> Knob<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self {
            value,
            lo,
            hi,
            default: None,
            size: 72.0,
            accent: Accent::Amber,
            label: None,
            readout: None,
            center: None,
            bipolar: false,
            modulation: None,
            ticks: 11,
        }
    }
    /// Diameter of the dial including the tick ring, in points.
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    /// Text under the label, e.g. `"2.4 kHz"`.
    pub fn readout(mut self, r: impl Into<String>) -> Self {
        self.readout = Some(r.into());
        self
    }
    /// Text inside the dial face: value and unit.
    pub fn center_text(mut self, value: impl Into<String>, unit: impl Into<String>) -> Self {
        self.center = Some((value.into(), unit.into()));
        self
    }
    /// Value arc starts from the centre (pan, bipolar gain).
    pub fn bipolar(mut self, b: bool) -> Self {
        self.bipolar = b;
        self
    }
    /// Live modulation range as normalised `(from, to)`; drawn as an outer ring.
    pub fn modulation(mut self, from: f32, to: f32) -> Self {
        self.modulation = Some((from, to));
        self
    }
    pub fn default_value(mut self, v: f32) -> Self {
        self.default = Some(v);
        self
    }
    pub fn ticks(mut self, n: usize) -> Self {
        self.ticks = n;
        self
    }
}

impl Widget for Knob<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let d = self.size;
        let extra = if self.label.is_some() { 16.0 } else { 0.0 } + if self.readout.is_some() { 15.0 } else { 0.0 };
        let (rect, mut resp) = ui.allocate_exact_size(vec2(d.max(44.0), d + extra), Sense::click_and_drag());
        let default = self.default.unwrap_or(if self.bipolar { (self.lo + self.hi) * 0.5 } else { self.lo });
        drive_ranged(ui, &mut resp, self.value, self.lo, self.hi, default, true, 160.0);
        let n = norm(*self.value, self.lo, self.hi);
        let val = *self.value as f64;
        let name = self.label.clone().unwrap_or_default();
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, name.clone()));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let c = pos2(rect.center().x, rect.top() + d / 2.0);
        let s = d / 100.0;
        let acc = sk.accent(self.accent);
        let a = -135.0 + 270.0 * n;
        let a0 = if self.bipolar { 0.0 } else { -135.0 };

        for i in 0..self.ticks {
            let ta = -135.0 + 270.0 * i as f32 / (self.ticks.max(2) - 1) as f32;
            let lit = ta >= a.min(a0) - 0.01 && ta <= a.max(a0) + 0.01;
            p.circle_filled(pol(c, 46.0 * s, ta), 1.5 * s, if lit { acc.solid } else { sk.icon_off.gamma_multiply(0.7) });
        }
        arc_band(p, c, 39.0 * s, 6.0 * s, -135.0, 135.0, sk.well.0, sk.well.0);
        if (a - a0).abs() > 1.0 {
            if sk.glow > 0.0 {
                arc_band(p, c, 39.0 * s, 9.0 * s, a0, a, alpha(acc.solid, 0.12 * sk.glow), alpha(acc.solid, 0.12 * sk.glow));
            }
            let (c0, c1) = if a >= a0 { (acc.lo, acc.hi) } else { (acc.hi, acc.lo) };
            arc_band(p, c, 39.0 * s, 5.0 * s, a0, a, c0, c1);
        }
        if let Some((m0, m1)) = self.modulation {
            arc_band(p, c, 43.8 * s, 2.2 * s, -135.0 + 270.0 * m0, -135.0 + 270.0 * m1, sk.mod_ring, sk.mod_ring);
        }
        sk.raised_disc(p, c, 30.0 * s);
        sk.dial_face(p, c, 25.5 * s);
        if let Some((v, u)) = &self.center {
            p.text(c + vec2(0.0, -3.0 * s), Align2::CENTER_CENTER, v, egui::FontId::monospace((16.0 * s).max(8.0)), sk.text);
            p.text(c + vec2(0.0, 10.0 * s), Align2::CENTER_CENTER, u, egui::FontId::proportional((8.0 * s).max(7.0)), sk.label);
        } else {
            let (i0, i1) = (pol(c, 11.0 * s, a), pol(c, 21.0 * s, a));
            glow_line(p, i0, i1, 3.4 * s, acc.solid, sk.glow);
            round_line(p, i0, i1, (3.4 * s).max(2.0), acc.solid);
        }
        let mut y = rect.top() + d + 8.0;
        if let Some(l) = &self.label {
            sk.label_text(p, pos2(rect.center().x, y), Align2::CENTER_CENTER, l);
            y += 15.0;
        }
        if let Some(r) = &self.readout {
            p.text(pos2(rect.center().x, y - 1.0), Align2::CENTER_CENTER, r, sk.font_value(), sk.text);
        }
        resp
    }
}
