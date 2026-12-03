# egui_audio

Skinnable audio-plugin widgets for [egui](https://github.com/emilk/egui): knobs, faders, meters,
EQ and envelope editors, a step sequencer, drum pads, a piano roll, a mixer channel strip,
keyboard, wheels and a transport bar. Built for VSTs, DAWs and other desktop audio apps.

The default look is a **skeuomorphic** hardware skin (raised bezels, concave dial faces, recessed
wells, glass displays, glowing arcs). A **flat** skin is built in too, and a skin is just a struct
you can edit.

The library depends on `egui` only. `eframe` is a dev-dependency used by the gallery example.

## Quick start

```rust
use egui_audio::*;

// Once, at start-up (optional: with no skin installed you get the skeuomorphic one).
Skin::skeuomorphic().install(&ctx);

// Every frame:
ui.add(Knob::new(&mut cutoff, 20.0..=20_000.0)
    .size(96.0)
    .accent(Accent::Amber)
    .label("Cutoff")
    .readout(format!("{cutoff:.0} Hz")));

ui.add(Fader::new(&mut gain, 0.0..=1.0).label("Gain"));
ui.add(Meter::new(&levels));              // &[f32] per channel, 0..=1
```

Run the gallery to see everything, with a live skin switcher:

```sh
cargo run --release --example gallery
```

## Skins

```rust
Skin::skeuomorphic().install(&ctx);   // default
Skin::flat().install(&ctx);           // flat alternative
Skin::flat().install_with_visuals(&ctx); // also restyles egui's own popups and menus
```

Skins live in egui's context, so swapping is one call and every widget picks it up on the
next frame. To make your own, start from a built-in and change fields:

```rust
let mut skin = Skin::skeuomorphic();
skin.glow = 0.6;                                   // dimmer glows
skin.round = 0.5;                                  // squarer corners
skin = skin.with_accent(Accent::Amber, AccentSet {
    lo: Color32::from_rgb(200, 60, 20),
    hi: Color32::from_rgb(255, 140, 60),
    solid: Color32::from_rgb(255, 110, 40),
});
skin.install(&ctx);
```

All fields on `Skin` are public: surface colours, gradients (`chassis`, `module`, `face`, `cap`,
`key`, ...), text colours, the five accent sets, and scalars (`glow`, `shadow`, `shine`, `round`,
font sizes). `SurfaceKind::{Skeuo, Flat}` decides whether widgets draw bevels, shadows and gloss.
Disabled UIs (`ui.add_enabled_ui(false, ..)`) automatically use a faded copy of the skin.

Colour language used by the built-in skins: amber = value, cyan = modulation, teal/green = active,
coral = record / clip.

## Widgets

| Group | Widgets |
|---|---|
| Rotary & linear | `Knob` (bipolar, modulation ring, centre text, ticks), `Fader`, `HSlider`, `XyPad`, `MasterRing` |
| Buttons | `PushButton`, `ToggleKey` (S/M/R), `IconButton`, `TransportKey`, `RoundLatch`, `Switch`, `Checkbox` |
| Selectors | `Segmented`, `Tabs`, `Rocker`, `DetentDial` |
| Readouts | `Lcd`, `Chip`, `PresetBar`, `NumberField` (drag, or double-click to type) |
| Metering | `Meter` (segmented, peak hold), `VuMeter` (needle) |
| Displays | `Spectrum` (+ `Blob`), `EqEditor`, `Waveform` (loop region), `BandDisplay` |
| Editors | `EnvelopeEditor` (ADSR), `StepSequencer`, `PadGrid`, `PianoRoll` (+ velocity lane) |
| Instruments | `PianoKeyboard`, `Wheel` (pitch / mod) |
| Mixing & transport | `ChannelStrip`, `TransportBar` |
| Patching & chrome | `Jack` + `paint_cable`, `ScrollBar`, `Panel` (chassis / module / card / screen), `MenuItem`, `tooltip` |

Interaction conventions for continuous controls: drag to change, **Shift** for fine (÷10),
**double-click** to reset to the default, mouse wheel and arrow keys when focused.

Widgets implement `egui::Widget` (`ui.add(..)`), report changes through `Response::changed()`, and
expose accessibility info. Composite widgets with extra output use `.show(ui)` instead:
`PadGrid::show -> Option<usize>`, `PresetBar::show -> PresetAction`,
`ChannelStrip::show -> ChannelOutput`, `TransportBar::show -> TransportOutput`.

`Panel` hugs its content (it uses the previous frame's size, so it settles after one repaint).
Use `.width(..)` for a fixed width or `.fill_width()` to stretch.

## Threading

egui widgets run on the UI thread. For plugins, keep parameters in atomics (or a lock-free
parameter store) shared with the audio thread, copy them into locals before drawing, and write
back when `response.changed()`. Meter levels should be read from atomics the audio thread updates.

## Status

Written against egui 0.32, Rust 1.85. Painting uses plain egui meshes and shapes (no custom
shaders), so it works with any egui backend. The test-suite renders every widget headlessly in
both skins and simulates pointer input for several of them; visual polish was checked by eye in
the gallery only.

## License

MIT OR Apache-2.0
