use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Response, Sense, Shape, Stroke, Ui, Widget};

/// Patch socket. Pass `plugged(Some(accent))` to show a connected plug.
pub struct Jack {
    plugged: Option<Accent>,
    label: String,
}

impl Jack {
    pub fn new() -> Self {
        Self { plugged: None, label: String::new() }
    }
    pub fn plugged(mut self, a: Option<Accent>) -> Self {
        self.plugged = a;
        self
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
}

impl Default for Jack {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Jack {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, resp) = ui.allocate_exact_size(vec2(48.0, 52.0), Sense::click_and_drag());
        let name = self.label.clone();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let c = jack_center(rect);
            sk.raised_disc(p, c, 15.0);
            p.circle_filled(c, 10.0, black(0.9));
            if let Some(a) = self.plugged {
                sk.grad_disc(p, c, 8.0, sk.cap);
                p.circle_stroke(c, 8.0, Stroke::new(1.0, sk.edge));
                let col = sk.accent(a).solid;
                glow_disc(p, c, 3.5, col, sk.glow);
                p.circle_filled(c, 3.5, col);
            } else if resp.hovered() {
                p.circle_stroke(c, 10.0, Stroke::new(1.0, sk.label));
            }
            p.text(pos2(rect.center().x, rect.bottom() - 8.0), Align2::CENTER_CENTER, self.label.to_uppercase(), FontId::proportional(10.0), sk.text_dim);
        }
        resp
    }
}

/// Where a [`Jack`]'s socket centre sits inside the rect of its response.
pub fn jack_center(rect: egui::Rect) -> Pos2 {
    pos2(rect.center().x, rect.top() + 18.0)
}

/// Draw a sleeved patch cable between two points with a gravity sag.
pub fn paint_cable(p: &Painter, a: Pos2, b: Pos2, color: Color32, sag: f32) {
    let ctrl = |q: Pos2| q + vec2(0.0, sag);
    let pts = [a, ctrl(a), ctrl(b), b];
    let mk = |w: f32, c: Color32, dy: f32| {
        let pts = pts.map(|q| q + vec2(0.0, dy));
        Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(w, c)))
    };
    p.add(mk(9.0, black(0.9), 0.0));
    p.add(mk(5.5, color, 0.0));
    p.add(mk(1.6, white(0.28), -1.8));
}
