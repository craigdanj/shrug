use crate::icons::Icon;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use crate::widgets::IconButton;
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget};

/// Glass display tinted by an accent colour, showing a glowing value.
pub struct Lcd {
    text: String,
    label: Option<String>,
    unit: Option<String>,
    accent: Accent,
    size: egui::Vec2,
}

impl Lcd {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), label: None, unit: None, accent: Accent::Blue, size: vec2(150.0, 92.0) }
    }
    /// Small caption in the top-left corner.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = Some(u.into());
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

impl Widget for Lcd {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            let acc = sk.accent(self.accent);
            let bg = (mix(Color32::BLACK, acc.lo, 0.10), mix(Color32::BLACK, acc.lo, 0.38));
            sk.grad_rect(p, rect, sk.r(12.0), bg);
            p.rect_stroke(rect, sk.r(12.0), Stroke::new(1.0, if sk.is_skeuo() { white(0.08) } else { sk.edge }), StrokeKind::Inside);
            if let Some(l) = &self.label {
                p.text(rect.left_top() + vec2(14.0, 15.0), Align2::LEFT_CENTER, l, FontId::proportional(10.0), acc.solid);
            }
            let big = FontId::monospace((rect.height() * 0.42).clamp(12.0, 40.0));
            let has_label = self.label.is_some();
            let y = if has_label { rect.bottom() - rect.height() * 0.30 } else { rect.center().y };
            let tw = p.layout_no_wrap(self.text.clone(), big.clone(), Color32::WHITE).size().x;
            let x = if has_label { rect.left() + 14.0 } else { rect.center().x - tw / 2.0 - if self.unit.is_some() { 8.0 } else { 0.0 } };
            sk.glow_text(p, pos2(x, y), Align2::LEFT_CENTER, &self.text, big, acc.solid);
            if let Some(u) = &self.unit {
                p.text(pos2(x + tw + 6.0, y + 4.0), Align2::LEFT_CENTER, u, FontId::proportional(14.0), acc.solid);
            }
        }
        resp
    }
}

/// Small inset readout: caption plus glowing value.
pub struct Chip {
    label: String,
    value: String,
    accent: Accent,
}

impl Chip {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { label: label.into(), value: value.into(), accent: Accent::Amber }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Chip {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let lf = sk.font_label();
        let vf = FontId::monospace(14.0);
        let lw = ui.painter().layout_no_wrap(self.label.to_uppercase(), lf.clone(), Color32::WHITE).size().x;
        let vw = ui.painter().layout_no_wrap(self.value.clone(), vf.clone(), Color32::WHITE).size().x;
        let (rect, resp) = ui.allocate_exact_size(vec2(lw + vw + 32.0, 32.0), Sense::hover());
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            sk.field_well(p, rect, sk.r(10.0));
            p.text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, self.label.to_uppercase(), lf, sk.label);
            sk.glow_text(p, pos2(rect.left() + 20.0 + lw, rect.center().y), Align2::LEFT_CENTER, &self.value, vf, sk.accent(self.accent).solid);
        }
        resp
    }
}

/// What the user clicked in a [`PresetBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresetAction {
    None,
    Save,
    Load,
    Prev,
    Next,
    Settings,
}

/// Preset name pill with save / load buttons inside and previous / next / settings outside.
pub struct PresetBar<'a> {
    name: &'a str,
    width: f32,
}

impl<'a> PresetBar<'a> {
    pub fn new(name: &'a str) -> Self {
        Self { name, width: 520.0 }
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
    pub fn show(self, ui: &mut Ui) -> PresetAction {
        let sk = Skin::of(ui);
        let (rect, _) = ui.allocate_exact_size(vec2(self.width + 190.0, 46.0), Sense::hover());
        let pill = Rect::from_min_size(rect.min, vec2(self.width, 46.0));
        sk.field_well(ui.painter(), pill, 23.0);
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, self.name, FontId::proportional(14.0), sk.text);
        let mut act = PresetAction::None;
        let mut btn = |ui: &mut Ui, c: egui::Pos2, icon: Icon, a: PresetAction, name: &str| {
            if ui.put(Rect::from_center_size(c, vec2(30.0, 30.0)), IconButton::action(icon).ghost(true).size(30.0).name(name)).clicked() {
                act = a;
            }
        };
        btn(ui, pill.left_center() + vec2(23.0, 0.0), Icon::Save, PresetAction::Save, "Save preset");
        btn(ui, pill.right_center() - vec2(23.0, 0.0), Icon::Load, PresetAction::Load, "Load preset");
        btn(ui, pos2(pill.right() + 30.0, pill.center().y), Icon::Prev, PresetAction::Prev, "Previous preset");
        btn(ui, pos2(pill.right() + 70.0, pill.center().y), Icon::Next, PresetAction::Next, "Next preset");
        btn(ui, pos2(pill.right() + 150.0, pill.center().y), Icon::Settings, PresetAction::Settings, "Settings");
        act
    }
}
