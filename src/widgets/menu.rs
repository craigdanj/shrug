use crate::icons::{paint_icon, Icon};
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, FontId, Response, Sense, Stroke, Ui, Widget};

/// Skinned menu row, for use inside `Response::context_menu` or any popup.
pub struct MenuItem {
    text: String,
    shortcut: Option<String>,
    danger: bool,
    checked: bool,
}

impl MenuItem {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), shortcut: None, danger: false, checked: false }
    }
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    pub fn danger(mut self, d: bool) -> Self {
        self.danger = d;
        self
    }
    pub fn checked(mut self, c: bool) -> Self {
        self.checked = c;
        self
    }
}

impl Widget for MenuItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let w = ui.available_width().max(190.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
        let label = self.text.clone();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone()));
        if ui.is_rect_visible(rect) {
            let p = ui.painter();
            if resp.hovered() {
                sk.raised_rect(p, rect.shrink2(vec2(2.0, 1.0)), sk.r(8.0), false);
            }
            let col = if self.danger {
                sk.accent(Accent::Coral).solid
            } else if resp.hovered() {
                sk.text
            } else {
                sk.label
            };
            p.text(pos2(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, &self.text, FontId::proportional(12.5), col);
            if let Some(s) = &self.shortcut {
                p.text(pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, s, FontId::monospace(11.0), sk.text_dim);
            } else if self.checked {
                paint_icon(p, Icon::Check, pos2(rect.right() - 18.0, rect.center().y), 12.0, sk.accent(Accent::Amber).solid, sk.glow);
            }
        }
        resp
    }
}

/// Thin separator line between menu groups.
pub fn menu_separator(ui: &mut Ui) {
    let sk = Skin::of(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().max(190.0), 9.0), Sense::hover());
    ui.painter().line_segment([pos2(rect.left() + 10.0, rect.center().y), pos2(rect.right() - 10.0, rect.center().y)], Stroke::new(1.0, sk.edge));
}

/// Show a skinned tooltip with a live value while hovering `resp`.
pub fn tooltip(resp: Response, text: impl Into<String>) -> Response {
    let text = text.into();
    resp.on_hover_ui(move |ui| {
        let sk = Skin::of(ui);
        ui.label(egui::RichText::new(text.clone()).font(FontId::monospace(12.0)).color(sk.text));
    })
}
