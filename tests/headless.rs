//! Headless tests: run every widget through a real `egui::Context` with no window.

use egui::{pos2, vec2, Context, Event, Modifiers, PointerButton, RawInput, Rect};
use egui_audio::*;

fn frame(ctx: &Context, events: Vec<Event>, mut f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 1000.0))),
        ..Default::default()
    };
    input.events = events;
    ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| f(ui));
    })
}

fn press(pos: egui::Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE },
    ]
}

fn release(pos: egui::Pos2) -> Vec<Event> {
    vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]
}

/// Draw one of everything and make sure something is painted.
fn everything(ui: &mut egui::Ui) {
    let (mut a, mut b, mut c) = (0.5f32, 0.0f32, true);
    let mut idx = 1usize;
    ui.add(Knob::new(&mut a, 0.0..=1.0).label("K").modulation(0.1, 0.8).center_text("1", "x"));
    ui.add(Fader::new(&mut a, 0.0..=1.0));
    ui.add(HSlider::new(&mut b, -1.0..=1.0).bipolar(true));
    ui.add(Meter::new(&[0.4, 0.7]).peaks(&[0.5, 0.8]));
    ui.add(PushButton::new("p"));
    ui.add(ToggleKey::new(&mut c, "S"));
    ui.add(IconButton::new(&mut c, Icon::Power));
    ui.add(TransportKey::new(&mut c, Icon::Play));
    ui.add(RoundLatch::new(&mut c, "A\nB"));
    ui.add(Switch::new(&mut c));
    ui.add(Checkbox::new(&mut c, "c"));
    ui.add(Segmented::new(&mut idx, &["a", "b", "c"]));
    ui.add(Tabs::new(&mut idx, &["a", "b", "c"]));
    ui.add(NumberField::new(&mut a, 0.0..=10.0));
    ui.add(Lcd::new("1.0").label("L").unit("u"));
    ui.add(Chip::new("k", "v"));
    PresetBar::new("preset").show(ui);
    let (mut x, mut y) = (0.2, 0.8);
    ui.add(XyPad::new(&mut x, &mut y));
    ui.add(EnvelopeEditor::new(&mut Adsr::default()));
    ui.add(Rocker::new(&mut idx, &["a", "b"]));
    ui.add(DetentDial::new(&mut idx, 5));
    ui.add(MasterRing::new(&mut a, 0.0..=1.0));
    ui.add(Jack::new().plugged(Some(Accent::Teal)));
    ui.add(ScrollBar::horizontal(&mut a, 0.3));
    ui.add(MenuItem::new("m").shortcut("x"));
    ui.add(Spectrum::new(&[0.1, 0.5, 0.3]).blobs(&[Blob { center: 0.5, width: 0.1, height: 0.5, accent: Accent::Blue }]));
    ui.add(EqEditor::new(&mut EqState::default()));
    ui.add(VuMeter::new(0.5));
    ui.add(Waveform::new(&[0.1, 0.9, 0.4], &mut WaveState::default()));
    let mut bands = vec![Band { bars: vec![0.2, 0.7], level: 0.5, accent: Accent::Amber }];
    ui.add(BandDisplay::new(&mut bands));
    ui.add(StepSequencer::new(&mut vec![Step::default(); 8]).playhead(Some(2)));
    PadGrid::new(&mut vec![Pad::new("k"), Pad::new("s")], 2).show(ui);
    Panel::chassis().title("t").show(ui, |ui| ui.label("x"));
    Panel::card().show(ui, |ui| ui.label("x"));
    Panel::screen().fill_width().show(ui, |ui| ui.label("x"));
    ChannelStrip::new(&mut ChannelState::new("ch", Accent::Coral)).show(ui);
    ui.add(PianoRoll::new(&mut RollState { notes: vec![Note::new(0.0, 1.0, 60, 0.5)], playhead: 1.0, loop_range: Some((0.0, 4.0)) }));
    ui.add(PianoKeyboard::new(&mut KeyboardState::default()));
    ui.add(Wheel::pitch(&mut b));
    TransportBar::new(&mut TransportState::default()).show(ui);
    ui.add(Wheel::modulation(&mut a));
}

fn render_with(skin: Skin) {
    let ctx = Context::default();
    skin.install_with_visuals(&ctx);
    // Several frames: panels settle their size on the second frame.
    let mut last = None;
    for _ in 0..3 {
        last = Some(frame(&ctx, vec![], everything));
    }
    let out = last.unwrap();
    assert!(out.shapes.len() > 50, "expected many shapes, got {}", out.shapes.len());
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    assert!(!prims.is_empty(), "expected painted primitives");
}

#[test]
fn every_widget_renders_with_skeuomorphic_skin() {
    render_with(Skin::skeuomorphic());
}

#[test]
fn every_widget_renders_with_flat_skin() {
    render_with(Skin::flat());
}

#[test]
fn every_widget_renders_with_default_skin_when_none_installed() {
    let ctx = Context::default();
    for _ in 0..2 {
        frame(&ctx, vec![], everything);
    }
}

#[test]
fn every_widget_renders_disabled() {
    let ctx = Context::default();
    Skin::skeuomorphic().install(&ctx);
    for _ in 0..2 {
        frame(&ctx, vec![], |ui| {
            ui.add_enabled_ui(false, everything);
        });
    }
}

#[test]
fn default_skin_is_skeuomorphic() {
    let ctx = Context::default();
    frame(&ctx, vec![], |ui| assert!(Skin::of(ui).is_skeuo()));
    Skin::flat().install(&ctx);
    frame(&ctx, vec![], |ui| assert!(!Skin::of(ui).is_skeuo()));
}

#[test]
fn custom_skin_accent_override_is_used() {
    let set = AccentSet { lo: egui::Color32::RED, hi: egui::Color32::BLUE, solid: egui::Color32::GREEN };
    let skin = Skin::skeuomorphic().with_accent(Accent::Amber, set);
    assert_eq!(skin.accent(Accent::Amber).solid, egui::Color32::GREEN);
}

#[test]
fn dragging_a_fader_changes_its_value() {
    let ctx = Context::default();
    let mut v = 0.2f32;
    let mut rect = Rect::NOTHING;
    let run = |ctx: &Context, events: Vec<Event>, v: &mut f32, rect: &mut Rect| {
        frame(ctx, events, |ui| {
            let r = ui.add(Fader::new(v, 0.0..=1.0));
            *rect = r.rect;
        });
    };
    run(&ctx, vec![], &mut v, &mut rect);
    let start = rect.center_bottom() - vec2(0.0, 30.0);
    run(&ctx, press(start), &mut v, &mut rect);
    run(&ctx, vec![Event::PointerMoved(start - vec2(0.0, 80.0))], &mut v, &mut rect);
    run(&ctx, vec![Event::PointerMoved(start - vec2(0.0, 120.0))], &mut v, &mut rect);
    run(&ctx, release(start - vec2(0.0, 120.0)), &mut v, &mut rect);
    assert!(v > 0.3, "fader should have moved up, got {v}");
}

#[test]
fn clicking_a_toggle_flips_it() {
    let ctx = Context::default();
    let mut on = false;
    let mut rect = Rect::NOTHING;
    let run = |ctx: &Context, events: Vec<Event>, on: &mut bool, rect: &mut Rect| {
        frame(ctx, events, |ui| {
            *rect = ui.add(ToggleKey::new(on, "S")).rect;
        });
    };
    run(&ctx, vec![], &mut on, &mut rect);
    let p = rect.center();
    run(&ctx, press(p), &mut on, &mut rect);
    run(&ctx, release(p), &mut on, &mut rect);
    assert!(on);
}

#[test]
fn draw_tool_adds_a_note_to_the_piano_roll() {
    let ctx = Context::default();
    let mut state = RollState::default();
    let mut rect = Rect::NOTHING;
    let run = |ctx: &Context, events: Vec<Event>, state: &mut RollState, rect: &mut Rect| {
        frame(ctx, events, |ui| {
            *rect = ui.add(PianoRoll::new(state).tool(RollTool::Draw).width(800.0)).rect;
        });
    };
    run(&ctx, vec![], &mut state, &mut rect);
    let p = pos2(rect.left() + 300.0, rect.top() + 24.0 + 40.0);
    run(&ctx, press(p), &mut state, &mut rect);
    run(&ctx, release(p), &mut state, &mut rect);
    assert_eq!(state.notes.len(), 1, "one note should have been drawn");
    assert!(state.notes[0].selected);
}

#[test]
fn pressing_a_piano_key_reports_the_note() {
    let ctx = Context::default();
    let mut st = KeyboardState::default();
    let mut rect = Rect::NOTHING;
    let run = |ctx: &Context, events: Vec<Event>, st: &mut KeyboardState, rect: &mut Rect| {
        frame(ctx, events, |ui| {
            *rect = ui.add(PianoKeyboard::new(st).lowest(60).octaves(1).key_width(30.0)).rect;
        });
    };
    run(&ctx, vec![], &mut st, &mut rect);
    // Lower half of the first white key is C4 (60).
    let p = pos2(rect.left() + 6.0 + 10.0, rect.bottom() - 15.0);
    run(&ctx, press(p), &mut st, &mut rect);
    assert_eq!(st.pressed, vec![60]);
    assert!(st.held.contains(&60));
    run(&ctx, release(p), &mut st, &mut rect);
    assert!(st.held.is_empty());
    assert_eq!(st.released, vec![60]);
}

#[test]
fn fader_db_mapping() {
    assert_eq!(fader_db(0.0), -60.0);
    assert_eq!(fader_db(1.0), 6.0);
    assert!((fader_db(0.74) - -11.16).abs() < 0.01);
}

#[test]
fn transport_position_text() {
    let mut t = TransportState::default();
    assert_eq!(t.position_text(), "001.1.000");
    t.position = 9.5;
    assert_eq!(t.position_text(), "003.2.480");
    t.playing = true;
    t.tempo = 120.0;
    t.advance(1.0);
    assert!((t.position - 11.5).abs() < 1e-4);
}
