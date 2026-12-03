use crate::paint::*;
use crate::skin::Skin;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui, Widget};

/// Scrollbar with a machined thumb. `pos` and `thumb` are fractions of the track (`0..=1`).
pub struct ScrollBar<'a> {
    pos: &'a mut f32,
    thumb: f32,
    vertical: bool,
    length: Option<f32>,
}

impl<'a> ScrollBar<'a> {
    pub fn horizontal(pos: &'a mut f32, thumb: f32) -> Self {
        Self { pos, thumb: thumb.clamp(0.05, 1.0), vertical: false, length: None }
    }
    pub fn vertical(pos: &'a mut f32, thumb: f32) -> Self {
        Self { pos, thumb: thumb.clamp(0.05, 1.0), vertical: true, length: None }
    }
    pub fn length(mut self, l: f32) -> Self {
        self.length = Some(l);
        self
    }
}

impl Widget for ScrollBar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let len = self.length.unwrap_or(if self.vertical { ui.available_height().min(300.0) } else { ui.available_width() });
        let size = if self.vertical { vec2(18.0, len) } else { vec2(len, 18.0) };
        let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let track = len - 4.0;
        let tl = track * self.thumb;
        let free = (track - tl).max(1.0);
        if resp.dragged() {
            let d = resp.drag_delta();
            *self.pos = (*self.pos + if self.vertical { d.y } else { d.x } / free).clamp(0.0, 1.0);
            resp.mark_changed();
        } else if resp.clicked() {
            if let Some(pt) = resp.interact_pointer_pos() {
                let at = if self.vertical { pt.y - rect.top() } else { pt.x - rect.left() };
                *self.pos = ((at - tl / 2.0 - 2.0) / free).clamp(0.0, 1.0);
                resp.mark_changed();
            }
        }
        if resp.hovered() {
            let s = ui.input(|i| if self.vertical { i.smooth_scroll_delta.y } else { i.smooth_scroll_delta.x });
            if s != 0.0 {
                *self.pos = (*self.pos - s / free).clamp(0.0, 1.0);
                resp.mark_changed();
            }
        }
        let val = *self.pos as f64;
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, "Scrollbar"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let slot = if self.vertical { rect.shrink2(vec2(3.0, 0.0)) } else { rect.shrink2(vec2(0.0, 3.0)) };
        sk.well(p, slot, 6.0);
        let off = 2.0 + free * *self.pos;
        let thumb = if self.vertical {
            Rect::from_min_size(pos2(rect.left() + 2.0, rect.top() + off), vec2(14.0, tl))
        } else {
            Rect::from_min_size(pos2(rect.left() + off, rect.top() + 2.0), vec2(tl, 14.0))
        };
        sk.drop_shadow_rect(p, thumb, 7.0, 3.0);
        sk.grad_rect(p, thumb, sk.r(7.0), sk.cap);
        sk.outline_rect(p, thumb, sk.r(7.0));
        for d in [-6.0, 0.0, 6.0] {
            let c = thumb.center();
            let (a, b) = if self.vertical { (pos2(c.x - 3.0, c.y + d), pos2(c.x + 3.0, c.y + d)) } else { (pos2(c.x + d, c.y - 3.0), pos2(c.x + d, c.y + 3.0)) };
            p.line_segment([a, b], Stroke::new(1.3, black(0.7)));
        }
        resp
    }
}
