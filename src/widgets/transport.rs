use crate::icons::Icon;
use crate::skin::{Accent, Skin};
use crate::widgets::{Chip, Lcd, Meter, NumberField, Panel, TransportKey};
use egui::{vec2, Ui};

/// State edited by a [`TransportBar`].
#[derive(Clone, Debug)]
pub struct TransportState {
    pub playing: bool,
    pub recording: bool,
    pub looping: bool,
    pub tempo: f32,
    /// Song position in beats from the start.
    pub position: f32,
    /// Beats per bar, for the bars.beats.ticks display.
    pub beats_per_bar: u32,
    /// DSP load `0..=1`, shown as a percentage chip.
    pub cpu: f32,
    /// Output level `[left, right]`, `0..=1`.
    pub level: [f32; 2],
}

impl Default for TransportState {
    fn default() -> Self {
        Self { playing: false, recording: false, looping: false, tempo: 120.0, position: 0.0, beats_per_bar: 4, cpu: 0.0, level: [0.0; 2] }
    }
}

impl TransportState {
    /// `bar.beat.tick` display string (1-based, 960 ticks per beat).
    pub fn position_text(&self) -> String {
        let bpb = self.beats_per_bar.max(1) as f32;
        let bar = (self.position / bpb).floor() as i32 + 1;
        let beat_in_bar = self.position.rem_euclid(bpb);
        let beat = beat_in_bar.floor() as i32 + 1;
        let tick = ((beat_in_bar - beat_in_bar.floor()) * 960.0) as i32;
        format!("{bar:03}.{beat}.{tick:03}")
    }

    /// Advance the position by `dt` seconds if playing. Call once per frame for a demo;
    /// a real host will set `position` from the audio engine instead.
    pub fn advance(&mut self, dt: f32) {
        if self.playing {
            self.position += dt * self.tempo / 60.0;
        }
    }
}

/// What the user did in a [`TransportBar`] this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct TransportOutput {
    /// Return-to-start was pressed (position has already been reset).
    pub returned: bool,
    /// Stop was pressed (`playing` has been cleared).
    pub stopped: bool,
    /// Any state value changed.
    pub changed: bool,
}

/// Complete transport strip: return / stop / play / record / loop keys, a position display,
/// tempo field, CPU chip and output meter.
pub struct TransportBar<'a> {
    state: &'a mut TransportState,
}

impl<'a> TransportBar<'a> {
    pub fn new(state: &'a mut TransportState) -> Self {
        Self { state }
    }

    pub fn show(self, ui: &mut Ui) -> TransportOutput {
        let st = self.state;
        let mut out = TransportOutput::default();
        let _ = Skin::of(ui);
        Panel::module().margin(10.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                if ui.add(TransportKey::action(Icon::Return).name("Return to start")).clicked() {
                    st.position = 0.0;
                    out.returned = true;
                    out.changed = true;
                }
                if ui.add(TransportKey::action(Icon::Stop).name("Stop")).clicked() {
                    st.playing = false;
                    st.recording = false;
                    out.stopped = true;
                    out.changed = true;
                }
                out.changed |= ui.add(TransportKey::new(&mut st.playing, Icon::Play).accent(Accent::Teal).name("Play")).changed();
                out.changed |= ui.add(TransportKey::new(&mut st.recording, Icon::Record).accent(Accent::Coral).name("Record")).changed();
                out.changed |= ui.add(TransportKey::new(&mut st.looping, Icon::Loop).accent(Accent::Amber).name("Loop")).changed();
                ui.add_space(6.0);
                ui.add(Lcd::new(st.position_text()).label("BAR.BEAT.TICK").accent(Accent::Blue).size(vec2(190.0, 60.0)));
                out.changed |= ui.add(NumberField::new(&mut st.tempo, 20.0..=300.0).label("TEMPO").suffix(" BPM").decimals(1).width(170.0)).changed();
                ui.add(Chip::new("CPU", format!("{:.0}%", st.cpu * 100.0)));
                ui.add(Meter::new(&st.level).size(vec2(44.0, 56.0)).scale(false));
            });
        });
        out
    }
}
