use crate::input::drive_ranged;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget};
use std::ops::RangeInclusive;

/// Curved selector track with lit jacks and labels, for mode lists (MID / SIDE / STEREO ...).
pub struct Rocker<'a> {
    selected: &'a mut usize,
    items: &'a [&'a str],
    accent: Accent,
}

impl<'a> Rocker<'a> {
    pub fn new(selected: &'a mut usize, items: &'a [&'a str]) -> Self {
        Self { selected, items, accent: Accent::Teal }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

fn bez(t: f32, p0: Pos2, p1: Pos2, p3: Pos2) -> Pos2 {
    let m = 1.0 - t;
    let k = m * m * m;
    let a = 3.0 * m * m * t + 3.0 * m * t * t;
    pos2(k * p0.x + a * p1.x + t * t * t * p3.x, k * p0.y + a * p1.y + t * t * t * p3.y)
}

impl Widget for Rocker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let n = self.items.len().max(2);
        let h = 44.0 * (n as f32 - 1.0) + 40.0;
        let (rect, mut resp) = ui.allocate_exact_size(vec2(190.0, h), Sense::hover());
        let o = rect.min.to_vec2();
        let (p0, p1, p3) = (pos2(120.0, 20.0) + o, pos2(76.0, h / 2.0) + o, pos2(120.0, h - 20.0) + o);
        let acc = sk.accent(self.accent).solid;
        let jack = |i: usize| bez(i as f32 / (n as f32 - 1.0), p0, p1, p3);
        for i in 0..self.items.len() {
            let row = Rect::from_center_size(pos2(rect.center().x, jack(i).y), vec2(rect.width(), 40.0));
            let r = ui.interact(row, resp.id.with(i), Sense::click());
            let (on, label) = (*self.selected == i, self.items[i].to_string());
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label.clone()));
            if r.clicked() && !on {
                *self.selected = i;
                resp.mark_changed();
            }
        }
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let pts: Vec<Pos2> = (0..=24).map(|i| bez(i as f32 / 24.0, p0, p1, p3)).collect();
        p.add(Shape::line(pts, Stroke::new(5.0, sk.well.0)));
        for (i, t) in self.items.iter().enumerate() {
            let c = jack(i);
            let on = *self.selected == i;
            sk.raised_disc(p, c, 7.5);
            sk.led(p, c, if on { 4.0 } else { 3.0 }, if on { Some(acc) } else { None });
            let col = if on { sk.text } else { sk.text_dim };
            p.text(c - vec2(16.0, 0.0), Align2::RIGHT_CENTER, t.to_uppercase(), FontId::proportional(11.0), col);
        }
        resp
    }
}

/// Dial that snaps between `count` detents shown as jacks around it.
pub struct DetentDial<'a> {
    selected: &'a mut usize,
    count: usize,
    size: f32,
    accent: Accent,
}

impl<'a> DetentDial<'a> {
    pub fn new(selected: &'a mut usize, count: usize) -> Self {
        Self { selected, count: count.max(2), size: 140.0, accent: Accent::Amber }
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for DetentDial<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.size, self.size), Sense::click_and_drag());
        let c = rect.center();
        let s = self.size / 140.0;
        if resp.dragged() || resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let d = pos - c;
                let a = d.x.atan2(-d.y).to_degrees().clamp(-135.0, 135.0);
                let i = (((a + 135.0) / 270.0) * (self.count as f32 - 1.0)).round() as usize;
                let i = i.min(self.count - 1);
                if i != *self.selected {
                    *self.selected = i;
                    resp.mark_changed();
                }
            }
        }
        let cur = *self.selected;
        resp.widget_info(|| egui::WidgetInfo::slider(true, cur as f64, "Detent selector"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent).solid;
        for i in 0..self.count {
            let a = -135.0 + 270.0 * i as f32 / (self.count as f32 - 1.0);
            let q = pol(c, 44.0 * s, a);
            sk.raised_disc(p, q, 6.5 * s);
            sk.led(p, q, if i == cur { 3.6 * s } else { 2.6 * s }, if i == cur { Some(acc) } else { None });
        }
        sk.raised_disc(p, c, 28.0 * s);
        sk.dial_face(p, c, 23.0 * s);
        let a = -135.0 + 270.0 * cur as f32 / (self.count as f32 - 1.0);
        let (i0, i1) = (pol(c, 9.0 * s, a), pol(c, 19.0 * s, a));
        glow_line(p, i0, i1, 3.4 * s, acc, sk.glow);
        round_line(p, i0, i1, 3.4 * s, acc);
        resp
    }
}

/// Large dial inside a recessed groove with coloured zone arcs.
pub struct MasterRing<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    size: f32,
    zones: Vec<(f32, f32, Accent)>,
}

impl<'a> MasterRing<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self {
            value,
            lo,
            hi,
            size: 210.0,
            zones: vec![(-130.0, -52.0, Accent::Coral), (52.0, 126.0, Accent::Blue), (146.0, 214.0, Accent::Amber)],
        }
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    /// Coloured arcs as `(from_deg, to_deg, accent)`, degrees clockwise from the top.
    pub fn zones(mut self, z: Vec<(f32, f32, Accent)>) -> Self {
        self.zones = z;
        self
    }
}

impl Widget for MasterRing<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.size, self.size), Sense::click_and_drag());
        drive_ranged(ui, &mut resp, self.value, self.lo, self.hi, self.lo, true, 220.0);
        let n = norm(*self.value, self.lo, self.hi);
        let val = *self.value as f64;
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, "Master ring"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let c = rect.center();
        let s = self.size / 200.0;
        p.circle_stroke(c, 88.0 * s, Stroke::new(20.0 * s, sk.well.0));
        p.circle_stroke(c, 98.5 * s, Stroke::new(1.0, white(0.06 * sk.shine)));
        for (a0, a1, acc) in &self.zones {
            let a = sk.accent(*acc);
            if sk.glow > 0.0 {
                arc_band(p, c, 88.0 * s, 13.0 * s, *a0, *a1, alpha(a.solid, 0.12 * sk.glow), alpha(a.solid, 0.12 * sk.glow));
            }
            arc_band(p, c, 88.0 * s, 8.0 * s, *a0, *a1, a.lo, a.hi);
            for e in [*a0, *a1] {
                p.circle_filled(pol(c, 88.0 * s, e), 4.5 * s, a.solid);
                p.circle_stroke(pol(c, 88.0 * s, e), 4.5 * s, Stroke::new(1.5, sk.edge));
            }
        }
        let va = -135.0 + 270.0 * n;
        let v = sk.accent(Accent::Violet);
        arc_band(p, c, 88.0 * s, 8.0 * s, va - 5.0, va + 5.0, v.solid, v.solid);
        sk.raised_disc(p, c, 66.0 * s);
        sk.dial_face(p, c, 56.0 * s);
        p.circle_stroke(c, 40.0 * s, Stroke::new(1.5, black(0.6)));
        resp
    }
}
