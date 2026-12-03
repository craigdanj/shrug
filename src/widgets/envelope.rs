use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget};

/// ADSR values, each normalised to `0.0..=1.0` (time shares for A/D/R, level for S).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Default for Adsr {
    fn default() -> Self {
        Self { attack: 0.3, decay: 0.4, sustain: 0.55, release: 0.6 }
    }
}

/// Envelope editor with draggable handles.
pub struct EnvelopeEditor<'a> {
    env: &'a mut Adsr,
    size: egui::Vec2,
    accent: Accent,
}

impl<'a> EnvelopeEditor<'a> {
    pub fn new(env: &'a mut Adsr) -> Self {
        Self { env, size: vec2(340.0, 160.0), accent: Accent::Amber }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t) * (1.0 - t)
}

impl Widget for EnvelopeEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::hover());
        let area = Rect::from_min_max(rect.min + vec2(18.0, 16.0), rect.max - vec2(18.0, 26.0));
        let seg = area.width() * 0.26;
        let hold = area.width() * 0.22;
        let (ytop, ybot) = (area.top(), area.bottom());
        let nodes = |e: &Adsr| {
            let p0 = pos2(area.left(), ybot);
            let p1 = pos2(p0.x + e.attack * seg, ytop);
            let p2 = pos2(p1.x + e.decay * seg, ybot - e.sustain * (ybot - ytop));
            let p3 = pos2(p2.x + hold, p2.y);
            let p4 = pos2(p3.x + e.release * seg, ybot);
            [p0, p1, p2, p3, p4]
        };
        let n = nodes(self.env);
        let mut changed = false;
        for (i, idx) in [1usize, 2, 4].into_iter().enumerate() {
            let r = ui.interact(Rect::from_center_size(n[idx], vec2(22.0, 22.0)), resp.id.with(i), Sense::drag());
            if r.dragged() {
                if let Some(pos) = r.interact_pointer_pos() {
                    let e = &mut *self.env;
                    match idx {
                        1 => e.attack = ((pos.x - n[0].x) / seg).clamp(0.0, 1.0),
                        2 => {
                            e.decay = ((pos.x - n[1].x) / seg).clamp(0.0, 1.0);
                            e.sustain = ((ybot - pos.y) / (ybot - ytop)).clamp(0.0, 1.0);
                        }
                        _ => e.release = ((pos.x - n[3].x) / seg).clamp(0.0, 1.0),
                    }
                    changed = true;
                }
            }
        }
        if changed {
            resp.mark_changed();
        }
        let n = nodes(self.env);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Envelope editor"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent);
        sk.glass(p, rect, sk.r(14.0));
        for i in 1..4 {
            let y = ytop + (ybot - ytop) * i as f32 / 4.0;
            p.line_segment([pos2(area.left() - 8.0, y), pos2(area.right() + 8.0, y)], Stroke::new(1.0, white(0.05)));
        }
        for q in [n[1], n[2], n[3]] {
            p.extend(Shape::dashed_line(&[pos2(q.x, rect.top() + 8.0), pos2(q.x, ybot + 6.0)], Stroke::new(1.0, white(0.14)), 2.0, 4.0));
        }
        let mut pts: Vec<Pos2> = vec![n[0], n[1]];
        for i in 1..=16 {
            let t = i as f32 / 16.0;
            pts.push(pos2(n[1].x + (n[2].x - n[1].x) * t, n[1].y + (n[2].y - n[1].y) * ease(t)));
        }
        pts.push(n[3]);
        for i in 1..=16 {
            let t = i as f32 / 16.0;
            pts.push(pos2(n[3].x + (n[4].x - n[3].x) * t, n[3].y + (n[4].y - n[3].y) * ease(t)));
        }
        fill_under(p, &pts, ybot, alpha(acc.solid, 0.35), alpha(acc.solid, 0.0));
        let total = pts.len() - 1;
        for i in 0..total {
            let col = mix(acc.hi, acc.lo, i as f32 / total as f32);
            if sk.glow > 0.0 {
                p.line_segment([pts[i], pts[i + 1]], Stroke::new(7.0, alpha(col, 0.12 * sk.glow)));
            }
            p.line_segment([pts[i], pts[i + 1]], Stroke::new(3.0, col));
        }
        for q in [n[1], n[2], n[4]] {
            sk.raised_disc(p, q, 8.0);
            sk.dial_face(p, q, 5.0);
            p.circle_filled(q, 2.3, acc.solid);
        }
        for (x, t) in [
            ((n[0].x + n[1].x) / 2.0, "A"),
            ((n[1].x + n[2].x) / 2.0, "D"),
            ((n[2].x + n[3].x) / 2.0, "S"),
            ((n[3].x + n[4].x) / 2.0, "R"),
        ] {
            p.text(pos2(x, rect.bottom() - 11.0), Align2::CENTER_CENTER, t, egui::FontId::monospace(10.0), sk.label);
        }
        resp
    }
}
