use crate::icons::{paint_icon, Icon};
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Response, Sense, Stroke, Ui, Widget};

fn text_w(ui: &Ui, s: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(s.to_string(), font, Color32::WHITE).size().x
}

fn toggle(resp: &mut Response, on: &mut Option<&mut bool>) {
    if resp.clicked() {
        if let Some(v) = on.as_deref_mut() {
            *v = !*v;
        }
        resp.mark_changed();
    }
}

fn lit(on: &Option<&mut bool>) -> bool {
    on.as_deref().copied().unwrap_or(false)
}

/// Raised pill button with an uppercase label. Use [`PushButton::toggle`] for a latching version.
pub struct PushButton<'a> {
    text: String,
    on: Option<&'a mut bool>,
    accent: Accent,
    height: f32,
}

impl<'a> PushButton<'a> {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), on: None, accent: Accent::Teal, height: 30.0 }
    }
    pub fn toggle(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { text: text.into(), on: Some(on), accent: Accent::Teal, height: 30.0 }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
}

impl Widget for PushButton<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let font = FontId::proportional(10.5);
        let text = self.text.to_uppercase();
        let size = vec2(text_w(ui, &text, font.clone()) + 38.0, self.height);
        let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
        toggle(&mut resp, &mut self.on);
        let on = lit(&self.on);
        let label = self.text.clone();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            sk.raised_rect(p, rect, rect.height() / 2.0, resp.is_pointer_button_down_on());
            let col = if on { sk.accent(self.accent).solid } else { sk.label };
            if on {
                sk.glow_text(p, rect.center(), Align2::CENTER_CENTER, &text, font, col);
            } else {
                p.text(rect.center(), Align2::CENTER_CENTER, &text, font, col);
            }
        }
        resp
    }
}

/// Small inset key such as S / M / R. Lit state glows in the accent colour.
pub struct ToggleKey<'a> {
    on: &'a mut bool,
    text: String,
    accent: Accent,
    width: f32,
}

impl<'a> ToggleKey<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { on, text: text.into(), accent: Accent::Teal, width: 34.0 }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
}

impl Widget for ToggleKey<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.width, 28.0), Sense::click());
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let (on, label) = (*self.on, self.text.clone());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, label.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            sk.field_well(p, rect, sk.r(4.0));
            let acc = sk.accent(self.accent).solid;
            if on {
                p.rect_stroke(rect, sk.r(4.0), Stroke::new(1.0, alpha(acc, 0.45)), egui::StrokeKind::Inside);
                sk.glow_text(p, rect.center(), Align2::CENTER_CENTER, &self.text, FontId::monospace(13.0), acc);
            } else {
                p.text(rect.center(), Align2::CENTER_CENTER, &self.text, FontId::monospace(13.0), sk.text_dim);
            }
        }
        resp
    }
}

/// Round raised button with a glowing icon (power, phase, cue, tool buttons...).
pub struct IconButton<'a> {
    icon: Icon,
    on: Option<&'a mut bool>,
    accent: Accent,
    size: f32,
    ghost: bool,
    name: String,
}

impl<'a> IconButton<'a> {
    /// Latching button.
    pub fn new(on: &'a mut bool, icon: Icon) -> Self {
        Self { icon, on: Some(on), accent: Accent::Teal, size: 38.0, ghost: false, name: format!("{icon:?}") }
    }
    /// Momentary button; check `.clicked()` on the response.
    pub fn action(icon: Icon) -> Self {
        Self { icon, on: None, accent: Accent::Teal, size: 38.0, ghost: false, name: format!("{icon:?}") }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    /// Outline-only circle (preset arrows, zoom buttons).
    pub fn ghost(mut self, g: bool) -> Self {
        self.ghost = g;
        self
    }
    /// Accessible name.
    pub fn name(mut self, n: impl Into<String>) -> Self {
        self.name = n.into();
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.size, self.size), Sense::click());
        toggle(&mut resp, &mut self.on);
        let on = lit(&self.on);
        let name = self.name.clone();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let c = rect.center();
            let r = self.size / 2.0 - 1.0;
            let down = resp.is_pointer_button_down_on();
            let col = if on {
                sk.accent(self.accent).solid
            } else if resp.hovered() {
                sk.text
            } else {
                sk.icon_off
            };
            let off = if down { vec2(0.0, 1.0) } else { vec2(0.0, 0.0) };
            if self.ghost {
                p.circle_stroke(c, r - 2.0, Stroke::new(1.0, if resp.hovered() { sk.label } else { sk.icon_off }));
                paint_icon(p, self.icon, c + off, self.size * 0.42, sk.label, 0.0);
            } else {
                sk.raised_disc(p, c, r);
                sk.dial_face(p, c, r - 3.0);
                paint_icon(p, self.icon, c + off, self.size * 0.42, col, if on { sk.glow } else { 0.0 });
            }
        }
        resp
    }
}

/// Wide rectangular transport key that sinks when latched.
pub struct TransportKey<'a> {
    icon: Icon,
    on: Option<&'a mut bool>,
    accent: Accent,
    name: String,
}

impl<'a> TransportKey<'a> {
    pub fn new(on: &'a mut bool, icon: Icon) -> Self {
        Self { icon, on: Some(on), accent: Accent::Teal, name: format!("{icon:?}") }
    }
    pub fn action(icon: Icon) -> Self {
        Self { icon, on: None, accent: Accent::Teal, name: format!("{icon:?}") }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn name(mut self, n: impl Into<String>) -> Self {
        self.name = n.into();
        self
    }
}

impl Widget for TransportKey<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(54.0, 44.0), Sense::click());
        toggle(&mut resp, &mut self.on);
        let on = lit(&self.on);
        let name = self.name.clone();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            sk.raised_rect(p, rect, sk.r(12.0), on || resp.is_pointer_button_down_on());
            let col = if on { sk.accent(self.accent).solid } else { sk.label };
            paint_icon(p, self.icon, rect.center(), 20.0, col, if on { sk.glow } else { 0.0 });
        }
        resp
    }
}

/// Large round inset latch with a two-line label ("FX\nONLY"). Glows from beneath when on.
pub struct RoundLatch<'a> {
    on: &'a mut bool,
    text: String,
    accent: Accent,
    size: f32,
}

impl<'a> RoundLatch<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { on, text: text.into(), accent: Accent::Teal, size: 66.0 }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for RoundLatch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.size, self.size), Sense::click());
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let (on, name) = (*self.on, self.text.replace('\n', " "));
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let c = rect.center();
            let r = self.size / 2.0;
            let acc = sk.accent(self.accent).solid;
            if sk.is_skeuo() {
                // raised bezel with a recessed latch face inside
                sk.raised_disc(p, c, r);
                let inner = r - 5.0;
                p.circle_filled(c, inner + 1.0, black(0.5));
                radial_circle(p, c + vec2(0.0, 1.0), inner, mix(sk.field, white(1.0), if on { 0.02 } else { 0.07 }), mix(sk.field, black(1.0), 0.25));
                p.circle_stroke(c, inner, Stroke::new(1.0, black(0.55)));
                if on {
                    for i in 0..5 {
                        let k = i as f32 / 5.0;
                        p.circle_stroke(c + vec2(0.0, k * 3.0), inner - 1.0 - k * 5.0, Stroke::new(1.5, alpha(acc, 0.16 * sk.glow)));
                    }
                }
            } else {
                p.circle_filled(c, r, sk.field);
            }
            p.circle_stroke(c, r, Stroke::new(1.0, if on { alpha(acc, 0.5) } else { sk.edge }));
            let col = if on { acc } else { sk.label };
            let lines: Vec<&str> = self.text.split('\n').collect();
            let y0 = c.y - (lines.len() as f32 - 1.0) * 6.0;
            for (i, l) in lines.iter().enumerate() {
                let pos = pos2(c.x, y0 + i as f32 * 12.0);
                if on {
                    sk.glow_text(p, pos, Align2::CENTER_CENTER, l, FontId::proportional(9.0), col);
                } else {
                    p.text(pos, Align2::CENTER_CENTER, l, FontId::proportional(9.0), col);
                }
            }
        }
        resp
    }
}

/// Inset toggle switch.
pub struct Switch<'a> {
    on: &'a mut bool,
    accent: Accent,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool) -> Self {
        Self { on, accent: Accent::Amber }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(48.0, 26.0), Sense::click());
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let on = *self.on;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, "Switch"));
        if ui.is_rect_visible(rect) {
            let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.1);
            let p = ui.painter();
            let acc = sk.accent(self.accent);
            sk.field_well(p, rect, 13.0);
            if t > 0.0 {
                glow_rect(p, rect.shrink(2.0), 11.0, acc.solid, sk.glow * t * 0.5);
                p.rect_filled(rect.shrink(1.0), 12.0, alpha(acc.solid, 0.25 * t));
            }
            let c = pos2(rect.left() + 13.0 + 22.0 * t, rect.center().y);
            sk.drop_shadow_disc(p, c, 10.0);
            let g = (mix(sk.cap.0, acc.hi, t), mix(sk.cap.1, acc.lo, t));
            sk.grad_disc(p, c, 10.0, g);
            p.circle_stroke(c, 10.0, Stroke::new(1.0, sk.edge));
        }
        resp
    }
}

/// Inset checkbox with a glowing tick.
pub struct Checkbox<'a> {
    on: &'a mut bool,
    text: String,
    accent: Accent,
}

impl<'a> Checkbox<'a> {
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        Self { on, text: text.into(), accent: Accent::Teal }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let tw = text_w(ui, &self.text.to_uppercase(), sk.font_label());
        let (rect, mut resp) = ui.allocate_exact_size(vec2(22.0 + 10.0 + tw, 22.0), Sense::click());
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let (on, name) = (*self.on, self.text.clone());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let b = Rect::from_min_size(rect.min, vec2(22.0, 22.0));
            sk.field_well(p, b, sk.r(6.0));
            if on {
                paint_icon(p, Icon::Check, b.center(), 14.0, sk.accent(self.accent).solid, sk.glow);
            }
            sk.label_text(p, pos2(b.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, &self.text);
        }
        resp
    }
}
