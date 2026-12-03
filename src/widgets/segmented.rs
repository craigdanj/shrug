use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Response, Sense, Ui, Widget};

fn run(ui: &mut Ui, selected: &mut usize, items: &[&str], accent: Accent, tabs: bool) -> Response {
    let sk = Skin::of(ui);
    let font = FontId::proportional(12.5);
    let ws: Vec<f32> = items
        .iter()
        .map(|t| ui.painter().layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x + if tabs { 30.0 } else { 34.0 })
        .collect();
    let pad = 4.0;
    let total = vec2(ws.iter().sum::<f32>() + pad * 2.0, 30.0 + pad * 2.0);
    let (rect, mut resp) = ui.allocate_exact_size(total, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let rad = if tabs { sk.r(12.0) } else { rect.height() / 2.0 };
    sk.field_well(ui.painter(), rect, rad);
    let acc = sk.accent(accent).solid;
    let mut x = rect.left() + pad;
    for (i, t) in items.iter().enumerate() {
        let item = Rect::from_min_size(pos2(x, rect.top() + pad), vec2(ws[i], 30.0));
        x += ws[i];
        let r = ui.interact(item, resp.id.with(i), Sense::click());
        let on = *selected == i;
        let label = t.to_string();
        r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label.clone()));
        if r.clicked() && !on {
            *selected = i;
            resp.mark_changed();
        }
        let p = ui.painter();
        if on {
            sk.raised_rect(p, item, if tabs { sk.r(9.0) } else { item.height() / 2.0 }, false);
            sk.glow_text(p, item.center(), Align2::CENTER_CENTER, t, font.clone(), acc);
        } else {
            p.text(item.center(), Align2::CENTER_CENTER, t, font.clone(), if r.hovered() { sk.label } else { sk.text_dim });
        }
    }
    resp
}

/// Pill-shaped segmented switch: an inset track with a raised active segment.
pub struct Segmented<'a> {
    selected: &'a mut usize,
    items: &'a [&'a str],
    accent: Accent,
}

impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, items: &'a [&'a str]) -> Self {
        Self { selected, items, accent: Accent::Amber }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        run(ui, self.selected, self.items, self.accent, false)
    }
}

/// Tab strip with squarer corners.
pub struct Tabs<'a> {
    selected: &'a mut usize,
    items: &'a [&'a str],
    accent: Accent,
}

impl<'a> Tabs<'a> {
    pub fn new(selected: &'a mut usize, items: &'a [&'a str]) -> Self {
        Self { selected, items, accent: Accent::Amber }
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Tabs<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        run(ui, self.selected, self.items, self.accent, true)
    }
}
