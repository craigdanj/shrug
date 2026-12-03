use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, FontId, Response, Sense, Shape, Stroke, Ui, Widget};

/// Two-axis pad with crosshair and a raised puck. Both values are `0.0..=1.0`.
pub struct XyPad<'a> {
    x: &'a mut f32,
    y: &'a mut f32,
    size: egui::Vec2,
    accent: Accent,
    labels: (String, String),
}

impl<'a> XyPad<'a> {
    pub fn new(x: &'a mut f32, y: &'a mut f32) -> Self {
        Self { x, y, size: vec2(340.0, 190.0), accent: Accent::Amber, labels: ("X".into(), "Y".into()) }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn labels(mut self, x: impl Into<String>, y: impl Into<String>) -> Self {
        self.labels = (x.into(), y.into());
        self
    }
}

impl Widget for XyPad<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let inner = rect.shrink(12.0);
        if resp.dragged() || resp.clicked() || resp.drag_started() {
            if let Some(pos) = resp.interact_pointer_pos() {
                *self.x = ((pos.x - inner.left()) / inner.width()).clamp(0.0, 1.0);
                *self.y = (1.0 - (pos.y - inner.top()) / inner.height()).clamp(0.0, 1.0);
                resp.mark_changed();
            }
        }
        let xv = *self.x as f64;
        let name = format!("XY pad {} {}", self.labels.0, self.labels.1);
        resp.widget_info(|| egui::WidgetInfo::slider(true, xv, name.clone()));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent).solid;
        sk.glass(p, rect, sk.r(16.0));
        for i in 1..4 {
            let x = inner.left() + inner.width() * i as f32 / 4.0;
            p.line_segment([pos2(x, inner.top()), pos2(x, inner.bottom())], Stroke::new(1.0, white(0.06)));
            let y = inner.top() + inner.height() * i as f32 / 4.0;
            p.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, white(0.06)));
        }
        let c = pos2(inner.left() + inner.width() * *self.x, inner.bottom() - inner.height() * *self.y);
        let st = Stroke::new(1.0, alpha(acc, 0.55));
        p.extend(Shape::dashed_line(&[pos2(c.x, inner.top()), pos2(c.x, inner.bottom())], st, 3.0, 4.0));
        p.extend(Shape::dashed_line(&[pos2(inner.left(), c.y), pos2(inner.right(), c.y)], st, 3.0, 4.0));
        p.circle_stroke(c, 24.0, Stroke::new(2.0, alpha(acc, 0.3)));
        sk.raised_disc(p, c, 15.0);
        sk.dial_face(p, c, 10.0);
        glow_disc(p, c, 3.5, acc, sk.glow);
        p.circle_filled(c, 3.5, acc);
        let f = FontId::proportional(9.0);
        p.text(rect.left_bottom() + vec2(14.0, -10.0), Align2::LEFT_CENTER, format!("{} →", self.labels.0.to_uppercase()), f.clone(), sk.text_dim);
        p.text(rect.left_top() + vec2(14.0, 12.0), Align2::LEFT_CENTER, format!("{} ↑", self.labels.1.to_uppercase()), f, sk.text_dim);
        resp
    }
}
