use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget};

/// One step of a [`StepSequencer`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub on: bool,
    pub velocity: f32,
}

impl Default for Step {
    fn default() -> Self {
        Self { on: false, velocity: 0.8 }
    }
}

/// Row of step keys with LEDs above and velocity slots below.
/// Click or drag across keys to paint steps; drag in the lower lane to set velocity.
pub struct StepSequencer<'a> {
    steps: &'a mut [Step],
    playhead: Option<usize>,
    accent: Accent,
    key_h: f32,
}

impl<'a> StepSequencer<'a> {
    pub fn new(steps: &'a mut [Step]) -> Self {
        Self { steps, playhead: None, accent: Accent::Amber, key_h: 56.0 }
    }
    pub fn playhead(mut self, p: Option<usize>) -> Self {
        self.playhead = p;
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
    pub fn key_height(mut self, h: f32) -> Self {
        self.key_h = h;
        self
    }
}

impl Widget for StepSequencer<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let n = self.steps.len().max(1);
        let gap = 7.0;
        let w = ui.available_width();
        let cell = (w - gap * (n as f32 - 1.0)) / n as f32;
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, 17.0 + self.key_h + 12.0 + 52.0), Sense::click_and_drag());
        let key_top = rect.top() + 17.0;
        let vel_top = key_top + self.key_h + 12.0;
        let idx_at = |x: f32| (((x - rect.left()) / (cell + gap)).floor().max(0.0) as usize).min(n - 1);
        let pressed = resp.hovered() && ui.input(|i| i.pointer.primary_pressed());
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            if pressed {
                let region = (pos.y >= vel_top - 6.0) as u8;
                let paint = !self.steps[idx_at(pos.x)].on;
                ui.data_mut(|d| d.insert_temp(resp.id, (region, paint)));
            }
            if pressed || resp.dragged() {
                if let Some((region, paint)) = ui.data(|d| d.get_temp::<(u8, bool)>(resp.id)) {
                    let i = idx_at(pos.x);
                    if region == 0 {
                        if self.steps[i].on != paint {
                            self.steps[i].on = paint;
                            resp.mark_changed();
                        }
                    } else if self.steps[i].on {
                        self.steps[i].velocity = (1.0 - (pos.y - (vel_top + 2.0)) / 48.0).clamp(0.0, 1.0);
                        resp.mark_changed();
                    }
                }
            }
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Step sequencer"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent);
        let teal = sk.accent(Accent::Teal).solid;
        for (i, st) in self.steps.iter().enumerate() {
            let x = rect.left() + i as f32 * (cell + gap);
            let playing = self.playhead == Some(i);
            let led = if playing {
                Some(teal)
            } else if st.on {
                Some(acc.solid)
            } else {
                None
            };
            sk.led(p, pos2(x + cell / 2.0, rect.top() + 4.0), 4.0, led);
            let key = Rect::from_min_size(pos2(x, key_top), vec2(cell, self.key_h));
            let rad = sk.r(9.0);
            if st.on {
                glow_rect(p, key, rad, acc.solid, sk.glow * 0.5);
                sk.grad_rect(p, key, rad, (acc.hi, acc.lo));
                p.rect_stroke(key, rad, Stroke::new(1.0, sk.edge), StrokeKind::Inside);
                if sk.is_skeuo() {
                    p.line_segment([key.left_top() + vec2(rad, 1.0), key.right_top() + vec2(-rad, 1.0)], Stroke::new(1.0, white(0.4)));
                }
            } else {
                sk.raised_rect(p, key, rad, false);
                if i % 8 < 4 {
                    p.rect_filled(key, rad, white(0.035));
                }
            }
            if playing {
                p.rect_stroke(key.expand(1.0), rad, Stroke::new(2.0, teal), StrokeKind::Outside);
            }
            let slot = Rect::from_min_size(pos2(x + cell / 2.0 - 7.0, vel_top), vec2(14.0, 52.0));
            sk.well(p, slot, 7.0);
            if st.on {
                let h = 44.0 * st.velocity;
                let fill = Rect::from_min_max(pos2(slot.left() + 3.0, slot.bottom() - 2.0 - h), pos2(slot.right() - 3.0, slot.bottom() - 2.0));
                hgrad_rrect(p, fill, 3.0, acc.lo, acc.hi);
            }
        }
        resp
    }
}
