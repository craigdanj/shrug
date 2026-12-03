use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget};
use std::ops::RangeInclusive;

fn is_black(p: u8) -> bool {
    matches!(p % 12, 1 | 3 | 6 | 8 | 10)
}

/// Keys currently sounding, plus what changed during the last frame.
#[derive(Clone, Debug, Default)]
pub struct KeyboardState {
    /// MIDI notes that are held down (by mouse, or set by you from MIDI input).
    pub held: Vec<u8>,
    /// Notes that went down this frame because of the mouse.
    pub pressed: Vec<u8>,
    /// Notes that went up this frame because of the mouse.
    pub released: Vec<u8>,
}

/// Clickable piano keyboard. Press and slide across keys to glissando.
/// Notes you put in [`KeyboardState::held`] light up too, so incoming MIDI can be shown.
pub struct PianoKeyboard<'a> {
    state: &'a mut KeyboardState,
    lowest: u8,
    octaves: usize,
    accent: Accent,
    height: f32,
    key_width: Option<f32>,
}

impl<'a> PianoKeyboard<'a> {
    /// Starts at C2 and spans three octaves.
    pub fn new(state: &'a mut KeyboardState) -> Self {
        Self { state, lowest: 36, octaves: 3, accent: Accent::Amber, height: 120.0, key_width: None }
    }
    /// Lowest key; use a C for a clean left edge.
    pub fn lowest(mut self, note: u8) -> Self {
        self.lowest = note;
        self
    }
    pub fn octaves(mut self, o: usize) -> Self {
        self.octaves = o.max(1);
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    /// Fixed white-key width instead of filling the available width.
    pub fn key_width(mut self, w: f32) -> Self {
        self.key_width = Some(w);
        self
    }
}

impl Widget for PianoKeyboard<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let whites: Vec<u8> = (self.lowest..self.lowest.saturating_add((self.octaves * 12) as u8)).filter(|n| !is_black(*n)).collect();
        let nw = whites.len().max(1) as f32;
        let kw = self.key_width.unwrap_or(((ui.available_width() - 12.0) / nw).clamp(14.0, 40.0));
        let (rect, resp) = ui.allocate_exact_size(vec2(kw * nw + 12.0, self.height + 12.0), Sense::click_and_drag());
        let keys = Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(kw * nw, self.height));
        let bw = kw * 0.62;
        let bh = self.height * 0.62;

        // geometry of every key
        let mut rects: Vec<(u8, Rect, bool)> = Vec::new();
        let mut wi = 0.0f32;
        for n in self.lowest..self.lowest.saturating_add((self.octaves * 12) as u8) {
            if is_black(n) {
                let x = keys.left() + wi * kw - bw / 2.0;
                rects.push((n, Rect::from_min_size(pos2(x, keys.top()), vec2(bw, bh)), true));
            } else {
                rects.push((n, Rect::from_min_size(pos2(keys.left() + wi * kw, keys.top()), vec2(kw, self.height)), false));
                wi += 1.0;
            }
        }
        let key_at = |pos: egui::Pos2| -> Option<u8> {
            rects
                .iter()
                .filter(|(_, r, b)| *b && r.contains(pos))
                .chain(rects.iter().filter(|(_, r, b)| !*b && r.contains(pos)))
                .map(|(n, _, _)| *n)
                .next()
        };

        // mouse interaction
        let id = resp.id.with("mouse_note");
        let prev: Option<u8> = ui.data(|d| d.get_temp(id)).flatten();
        let cur = if resp.is_pointer_button_down_on() { resp.interact_pointer_pos().and_then(key_at) } else { None };
        self.state.pressed.clear();
        self.state.released.clear();
        if cur != prev {
            if let Some(p) = prev {
                self.state.held.retain(|n| *n != p);
                self.state.released.push(p);
            }
            if let Some(c) = cur {
                if !self.state.held.contains(&c) {
                    self.state.held.push(c);
                }
                self.state.pressed.push(c);
            }
        }
        ui.data_mut(|d| d.insert_temp(id, cur));
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Piano keyboard"));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let acc = sk.accent(self.accent);
            sk.well(p, rect, sk.r(10.0));
            for (n, r, black_key) in rects.iter().filter(|(_, _, b)| !*b) {
                let down = self.state.held.contains(n);
                let rr = r.shrink2(vec2(0.5, 0.0));
                let g = if down { (mix(sk.white_key.0, acc.solid, 0.55), mix(sk.white_key.1, acc.solid, 0.75)) } else { sk.white_key };
                sk.grad_rect(p, rr, sk.r(3.0), g);
                p.rect_stroke(rr, sk.r(3.0), Stroke::new(1.0, sk.edge), StrokeKind::Inside);
                if n % 12 == 0 {
                    p.text(pos2(r.center().x, r.bottom() - 9.0), Align2::CENTER_CENTER, format!("C{}", n / 12 - 1), FontId::monospace(10.0), sk.text_dim);
                }
                let _ = black_key;
            }
            for (n, r, _) in rects.iter().filter(|(_, _, b)| *b) {
                let down = self.state.held.contains(n);
                if sk.is_skeuo() {
                    p.rect_filled(r.translate(vec2(1.5, 3.0)), sk.r(3.0), black(0.35));
                }
                let g = if down { (mix(sk.black_key.0, acc.solid, 0.5), mix(sk.black_key.1, acc.solid, 0.7)) } else { sk.black_key };
                sk.grad_rect(p, *r, sk.r(3.0), g);
                p.rect_stroke(*r, sk.r(3.0), Stroke::new(1.0, sk.edge), StrokeKind::Inside);
                if down {
                    glow_rect(p, *r, sk.r(3.0), acc.solid, sk.glow * 0.5);
                }
            }
        }
        resp
    }
}

/// Pitch-bend or modulation wheel. Drag vertically.
/// With [`Wheel::spring`] it returns to its centre value when released, like a pitch wheel.
pub struct Wheel<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    spring: bool,
    label: String,
    accent: Accent,
    size: egui::Vec2,
}

impl<'a> Wheel<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self { value, lo, hi, spring: false, label: String::new(), accent: Accent::Amber, size: vec2(46.0, 120.0) }
    }
    /// Pitch wheel: use range `-1.0..=1.0`, spring on.
    pub fn pitch(value: &'a mut f32) -> Self {
        Self::new(value, -1.0..=1.0).spring(true).label("PITCH")
    }
    /// Mod wheel: range `0.0..=1.0`, no spring.
    pub fn modulation(value: &'a mut f32) -> Self {
        Self::new(value, 0.0..=1.0).label("MOD")
    }
    pub fn spring(mut self, s: bool) -> Self {
        self.spring = s;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for Wheel<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let label_h = if self.label.is_empty() { 0.0 } else { 18.0 };
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.size.x, self.size.y + label_h), Sense::click_and_drag());
        let body = Rect::from_min_size(rect.min, self.size);
        let centre = (self.lo + self.hi) * 0.5;
        let default = if self.spring { centre } else { self.lo };
        let mut n = norm(*self.value, self.lo, self.hi);
        let before = *self.value;
        crate::input::drive_norm(ui, &mut resp, &mut n, true, body.height() * 1.4, norm(default, self.lo, self.hi));
        if self.spring && !resp.dragged() && !resp.is_pointer_button_down_on() {
            let c = norm(centre, self.lo, self.hi);
            if (n - c).abs() > 0.002 {
                n += (c - n) * (1.0 - (-ui.input(|i| i.stable_dt) * 18.0).exp());
                ui.ctx().request_repaint();
            } else {
                n = c;
            }
        }
        *self.value = denorm(n, self.lo, self.hi);
        if (*self.value - before).abs() > f32::EPSILON {
            resp.mark_changed();
        }
        let label = self.label.clone();
        let v = *self.value;
        resp.widget_info(|| egui::WidgetInfo::slider(true, v as f64, label.clone()));

        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let acc = sk.accent(self.accent);
            sk.well(p, body.expand(4.0).intersect(rect.expand(4.0)), sk.r(10.0));
            let slot = body.shrink2(vec2(6.0, 6.0));
            // cylinder: ridges slide with the value, shading fakes the curvature
            sk.grad_rect(p, slot, sk.r(6.0), sk.cap);
            let ridge = 7.0;
            let off = n * slot.height() * 3.0;
            let mut y = slot.top() + (off % ridge);
            while y < slot.bottom() {
                let t = (y - slot.top()) / slot.height();
                let curve = (1.0 - (t * 2.0 - 1.0).abs().powi(2)).clamp(0.0, 1.0);
                p.line_segment([pos2(slot.left() + 2.0, y), pos2(slot.right() - 2.0, y)], Stroke::new(1.5, black(0.25 + 0.2 * (1.0 - curve))));
                p.line_segment([pos2(slot.left() + 2.0, y + 1.5), pos2(slot.right() - 2.0, y + 1.5)], Stroke::new(1.0, white(0.1 * curve)));
                y += ridge;
            }
            // curvature shading top and bottom
            let band = slot.height() * 0.28;
            vgrad_rrect(p, Rect::from_min_size(slot.min, vec2(slot.width(), band)), sk.r(6.0), black(0.55), black(0.0));
            vgrad_rrect(p, Rect::from_min_size(pos2(slot.left(), slot.bottom() - band), vec2(slot.width(), band)), sk.r(6.0), black(0.0), black(0.6));
            p.rect_stroke(slot, sk.r(6.0), Stroke::new(1.0, sk.edge), StrokeKind::Inside);
            // value tick
            let ty = slot.bottom() - slot.height() * n;
            p.line_segment([pos2(rect.left() + 1.0, ty), pos2(slot.left() + 1.0, ty)], Stroke::new(2.0, acc.solid));
            p.line_segment([pos2(slot.right() - 1.0, ty), pos2(rect.right() - 1.0, ty)], Stroke::new(2.0, acc.solid));
            if label_h > 0.0 {
                sk.label_text(p, pos2(rect.center().x, rect.bottom() - 6.0), Align2::CENTER_CENTER, &self.label);
            }
        }
        resp
    }
}
