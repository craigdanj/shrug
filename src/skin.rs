//! Skins: every colour, depth and size the widgets use lives here.
//!
//! A [`Skin`] is a plain struct of public fields. Start from a built-in skin and
//! change what you like, then [`install`](Skin::install) it on the egui context:
//!
//! ```no_run
//! # let ctx = egui::Context::default();
//! let mut skin = egui_audio::Skin::flat();
//! skin.glow = 0.5;
//! skin.install(&ctx);
//! ```

use crate::paint::*;
use egui::{Align2, Color32, Context, CornerRadius, FontFamily, FontId, Id, Painter, Pos2, Rect, Stroke, StrokeKind, Ui};
use std::sync::Arc;

/// Top and bottom colour of a vertical gradient. Flat skins use only the first.
pub type Grad = (Color32, Color32);

const fn hex(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

/// How surfaces are rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceKind {
    /// Gradients, drop shadows, bevels, glows.
    Skeuo,
    /// Solid fills and hairlines only.
    Flat,
}

/// Semantic accent colour of a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Accent {
    Blue,
    Amber,
    Violet,
    Teal,
    Coral,
}

impl Accent {
    pub const ALL: [Accent; 5] = [Accent::Blue, Accent::Amber, Accent::Violet, Accent::Teal, Accent::Coral];
    fn index(self) -> usize {
        self as usize
    }
}

/// Colours of one accent: gradient ends plus the solid colour used for text and LEDs.
#[derive(Clone, Copy, Debug)]
pub struct AccentSet {
    pub lo: Color32,
    pub hi: Color32,
    pub solid: Color32,
}

/// Complete look of the widget set.
#[derive(Clone, Debug)]
pub struct Skin {
    pub kind: SurfaceKind,
    pub bg: Grad,
    pub chassis: Grad,
    pub module: Color32,
    pub card: Color32,
    /// Recessed slots (fader slots, scrollbars).
    pub well: Grad,
    /// Deep inset fields (number fields, segmented tracks).
    pub field: Color32,
    /// Display glass (spectrum, waveform, piano roll).
    pub glass: Grad,
    /// Outer ring of dials and round buttons.
    pub rim: Grad,
    /// Concave dial and button faces.
    pub face: Grad,
    /// Fader caps, scroll thumbs.
    pub cap: Grad,
    /// Raised keys and pads.
    pub key: Grad,
    pub key_down: Grad,
    pub white_key: Grad,
    pub black_key: Grad,
    pub edge: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub label: Color32,
    pub icon_off: Color32,
    pub accents: [AccentSet; 5],
    pub meter_cool: Grad,
    pub meter_warm: Grad,
    pub mod_ring: Color32,
    pub playhead: Color32,
    /// 0 disables glows.
    pub glow: f32,
    /// 0 disables drop shadows.
    pub shadow: f32,
    /// 0 disables top highlights.
    pub shine: f32,
    /// Multiplier for corner radii.
    pub round: f32,
    pub label_size: f32,
    pub value_size: f32,
    pub title_size: f32,
}

fn skin_id() -> Id {
    Id::new("egui_audio::skin")
}

impl Default for Skin {
    fn default() -> Self {
        Skin::skeuomorphic()
    }
}

impl Skin {
    /// Soft-touch hardware look. This is the default skin.
    pub fn skeuomorphic() -> Self {
        Skin {
            kind: SurfaceKind::Skeuo,
            bg: (hex(0x3b3d51), hex(0x2b2c3a)),
            chassis: (hex(0x2d2f3b), hex(0x23242d)),
            module: hex(0x22232c),
            card: hex(0x262832),
            well: (hex(0x0b0c0f), hex(0x1e1f27)),
            field: hex(0x15161b),
            glass: (hex(0x0b0c13), hex(0x181a26)),
            rim: (hex(0x5d5f70), hex(0x14151a)),
            face: (hex(0x14151b), hex(0x2c2e39)),
            cap: (hex(0x6a6d7c), hex(0x1b1c23)),
            key: (hex(0x3c3e49), hex(0x24252c)),
            key_down: (hex(0x1b1c22), hex(0x26272e)),
            white_key: (hex(0xfbfbfd), hex(0xc4c7d4)),
            black_key: (hex(0x454854), hex(0x0a0b0e)),
            edge: hex(0x0a0b0e),
            text: hex(0xe4e6f5),
            text_dim: hex(0x8d90a6),
            label: hex(0xa4a7bd),
            icon_off: hex(0x6f7286),
            accents: [
                AccentSet { lo: hex(0x4a5cff), hi: hex(0xb3a0ff), solid: hex(0x8f9dff) },
                AccentSet { lo: hex(0xff7a3d), hi: hex(0xffd166), solid: hex(0xffb04d) },
                AccentSet { lo: hex(0x7a4cff), hi: hex(0xff6bd6), solid: hex(0xc39bff) },
                AccentSet { lo: hex(0x2fb5a8), hi: hex(0xa6f5e8), solid: hex(0x5fe3d0) },
                AccentSet { lo: hex(0xff4f7a), hi: hex(0xff9f5a), solid: hex(0xff7a8c) },
            ],
            meter_cool: (hex(0x9bf0e2), hex(0x2c8f86)),
            meter_warm: (hex(0xff5f6d), hex(0xff9a3d)),
            mod_ring: hex(0x4cc9f0),
            playhead: hex(0xe4e6f5),
            glow: 1.0,
            shadow: 1.0,
            shine: 1.0,
            round: 1.0,
            label_size: 10.0,
            value_size: 12.0,
            title_size: 12.0,
        }
    }

    /// Flat dark skin: solid fills, hairlines, no glow or shadow.
    pub fn flat() -> Self {
        let acc = |c: u32| AccentSet { lo: hex(c), hi: hex(c), solid: hex(c) };
        Skin {
            kind: SurfaceKind::Flat,
            bg: (hex(0x0f1113), hex(0x0f1113)),
            chassis: (hex(0x1a1d21), hex(0x1a1d21)),
            module: hex(0x1a1d21),
            card: hex(0x1a1d21),
            well: (hex(0x101215), hex(0x101215)),
            field: hex(0x22262b),
            glass: (hex(0x101215), hex(0x101215)),
            rim: (hex(0x3a4047), hex(0x3a4047)),
            face: (hex(0x22262b), hex(0x22262b)),
            cap: (hex(0x3a4047), hex(0x3a4047)),
            key: (hex(0x22262b), hex(0x22262b)),
            key_down: (hex(0x2a2f35), hex(0x2a2f35)),
            white_key: (hex(0xe6e9ec), hex(0xe6e9ec)),
            black_key: (hex(0x15181b), hex(0x15181b)),
            edge: hex(0x2c3137),
            text: hex(0xe6e9ec),
            text_dim: hex(0x8a949e),
            label: hex(0x8a949e),
            icon_off: hex(0x8a949e),
            accents: [acc(0x4cc9f0), acc(0xf5a524), acc(0xa78bfa), acc(0x3ddc84), acc(0xff5a4f)],
            meter_cool: (hex(0x3ddc84), hex(0x3ddc84)),
            meter_warm: (hex(0xf5a524), hex(0xf5a524)),
            mod_ring: hex(0x4cc9f0),
            playhead: hex(0xe6e9ec),
            glow: 0.0,
            shadow: 0.0,
            shine: 0.0,
            round: 0.55,
            label_size: 10.0,
            value_size: 12.0,
            title_size: 12.0,
        }
    }

    /// Store this skin in the egui context. All widgets drawn afterwards use it.
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(skin_id(), Arc::new(self)));
    }

    /// [`install`](Skin::install) the skin and also restyle egui's own visuals to match.
    pub fn install_with_visuals(self, ctx: &Context) {
        ctx.set_visuals(self.egui_visuals());
        self.install(ctx);
    }

    /// The skin for this `ui`: the installed skin, or the default. Faded when the `ui` is disabled.
    pub fn of(ui: &Ui) -> Arc<Skin> {
        let base: Arc<Skin> = ui
            .ctx()
            .data_mut(|d| d.get_temp_mut_or_insert_with(skin_id(), || Arc::new(Skin::skeuomorphic())).clone());
        if ui.is_enabled() {
            base
        } else {
            Arc::new(base.faded(0.45))
        }
    }

    /// Copy of this skin with every colour multiplied by `k` in opacity.
    pub fn faded(&self, k: f32) -> Skin {
        let f = |c: Color32| c.gamma_multiply(k);
        let g = |g: Grad| (f(g.0), f(g.1));
        let mut s = self.clone();
        s.bg = g(s.bg);
        s.chassis = g(s.chassis);
        s.module = f(s.module);
        s.card = f(s.card);
        s.well = g(s.well);
        s.field = f(s.field);
        s.glass = g(s.glass);
        s.rim = g(s.rim);
        s.face = g(s.face);
        s.cap = g(s.cap);
        s.key = g(s.key);
        s.key_down = g(s.key_down);
        s.white_key = g(s.white_key);
        s.black_key = g(s.black_key);
        s.edge = f(s.edge);
        s.text = f(s.text);
        s.text_dim = f(s.text_dim);
        s.label = f(s.label);
        s.icon_off = f(s.icon_off);
        for a in s.accents.iter_mut() {
            *a = AccentSet { lo: f(a.lo), hi: f(a.hi), solid: f(a.solid) };
        }
        s.meter_cool = g(s.meter_cool);
        s.meter_warm = g(s.meter_warm);
        s.mod_ring = f(s.mod_ring);
        s.playhead = f(s.playhead);
        s.glow *= k;
        s.shadow *= k;
        s
    }

    pub fn is_skeuo(&self) -> bool {
        self.kind == SurfaceKind::Skeuo
    }

    pub fn accent(&self, a: Accent) -> AccentSet {
        self.accents[a.index()]
    }

    /// Replace one accent's colours.
    pub fn with_accent(mut self, a: Accent, set: AccentSet) -> Self {
        self.accents[a.index()] = set;
        self
    }

    /// Scaled corner radius.
    pub fn r(&self, v: f32) -> f32 {
        v * self.round
    }

    pub fn font_label(&self) -> FontId {
        FontId::new(self.label_size, FontFamily::Proportional)
    }

    pub fn font_value(&self) -> FontId {
        FontId::new(self.value_size, FontFamily::Monospace)
    }

    pub fn font_title(&self) -> FontId {
        FontId::new(self.title_size, FontFamily::Proportional)
    }

    /// egui `Visuals` matching this skin, so egui's own popups, menus, tooltips and text edits blend in.
    pub fn egui_visuals(&self) -> egui::Visuals {
        let mut v = egui::Visuals::dark();
        v.panel_fill = self.bg.0;
        v.window_fill = self.module;
        v.extreme_bg_color = self.field;
        v.faint_bg_color = self.card;
        v.override_text_color = Some(self.text);
        v.window_stroke = Stroke::new(1.0, self.edge);
        v.window_corner_radius = CornerRadius::same(self.r(14.0) as u8);
        v.menu_corner_radius = CornerRadius::same(self.r(12.0) as u8);
        v.popup_shadow = egui::Shadow { offset: [0, 10], blur: 24, spread: 0, color: Color32::from_black_alpha(140) };
        v.selection.bg_fill = alpha(self.accent(Accent::Amber).solid, 0.35);
        v.selection.stroke = Stroke::new(1.0, self.accent(Accent::Amber).solid);
        v
    }

    // ---------------------------------------------------------------- surfaces

    pub fn grad_rect(&self, p: &Painter, rect: Rect, rad: f32, g: Grad) {
        if self.is_skeuo() {
            vgrad_rrect(p, rect, rad, g.0, g.1);
        } else {
            p.rect_filled(rect, rad, g.0);
        }
    }

    pub fn grad_disc(&self, p: &Painter, c: Pos2, r: f32, g: Grad) {
        if self.is_skeuo() {
            vgrad_circle(p, c, r, g.0, g.1);
        } else {
            p.circle_filled(c, r, g.0);
        }
    }

    pub fn drop_shadow_rect(&self, p: &Painter, rect: Rect, rad: f32, depth: f32) {
        if self.shadow > 0.0 && self.is_skeuo() {
            shadow_rect(p, rect, rad, egui::vec2(0.0, depth * 0.5), depth, 0.5 * self.shadow);
        }
    }

    pub fn drop_shadow_disc(&self, p: &Painter, c: Pos2, r: f32) {
        if self.shadow > 0.0 && self.is_skeuo() {
            shadow_disc(p, c, r, egui::vec2(0.0, r * 0.1), r * 0.12, 0.55 * self.shadow);
        }
    }

    pub fn outline_rect(&self, p: &Painter, rect: Rect, rad: f32) {
        p.rect_stroke(rect, rad, Stroke::new(1.0, self.edge), StrokeKind::Inside);
    }

    /// Raised metallic ring with shadow (dial base, round button).
    pub fn raised_disc(&self, p: &Painter, c: Pos2, r: f32) {
        self.drop_shadow_disc(p, c, r);
        self.grad_disc(p, c, r, self.rim);
        p.circle_stroke(c, r, Stroke::new(1.0, self.edge));
    }

    /// Concave face inside a raised disc, with a faint sheen.
    pub fn dial_face(&self, p: &Painter, c: Pos2, r: f32) {
        self.grad_disc(p, c, r, self.face);
        p.circle_stroke(c, r, Stroke::new(0.8, self.edge));
        if self.is_skeuo() && self.shine > 0.0 {
            p.add(egui::Shape::ellipse_filled(
                c + egui::vec2(-r * 0.2, -r * 0.35),
                egui::vec2(r * 0.6, r * 0.32),
                white(0.05 * self.shine),
            ));
        }
    }

    /// Recessed slot.
    pub fn well(&self, p: &Painter, rect: Rect, rad: f32) {
        self.grad_rect(p, rect, rad, self.well);
        p.rect_stroke(rect, rad, Stroke::new(1.0, self.edge), StrokeKind::Inside);
        if self.is_skeuo() {
            let y = rect.bottom() + 0.5;
            p.line_segment([egui::pos2(rect.left() + rad, y), egui::pos2(rect.right() - rad, y)], Stroke::new(1.0, white(0.07 * self.shine)));
        }
    }

    /// Deep inset field with a dark top edge.
    pub fn field_well(&self, p: &Painter, rect: Rect, rad: f32) {
        p.rect_filled(rect, rad, self.field);
        if self.is_skeuo() {
            let rr = rad.round().clamp(0.0, 255.0) as u8;
            p.rect_filled(
                Rect::from_min_size(rect.min, egui::vec2(rect.width(), 4.0_f32.min(rect.height()))),
                CornerRadius { nw: rr, ne: rr, sw: 0, se: 0 },
                black(0.35),
            );
            let y = rect.bottom() + 0.5;
            p.line_segment([egui::pos2(rect.left() + rad, y), egui::pos2(rect.right() - rad, y)], Stroke::new(1.0, white(0.07 * self.shine)));
        } else {
            p.rect_stroke(rect, rad, Stroke::new(1.0, self.edge), StrokeKind::Inside);
        }
    }

    /// Display glass.
    pub fn glass(&self, p: &Painter, rect: Rect, rad: f32) {
        self.grad_rect(p, rect, rad, self.glass);
        let a = if self.is_skeuo() { 0.08 * self.shine.max(0.5) } else { 0.0 };
        p.rect_stroke(rect, rad, Stroke::new(1.0, if a > 0.0 { white(a) } else { self.edge }), StrokeKind::Inside);
    }

    /// Raised key / pad. `pressed` sinks it.
    pub fn raised_rect(&self, p: &Painter, rect: Rect, rad: f32, pressed: bool) {
        if self.is_skeuo() {
            if !pressed {
                self.drop_shadow_rect(p, rect, rad, 5.0);
            }
            self.grad_rect(p, rect, rad, if pressed { self.key_down } else { self.key });
            if !pressed && self.shine > 0.0 {
                p.line_segment(
                    [egui::pos2(rect.left() + rad, rect.top() + 0.5), egui::pos2(rect.right() - rad, rect.top() + 0.5)],
                    Stroke::new(1.0, white(0.14 * self.shine)),
                );
            }
        } else {
            p.rect_filled(rect, rad, if pressed { self.key_down.0 } else { self.key.0 });
            p.rect_stroke(rect, rad, Stroke::new(1.0, self.edge), StrokeKind::Inside);
        }
    }

    /// Indicator LED. `None` = unlit.
    pub fn led(&self, p: &Painter, c: Pos2, r: f32, color: Option<Color32>) {
        match color {
            Some(col) => {
                glow_disc(p, c, r, col, self.glow);
                p.circle_filled(c, r, col);
            }
            None => {
                p.circle_filled(c, r, self.field);
                p.circle_stroke(c, r, Stroke::new(1.0, black(0.5)));
            }
        }
    }

    /// Text with a soft glow (LCD digits, lit labels).
    pub fn glow_text(&self, p: &Painter, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32) -> Rect {
        if self.glow > 0.0 {
            let g = alpha(color, 0.22 * self.glow);
            for d in [egui::vec2(1.2, 0.0), egui::vec2(-1.2, 0.0), egui::vec2(0.0, 1.2), egui::vec2(0.0, -1.2)] {
                p.text(pos + d, align, text, font.clone(), g);
            }
        }
        p.text(pos, align, text, font, color)
    }

    /// Small uppercase label in the skin's label colour.
    pub fn label_text(&self, p: &Painter, pos: Pos2, align: Align2, text: &str) -> Rect {
        p.text(pos, align, text.to_uppercase(), self.font_label(), self.label)
    }
}
