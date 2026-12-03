use crate::input::drive_ranged;
use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align, Align2, Key, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, Widget};
use std::ops::RangeInclusive;

/// Inset numeric field. Drag horizontally to change, double-click to type a value.
pub struct NumberField<'a> {
    value: &'a mut f32,
    lo: f32,
    hi: f32,
    label: String,
    suffix: String,
    decimals: usize,
    accent: Accent,
    width: f32,
}

impl<'a> NumberField<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        let (lo, hi) = range.into_inner();
        Self { value, lo, hi, label: String::new(), suffix: String::new(), decimals: 2, accent: Accent::Blue, width: 190.0 }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }
    /// Unit shown after the number, e.g. `" ms"`.
    pub fn suffix(mut self, s: impl Into<String>) -> Self {
        self.suffix = s.into();
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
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

impl Widget for NumberField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.width, 40.0), Sense::click_and_drag());
        let id = resp.id;
        let acc = sk.accent(self.accent);
        let rad = sk.r(12.0);
        let mut editing: Option<String> = ui.data(|d| d.get_temp(id));
        let mut entering = false;
        if resp.double_clicked() && editing.is_none() {
            editing = Some(format!("{:.*}", self.decimals, *self.value));
            entering = true;
        } else if editing.is_none() {
            drive_ranged(ui, &mut resp, self.value, self.lo, self.hi, self.lo, false, 320.0);
        }
        let name = self.label.clone();
        let val = *self.value as f64;
        resp.widget_info(|| egui::WidgetInfo::slider(true, val, name.clone()));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        {
            let p = ui.painter();
            sk.field_well(p, rect, rad);
            sk.label_text(p, pos2(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, &self.label);
        }
        if let Some(mut buf) = editing {
            let p = ui.painter();
            p.rect_stroke(rect, rad, Stroke::new(1.0, sk.accent(Accent::Teal).solid), StrokeKind::Inside);
            let te_rect = Rect::from_min_max(pos2(rect.center().x - 10.0, rect.top() + 6.0), pos2(rect.right() - 12.0, rect.bottom() - 6.0));
            let te = ui.put(
                te_rect,
                TextEdit::singleline(&mut buf).frame(false).horizontal_align(Align::RIGHT).font(sk.font_value()).text_color(acc.solid),
            );
            if entering {
                te.request_focus();
            }
            if te.lost_focus() {
                if !ui.input(|i| i.key_pressed(Key::Escape)) {
                    let cleaned: String = buf.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
                    if let Ok(v) = cleaned.parse::<f32>() {
                        *self.value = v.clamp(self.lo, self.hi);
                        resp.mark_changed();
                    }
                }
                ui.data_mut(|d| d.remove::<String>(id));
            } else {
                ui.data_mut(|d| d.insert_temp(id, buf));
            }
        } else {
            let p = ui.painter();
            let text = format!("{:.*}{}", self.decimals, *self.value, self.suffix);
            sk.glow_text(p, pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, &text, sk.font_value(), acc.solid);
            let n = norm(*self.value, self.lo, self.hi);
            let line = Rect::from_min_max(
                pos2(rect.left() + rad * 0.5, rect.bottom() - 3.0),
                pos2(rect.left() + rad * 0.5 + (rect.width() - rad) * n, rect.bottom() - 0.5),
            );
            if line.width() > 1.0 {
                hgrad_rrect(p, line, 1.5, acc.lo, acc.hi);
            }
        }
        resp
    }
}
