use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

/// State of one drum pad.
#[derive(Clone, Debug, Default)]
pub struct Pad {
    pub name: String,
    /// Steady lit LED (assigned or latched).
    pub latched: bool,
    /// Selected for editing (teal LED).
    pub selected: bool,
    /// Trigger glow, 1.0 when just hit; decays automatically while the grid is shown.
    pub hit: f32,
}

impl Pad {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
}

/// Grid of rubber drum pads. [`PadGrid::show`] returns the index of a pad pressed this frame.
pub struct PadGrid<'a> {
    pads: &'a mut [Pad],
    cols: usize,
    pad_h: f32,
    accent: Accent,
}

impl<'a> PadGrid<'a> {
    pub fn new(pads: &'a mut [Pad], cols: usize) -> Self {
        Self { pads, cols: cols.max(1), pad_h: 62.0, accent: Accent::Amber }
    }
    pub fn pad_height(mut self, h: f32) -> Self {
        self.pad_h = h;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let sk = Skin::of(ui);
        let gap = 10.0;
        let rows = self.pads.len().div_ceil(self.cols);
        let w = ui.available_width();
        let cw = (w - gap * (self.cols as f32 - 1.0)) / self.cols as f32;
        let (rect, _) = ui.allocate_exact_size(vec2(w, rows as f32 * self.pad_h + (rows as f32 - 1.0).max(0.0) * gap), Sense::hover());
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        let acc = sk.accent(self.accent);
        let teal = sk.accent(Accent::Teal).solid;
        let dark = Color32::from_rgb(0x2a, 0x16, 0x04);
        let mut triggered = None;
        for (i, pad) in self.pads.iter_mut().enumerate() {
            let (r, c) = (i / self.cols, i % self.cols);
            let cell = Rect::from_min_size(pos2(rect.left() + c as f32 * (cw + gap), rect.top() + r as f32 * (self.pad_h + gap)), vec2(cw, self.pad_h));
            let resp = ui.interact(cell, ui.id().with(("pad", i)), Sense::click());
            let name = pad.name.clone();
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
            if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
                pad.hit = 1.0;
                triggered = Some(i);
            }
            if pad.hit > 0.0 {
                pad.hit = (pad.hit - dt * 2.5).max(0.0);
                ui.ctx().request_repaint();
            }
            if !ui.is_rect_visible(cell) {
                continue;
            }
            let p = ui.painter();
            let rad = sk.r(12.0);
            let down = resp.is_pointer_button_down_on();
            if pad.hit > 0.0 {
                glow_rect(p, cell, rad, acc.solid, sk.glow * pad.hit);
                let (top, bot) = (mix(sk.key.0, acc.hi, pad.hit), mix(sk.key.1, acc.lo, pad.hit));
                sk.grad_rect(p, cell, rad, (top, bot));
                p.rect_stroke(cell, rad, Stroke::new(1.0, sk.edge), StrokeKind::Inside);
            } else {
                sk.raised_rect(p, cell, rad, down);
            }
            let led = if pad.hit > 0.4 {
                Some(sk.text)
            } else if pad.selected {
                Some(teal)
            } else if pad.latched {
                Some(acc.solid)
            } else {
                None
            };
            sk.led(p, cell.left_top() + vec2(14.0, 14.0), 4.0, led);
            let col = if pad.hit > 0.5 {
                dark
            } else if pad.selected {
                teal
            } else {
                sk.label
            };
            p.text(cell.left_bottom() + vec2(11.0, -12.0), Align2::LEFT_CENTER, pad.name.to_uppercase(), FontId::proportional(10.0), col);
        }
        triggered
    }
}
