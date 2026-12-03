use crate::paint::*;
use crate::skin::Skin;
use egui::{vec2, Align, InnerResponse, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Chassis,
    Module,
    Card,
    Screen,
}

/// Background panels. By default a panel hugs its content in both directions: the background
/// follows the content size measured on the previous frame (egui repaints once when it changes).
/// Use [`Panel::width`] for a fixed width or [`Panel::fill_width`] to stretch to the available width.
pub struct Panel {
    kind: Kind,
    margin: f32,
    width: Option<f32>,
    fill: bool,
    title: Option<String>,
}

impl Panel {
    fn make(kind: Kind, margin: f32) -> Self {
        Self { kind, margin, width: None, fill: false, title: None }
    }
    /// Large outer housing of a plugin.
    pub fn chassis() -> Self {
        Self::make(Kind::Chassis, 28.0)
    }
    /// Raised section inside a chassis.
    pub fn module() -> Self {
        Self::make(Kind::Module, 18.0)
    }
    /// Gallery card.
    pub fn card() -> Self {
        Self::make(Kind::Card, 20.0)
    }
    /// Inset display bezel for glass screens.
    pub fn screen() -> Self {
        Self::make(Kind::Screen, 6.0)
    }
    pub fn margin(mut self, m: f32) -> Self {
        self.margin = m;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    /// Stretch to the available width instead of hugging the content.
    pub fn fill_width(mut self) -> Self {
        self.fill = true;
        self
    }
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let sk = Skin::of(ui);
        let id = ui.auto_id_with(("egui_audio_panel", self.kind as u8));
        let last: Option<(f32, f32)> = ui.ctx().data(|d| d.get_temp(id));
        let avail = ui.available_rect_before_wrap();
        let m = self.margin;
        let fixed = self.width.or(self.fill.then(|| avail.width()));
        let origin = avail.min;
        if let Some((lw, lh)) = last {
            paint_bg(&sk, ui, self.kind, Rect::from_min_size(origin, vec2(fixed.unwrap_or(lw), lh)));
        }
        let layout_w = fixed.unwrap_or(avail.width());
        let inner = Rect::from_min_size(origin + vec2(m, m), vec2((layout_w - 2.0 * m).max(1.0), (avail.height() - 2.0 * m).max(1.0)));
        let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Min)));
        if let Some(t) = &self.title {
            child.label(RichText::new(t.to_uppercase()).font(sk.font_title()).color(sk.label).strong());
            child.add_space(8.0);
        }
        let r = add(&mut child);
        let h = child.min_rect().height() + 2.0 * m;
        let w = fixed.unwrap_or_else(|| (child.min_rect().width() + 2.0 * m).min(avail.width()));
        let total = Rect::from_min_size(origin, vec2(w, h));
        let resp = ui.allocate_rect(total, Sense::hover());
        ui.ctx().data_mut(|d| d.insert_temp(id, (w, h)));
        if last.map_or(true, |(lw, lh)| (lh - h).abs() > 0.5 || (lw - w).abs() > 0.5) {
            ui.ctx().request_repaint();
        }
        InnerResponse::new(r, resp)
    }
}

fn paint_bg(sk: &Skin, ui: &Ui, kind: Kind, rect: Rect) {
    let p = ui.painter();
    match kind {
        Kind::Chassis => {
            let rad = sk.r(34.0);
            if sk.is_skeuo() {
                shadow_rect(p, rect, rad, vec2(0.0, 14.0), 26.0, 0.45 * sk.shadow);
            }
            sk.grad_rect(p, rect, rad, sk.chassis);
            p.rect_stroke(rect, rad, Stroke::new(1.0, if sk.is_skeuo() { white(0.12) } else { sk.edge }), StrokeKind::Inside);
        }
        Kind::Module => {
            let rad = sk.r(24.0);
            sk.drop_shadow_rect(p, rect, rad, 12.0);
            p.rect_filled(rect, rad, sk.module);
            if sk.is_skeuo() {
                p.line_segment([rect.left_top() + vec2(rad, 1.0), rect.right_top() + vec2(-rad, 1.0)], Stroke::new(1.0, white(0.07 * sk.shine)));
            } else {
                p.rect_stroke(rect, rad, Stroke::new(1.0, sk.edge), StrokeKind::Inside);
            }
        }
        Kind::Card => {
            let rad = sk.r(22.0);
            sk.drop_shadow_rect(p, rect, rad, 14.0);
            p.rect_filled(rect, rad, sk.card);
            if sk.is_skeuo() {
                p.line_segment([rect.left_top() + vec2(rad, 1.0), rect.right_top() + vec2(-rad, 1.0)], Stroke::new(1.0, white(0.07 * sk.shine)));
            } else {
                p.rect_stroke(rect, rad, Stroke::new(1.0, sk.edge), StrokeKind::Inside);
            }
        }
        Kind::Screen => sk.field_well(p, rect, sk.r(22.0)),
    }
}
