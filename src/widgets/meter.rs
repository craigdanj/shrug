use crate::paint::*;
use crate::skin::Skin;
use egui::{pos2, vec2, Align2, FontId, Rect, Response, Sense, Ui, Widget};

/// Segmented level meter. Pass one level per channel, each in `0.0..=1.0`.
pub struct Meter<'a> {
    levels: &'a [f32],
    peaks: Option<&'a [f32]>,
    size: egui::Vec2,
    warm: bool,
    scale: bool,
}

impl<'a> Meter<'a> {
    pub fn new(levels: &'a [f32]) -> Self {
        Self { levels, peaks: None, size: vec2(32.0, 200.0), warm: false, scale: false }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    /// Peak-hold markers, one per channel.
    pub fn peaks(mut self, p: &'a [f32]) -> Self {
        self.peaks = Some(p);
        self
    }
    /// Warm (red to orange) instead of cool (teal) colours.
    pub fn warm(mut self, w: bool) -> Self {
        self.warm = w;
        self
    }
    /// Draw a dB scale to the right of the bars; widens the widget by 58 points.
    pub fn scale(mut self, s: bool) -> Self {
        self.scale = s;
        self
    }
}

impl Widget for Meter<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let mut size = self.size;
        if self.scale {
            size.x += 58.0;
        }
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let n = self.levels.len().max(1);
        let bar_w = (self.size.x - 2.0 - (n as f32 - 1.0) * 2.0) / n as f32;
        let (y0, y1) = (rect.top() + 10.0, rect.bottom() - 10.0);
        let g = if self.warm { sk.meter_warm } else { sk.meter_cool };
        let h = y1 - y0;
        for (i, lvl) in self.levels.iter().enumerate() {
            let x = rect.left() + 1.0 + i as f32 * (bar_w + 2.0);
            let bar = Rect::from_min_max(pos2(x, y0), pos2(x + bar_w, y1));
            p.rect_filled(bar, 2.0, black(0.55));
            let lit_top = y1 - h * lvl.clamp(0.0, 1.0);
            // dim full bar, then the bright lit part (gradient runs across the whole bar)
            for (top, k) in [(y0, 0.2), (lit_top, 1.0)] {
                if top >= y1 {
                    continue;
                }
                let r = Rect::from_min_max(pos2(x, top), pos2(x + bar_w, y1));
                let col = |y: f32| alpha(mix(g.0, g.1, (y - y0) / h), k);
                let mut m = egui::epaint::Mesh::default();
                m.colored_vertex(r.left_top(), col(r.top()));
                m.colored_vertex(r.right_top(), col(r.top()));
                m.colored_vertex(r.right_bottom(), col(r.bottom()));
                m.colored_vertex(r.left_bottom(), col(r.bottom()));
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                p.add(egui::Shape::mesh(m));
            }
            if let Some(pk) = self.peaks.and_then(|v| v.get(i)) {
                let y = y1 - h * pk.clamp(0.0, 1.0);
                p.rect_filled(Rect::from_min_size(pos2(x, y - 1.0), vec2(bar_w, 2.0)), 0.0, sk.text);
            }
            let mut y = y0;
            while y < y1 {
                p.rect_filled(Rect::from_min_size(pos2(x, y + 2.0), vec2(bar_w, 1.0)), 0.0, sk.module);
                y += 3.0;
            }
        }
        if self.scale {
            let sx = rect.left() + self.size.x + 8.0;
            for (i, t) in ["0", "8", "16", "24", "32", "40", "48", "56"].iter().enumerate() {
                let y = y0 + h * i as f32 / 7.0;
                p.text(pos2(sx, y), Align2::LEFT_CENTER, format!("- {t}"), FontId::monospace(9.0), sk.text_dim);
            }
        }
        resp
    }
}
