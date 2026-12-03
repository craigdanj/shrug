use crate::paint::*;
use crate::skin::{Accent, Skin};
use crate::widgets::{Fader, Knob, Lcd, Meter, Panel, ToggleKey};
use egui::{vec2, Align2, FontId, Rect, Sense, Ui};

/// Fader position (`0..=1`) to decibels: `-60 dB` at the bottom, `+6 dB` at the top.
pub fn fader_db(v: f32) -> f32 {
    -60.0 + 66.0 * v.clamp(0.0, 1.0)
}

/// Everything a [`ChannelStrip`] edits or shows.
#[derive(Clone, Debug)]
pub struct ChannelState {
    pub name: String,
    pub accent: Accent,
    pub phase: bool,
    pub input: bool,
    pub bypass: bool,
    pub inserts: [Option<String>; 2],
    /// High, mid and low band, `0..=1` with `0.5` flat.
    pub eq: [f32; 3],
    /// `-1.0` (left) to `1.0` (right).
    pub pan: f32,
    /// `0.0..=1.0`, see [`fader_db`].
    pub fader: f32,
    /// Left and right meter levels, `0..=1`. Written by your audio thread, read by the strip.
    pub level: [f32; 2],
    pub solo: bool,
    pub mute: bool,
    pub arm: bool,
}

impl ChannelState {
    pub fn new(name: impl Into<String>, accent: Accent) -> Self {
        Self {
            name: name.into(),
            accent,
            phase: false,
            input: true,
            bypass: false,
            inserts: [None, None],
            eq: [0.5; 3],
            pan: 0.0,
            fader: 0.74,
            level: [0.0; 2],
            solo: false,
            mute: false,
            arm: false,
        }
    }
}

/// What happened inside a [`ChannelStrip`] this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChannelOutput {
    /// Any control changed.
    pub changed: bool,
    /// Index of an insert slot that was clicked.
    pub insert_clicked: Option<usize>,
}

/// One mixer channel: name plate, phase / input / bypass keys, insert slots, three EQ knobs,
/// pan, fader with meter, dB readout and solo / mute / record-arm.
pub struct ChannelStrip<'a> {
    state: &'a mut ChannelState,
    width: f32,
}

impl<'a> ChannelStrip<'a> {
    pub fn new(state: &'a mut ChannelState) -> Self {
        Self { state, width: 160.0 }
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ChannelOutput {
        let sk = Skin::of(ui);
        let st = self.state;
        let mut out = ChannelOutput::default();
        let acc = sk.accent(st.accent);
        Panel::module().margin(12.0).width(self.width).show(ui, |ui| {
            let w = ui.available_width();
            ui.spacing_mut().item_spacing = vec2(4.0, 9.0);

            let (tag, _) = ui.allocate_exact_size(vec2(w, 5.0), Sense::hover());
            hgrad_rrect(ui.painter(), tag, 2.5, acc.lo, acc.hi);

            let name_accent = if matches!(st.accent, Accent::Blue | Accent::Violet) { Accent::Blue } else { Accent::Amber };
            ui.add(Lcd::new(st.name.clone()).accent(name_accent).size(vec2(w, 30.0)));

            let row = |ui: &mut Ui, total: f32, add: &mut dyn FnMut(&mut Ui)| {
                ui.horizontal(|ui| {
                    ui.add_space(((w - total) / 2.0).max(0.0));
                    add(ui);
                });
            };

            row(ui, 3.0 * 30.0 + 8.0, &mut |ui| {
                out.changed |= ui.add(ToggleKey::new(&mut st.phase, "Ø").width(30.0).accent(Accent::Teal)).changed();
                out.changed |= ui.add(ToggleKey::new(&mut st.input, "IN").width(30.0).accent(Accent::Teal)).changed();
                out.changed |= ui.add(ToggleKey::new(&mut st.bypass, "FX").width(30.0).accent(Accent::Amber)).changed();
            });

            for i in 0..st.inserts.len() {
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
                if resp.clicked() {
                    out.insert_clicked = Some(i);
                }
                if ui.is_rect_visible(rect) {
                    let p = ui.painter();
                    sk.field_well(p, rect, 12.0);
                    let name = st.inserts[i].as_deref();
                    sk.led(p, rect.left_center() + vec2(12.0, 0.0), 3.0, name.map(|_| acc.solid));
                    p.text(
                        rect.left_center() + vec2(24.0, 0.0),
                        Align2::LEFT_CENTER,
                        name.unwrap_or("empty").to_uppercase(),
                        FontId::proportional(10.0),
                        if name.is_some() { sk.text } else { sk.text_dim },
                    );
                }
            }

            let knob_w = 44.0;
            row(ui, 3.0 * knob_w + 2.0 * 2.0, &mut |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, l) in st.eq.iter_mut().zip(["HI", "MID", "LO"]) {
                    out.changed |= ui.add(Knob::new(v, 0.0..=1.0).size(30.0).accent(st.accent).label(l).default_value(0.5).bipolar(true)).changed();
                }
            });

            row(ui, knob_w, &mut |ui| {
                out.changed |= ui.add(Knob::new(&mut st.pan, -1.0..=1.0).size(46.0).accent(st.accent).label("PAN").bipolar(true)).changed();
            });

            row(ui, 54.0 + 4.0 + 32.0, &mut |ui| {
                out.changed |= ui.add(Fader::new(&mut st.fader, 0.0..=1.0).label(format!("{} fader", st.name)).default_value(0.74)).changed();
                ui.add(Meter::new(&st.level).warm(st.level[0].max(st.level[1]) > 0.85));
            });

            let db = if st.fader <= 0.001 { "−∞ dB".to_string() } else { format!("{:.1} dB", fader_db(st.fader)).replace('-', "−") };
            ui.add(Lcd::new(db).accent(Accent::Amber).size(vec2(w, 26.0)));

            row(ui, 3.0 * 30.0 + 8.0, &mut |ui| {
                out.changed |= ui.add(ToggleKey::new(&mut st.solo, "S").width(30.0).accent(Accent::Teal)).changed();
                out.changed |= ui.add(ToggleKey::new(&mut st.mute, "M").width(30.0).accent(Accent::Amber)).changed();
                out.changed |= ui.add(ToggleKey::new(&mut st.arm, "R").width(30.0).accent(Accent::Coral)).changed();
            });
        });
        out
    }
}

#[allow(dead_code)]
fn _keep(_: Rect) {}
