//! Every widget in one window, with a skin switcher.
//!
//! `cargo run --release --example gallery`
//! Optional: `GALLERY_TAB=2` opens on a given tab, `GALLERY_SKIN=1` starts with the flat skin.

use eframe::egui;
use egui::{pos2, vec2, Align, Layout, RichText, ScrollArea, Ui};
use egui_audio::*;

struct Gallery {
    skin: usize,
    tab: usize,
    knobs: [f32; 8],
    faders: [f32; 4],
    levels: [f32; 2],
    sl: [f32; 3],
    toggles: [bool; 8],
    seg: usize,
    tabs: usize,
    rocker: usize,
    detent: usize,
    ring: f32,
    number: f32,
    xy: (f32, f32),
    adsr: Adsr,
    eq: EqState,
    wave: WaveState,
    peaks: Vec<f32>,
    spectrum: Vec<f32>,
    bands: Vec<Band>,
    steps: Vec<Step>,
    pads: Vec<Pad>,
    scroll: f32,
    preset: String,
    channels: Vec<ChannelState>,
    roll: RollState,
    tool: usize,
    keys: KeyboardState,
    pitch: f32,
    modw: f32,
    transport: TransportState,
    t: f32,
}

fn noise(i: usize, seed: f32) -> f32 {
    ((i as f32 * 12.9898 + seed * 78.233).sin() * 43758.5453).fract().abs()
}

impl Gallery {
    fn new() -> Self {
        let peaks = (0..160).map(|i| (0.25 + 0.7 * noise(i, 1.0) * ((i as f32 / 160.0 * 9.0).sin().abs() * 0.6 + 0.4)).min(1.0)).collect();
        let spectrum = (0..96).map(|i| (0.75 - i as f32 / 140.0 + 0.2 * noise(i, 3.0) - 0.1).clamp(0.02, 1.0)).collect();
        let bands = (0..4)
            .map(|b| Band {
                bars: (0..14).map(|i| 0.2 + 0.7 * noise(i + b * 20, 5.0)).collect(),
                level: 0.55 - b as f32 * 0.06,
                accent: [Accent::Blue, Accent::Amber, Accent::Teal, Accent::Violet][b],
            })
            .collect();
        let mut steps = vec![Step::default(); 16];
        for i in [0, 3, 6, 8, 11, 14] {
            steps[i].on = true;
            steps[i].velocity = 0.5 + 0.5 * noise(i, 9.0);
        }
        let names = ["Kick", "Snare", "Hat", "Clap", "Tom", "Rim", "Perc", "Crash", "Bell", "Shaker", "Cow", "Fx"];
        let mut pads: Vec<Pad> = names.iter().map(|n| Pad::new(*n)).collect();
        pads[0].latched = true;
        pads[2].latched = true;
        pads[1].selected = true;
        let mut channels = vec![
            ChannelState::new("Kick", Accent::Coral),
            ChannelState::new("Bass", Accent::Amber),
            ChannelState::new("Keys", Accent::Violet),
            ChannelState::new("Vox", Accent::Teal),
        ];
        channels[0].inserts[0] = Some("Comp".into());
        channels[1].inserts = [Some("Saturator".into()), Some("EQ".into())];
        channels[3].fader = 0.62;
        let roll = RollState {
            notes: vec![
                Note::new(0.0, 1.0, 55, 0.9),
                Note::new(1.0, 0.5, 58, 0.55),
                Note::new(1.5, 0.5, 60, 0.7),
                Note::new(2.0, 1.5, 62, 0.95),
                Note::new(4.0, 2.0, 57, 0.4),
                Note::new(6.0, 1.0, 64, 0.8),
                Note::new(8.0, 4.0, 52, 0.65),
            ],
            playhead: 3.0,
            loop_range: Some((0.0, 8.0)),
        };
        Self {
            skin: std::env::var("GALLERY_SKIN").ok().and_then(|s| s.parse().ok()).unwrap_or(0),
            tab: std::env::var("GALLERY_TAB").ok().and_then(|s| s.parse().ok()).unwrap_or(0),
            knobs: [0.62, 0.3, 0.0, 0.75, 0.5, 0.2, 0.9, 0.45],
            faders: [0.74, 0.5, 0.3, 0.9],
            levels: [0.0; 2],
            sl: [0.4, 0.0, 0.7],
            toggles: [true, false, true, false, false, true, false, true],
            seg: 1,
            tabs: 0,
            rocker: 1,
            detent: 2,
            ring: 0.6,
            number: 128.0,
            xy: (0.35, 0.65),
            adsr: Adsr::default(),
            eq: EqState::default(),
            wave: WaveState::default(),
            peaks,
            spectrum,
            bands,
            steps,
            pads,
            scroll: 0.2,
            preset: "Warm Analog Pad".into(),
            channels,
            roll,
            tool: 0,
            keys: KeyboardState::default(),
            pitch: 0.0,
            modw: 0.2,
            transport: TransportState { position: 9.5, cpu: 0.18, ..Default::default() },
            t: 0.0,
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.horizontal_top(|ui| {
            Panel::module().title("Rotary").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let k = &mut self.knobs;
                    ui.add(Knob::new(&mut k[0], 0.0..=1.0).size(96.0).label("Cutoff").readout("2.4 kHz").center_text("62", "%"));
                    ui.add(Knob::new(&mut k[1], 0.0..=1.0).size(72.0).accent(Accent::Teal).label("Resonance").modulation(0.2, 0.6));
                    ui.add(Knob::new(&mut k[2], -1.0..=1.0).size(72.0).accent(Accent::Violet).label("Pan").bipolar(true));
                    ui.add(Knob::new(&mut k[3], 0.0..=1.0).size(56.0).accent(Accent::Coral).label("Drive").ticks(11));
                    ui.add(Knob::new(&mut k[4], 0.0..=1.0).size(40.0).label("Mix"));
                });
            });
            Panel::module().title("Faders & sliders").show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, f) in self.faders.iter_mut().enumerate() {
                        ui.add(Fader::new(f, 0.0..=1.0).accent([Accent::Amber, Accent::Blue, Accent::Teal, Accent::Violet][i]).label(format!("Ch {}", i + 1)));
                    }
                    ui.vertical(|ui| {
                        ui.set_width(180.0);
                        ui.add(HSlider::new(&mut self.sl[0], 0.0..=1.0).label("Attack").width(180.0));
                        ui.add(HSlider::new(&mut self.sl[1], -1.0..=1.0).label("Balance").bipolar(true).accent(Accent::Violet).width(180.0));
                        ui.add(HSlider::new(&mut self.sl[2], 0.0..=1.0).label("Release").accent(Accent::Teal).width(180.0));
                    });
                });
            });
            Panel::module().title("Meters").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Meter::new(&self.levels).size(vec2(44.0, 190.0)));
                    ui.add(VuMeter::new(0.5 + 0.35 * (self.t * 1.7).sin()).size(vec2(190.0, 120.0)));
                });
            });
        });

        ui.horizontal_top(|ui| {
            Panel::module().title("Buttons").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(PushButton::new("Render"));
                    ui.add(PushButton::toggle(&mut self.toggles[0], "Sync"));
                    ui.add(IconButton::new(&mut self.toggles[1], Icon::Power).accent(Accent::Teal));
                    ui.add(IconButton::new(&mut self.toggles[2], Icon::Phase));
                    ui.add(RoundLatch::new(&mut self.toggles[3], "A").accent(Accent::Amber));
                    ui.add(RoundLatch::new(&mut self.toggles[4], "B").accent(Accent::Teal));
                });
                ui.horizontal(|ui| {
                    ui.add(ToggleKey::new(&mut self.toggles[5], "S").width(34.0).accent(Accent::Teal));
                    ui.add(ToggleKey::new(&mut self.toggles[6], "M").width(34.0));
                    ui.add(ToggleKey::new(&mut self.toggles[7], "R").width(34.0).accent(Accent::Coral));
                    let mut sw = self.toggles[0];
                    ui.add(Switch::new(&mut sw));
                    let mut cb = self.toggles[5];
                    ui.add(Checkbox::new(&mut cb, "Link"));
                });
                ui.add(Segmented::new(&mut self.seg, &["Mono", "Stereo", "Mid/Side"]));
                ui.add(Tabs::new(&mut self.tabs, &["Osc", "Filter", "Amp"]));
            });
            Panel::module().title("Selectors").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Rocker::new(&mut self.rocker, &["LP", "BP", "HP"]));
                    ui.add(DetentDial::new(&mut self.detent, 6));
                    ui.add(MasterRing::new(&mut self.ring, 0.0..=1.0).size(150.0));
                });
            });
            Panel::module().title("Fields").show(ui, |ui| {
                ui.add(NumberField::new(&mut self.number, 20.0..=300.0).label("TEMPO").suffix(" BPM").decimals(1));
                ui.add(Lcd::new("2.4").label("CUTOFF").unit("kHz").size(vec2(190.0, 74.0)));
                ui.horizontal(|ui| {
                    ui.add(Chip::new("Key", "C min"));
                    ui.add(Chip::new("Sig", "4/4"));
                });
                let name = self.preset.clone();
                match PresetBar::new(&name).width(240.0).show(ui) {
                    PresetAction::Next => self.preset = "Glass Pluck".into(),
                    PresetAction::Prev => self.preset = "Warm Analog Pad".into(),
                    _ => {}
                }
            });
        });

        ui.horizontal_top(|ui| {
            Panel::module().title("XY pad").show(ui, |ui| {
                ui.add(XyPad::new(&mut self.xy.0, &mut self.xy.1).labels("Cutoff", "Res"));
            });
            Panel::module().title("Envelope").show(ui, |ui| {
                ui.add(EnvelopeEditor::new(&mut self.adsr));
            });
            Panel::module().title("Patch & scroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Jack::new());
                    ui.add(Jack::new().plugged(Some(Accent::Amber)));
                    ui.add(Jack::new().plugged(Some(Accent::Teal)));
                });
                ui.add(ScrollBar::horizontal(&mut self.scroll, 0.3).length(160.0));
                let r = ui.add(PushButton::new("Right-click me"));
                r.context_menu(|ui| {
                    ui.add(MenuItem::new("Copy").shortcut("⌘C"));
                    ui.add(MenuItem::new("Paste").shortcut("⌘V"));
                    menu_separator(ui);
                    ui.add(MenuItem::new("Delete").danger(true));
                });
            });
        });
    }

    fn displays(&mut self, ui: &mut Ui) {
        let w = ui.available_width().min(900.0);
        Panel::screen().title("Parametric EQ").show(ui, |ui| {
            ui.add(EqEditor::new(&mut self.eq).spectrum(&self.spectrum).size(vec2(w - 40.0, 260.0)));
        });
        ui.horizontal_top(|ui| {
            Panel::screen().title("Spectrum").show(ui, |ui| {
                let blobs = [
                    Blob { center: 0.3, width: 0.08, height: 0.5, accent: Accent::Coral },
                    Blob { center: 0.7, width: 0.1, height: 0.4, accent: Accent::Blue },
                ];
                ui.add(Spectrum::new(&self.spectrum).blobs(&blobs).title("SPECTRUM").size(vec2(w * 0.5 - 40.0, 180.0)));
            });
            Panel::screen().title("Multiband").show(ui, |ui| {
                ui.add(BandDisplay::new(&mut self.bands).size(vec2(w * 0.5 - 40.0, 180.0)));
            });
        });
        Panel::screen().title("Waveform").show(ui, |ui| {
            ui.add(Waveform::new(&self.peaks, &mut self.wave).size(vec2(w - 40.0, 150.0)));
        });
    }

    fn seq(&mut self, ui: &mut Ui) {
        let play = ((self.transport.position * 4.0) as usize) % 16;
        Panel::module().title("Step sequencer").show(ui, |ui| {
            ui.add(StepSequencer::new(&mut self.steps).playhead(self.transport.playing.then_some(play)));
        });
        Panel::module().title("Drum pads").show(ui, |ui| {
            if let Some(i) = PadGrid::new(&mut self.pads, 4).pad_height(74.0).show(ui) {
                self.pads[i].hit = 1.0;
            }
        });
        ui.add(PianoRoll::new(&mut self.roll).bars(4).tool([RollTool::Select, RollTool::Draw, RollTool::Erase][self.tool]));
        ui.add(Segmented::new(&mut self.tool, &["Select", "Draw", "Erase"]));
    }

    fn daw(&mut self, ui: &mut Ui) {
        TransportBar::new(&mut self.transport).show(ui);
        ui.horizontal_top(|ui| {
            for ch in self.channels.iter_mut() {
                ChannelStrip::new(ch).width(150.0).show(ui);
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.add(Wheel::pitch(&mut self.pitch));
                    ui.add(Wheel::modulation(&mut self.modw));
                });
            });
        });
        PianoKeyboard::new(&mut self.keys).lowest(48).octaves(4).height(130.0).ui_in(ui);
    }
}

trait UiIn {
    fn ui_in(self, ui: &mut Ui);
}
impl UiIn for PianoKeyboard<'_> {
    fn ui_in(self, ui: &mut Ui) {
        ui.add(self);
    }
}

impl eframe::App for Gallery {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let _ = frame;
        let dt = ctx.input(|i| i.stable_dt).min(0.1);
        self.t += dt;
        self.transport.advance(dt);
        let l = 0.5 + 0.4 * (self.t * 3.1).sin().abs();
        self.levels = [l * (0.8 + 0.2 * (self.t * 7.0).sin()), l * 0.9];
        self.transport.level = self.levels;
        for (i, ch) in self.channels.iter_mut().enumerate() {
            let v = (0.3 + 0.5 * (self.t * (2.0 + i as f32 * 0.7)).sin().abs()) * ch.fader;
            ch.level = [v, v * 0.9];
        }
        self.roll.playhead = self.transport.position % 16.0;
        for p in &mut self.pads {
            p.hit = (p.hit - dt * 3.0).max(0.0);
        }
        ctx.request_repaint();

        let skin = if self.skin == 0 { Skin::skeuomorphic() } else { Skin::flat() };
        let bg = skin.bg.0;
        skin.install_with_visuals(ctx);

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.heading(RichText::new("egui_audio"));
                ui.add_space(20.0);
                ui.add(Tabs::new(&mut self.tab, &["Controls", "Displays", "Sequencing", "DAW"]));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(Segmented::new(&mut self.skin, &["Skeuomorphic", "Flat"]));
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(bg).inner_margin(16.0)).show(ctx, |ui| {
            ScrollArea::both().show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(14.0, 14.0);
                match self.tab {
                    0 => self.controls(ui),
                    1 => self.displays(ui),
                    2 => self.seq(ui),
                    _ => self.daw(ui),
                }
            });
        });
        let _ = pos2(0.0, 0.0);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1500.0, 940.0]).with_title("egui_audio gallery"),
        ..Default::default()
    };
    eframe::run_native("egui_audio gallery", options, Box::new(|_cc| Ok(Box::new(Gallery::new()))))
}
