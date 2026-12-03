use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Widget};

/// A soft bell-shaped blob drawn over a [`Spectrum`].
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    /// Horizontal centre, `0..1`.
    pub center: f32,
    /// Width (sigma) as a fraction of the display width.
    pub width: f32,
    /// Height as a fraction of the display height.
    pub height: f32,
    pub accent: Accent,
}

/// Glass spectrum display with optional filter-band blobs.
pub struct Spectrum<'a> {
    bins: &'a [f32],
    blobs: &'a [Blob],
    size: egui::Vec2,
    title: Option<String>,
}

impl<'a> Spectrum<'a> {
    pub fn new(bins: &'a [f32]) -> Self {
        Self { bins, blobs: &[], size: vec2(600.0, 200.0), title: None }
    }
    pub fn blobs(mut self, b: &'a [Blob]) -> Self {
        self.blobs = b;
        self
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    /// Watermark text in the display centre.
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }
}

impl Widget for Spectrum<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::hover());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        sk.glass(p, rect, sk.r(20.0));
        let base = rect.bottom() - 1.0;
        for (i, f) in ["10", "20", "40", "80", "160", "320"].iter().enumerate() {
            let x = rect.left() + 40.0 + i as f32 * (rect.width() - 100.0) / 5.5;
            p.line_segment([pos2(x, rect.top() + 32.0), pos2(x, base)], Stroke::new(1.0, white(0.07)));
            p.text(pos2(x, rect.top() + 20.0), Align2::CENTER_CENTER, f, FontId::monospace(10.0), sk.text_dim);
        }
        if self.bins.len() > 1 {
            let n = self.bins.len();
            let pts: Vec<Pos2> = self
                .bins
                .iter()
                .enumerate()
                .map(|(i, v)| pos2(rect.left() + rect.width() * i as f32 / (n - 1) as f32, base - (rect.height() - 40.0) * v.clamp(0.0, 1.0)))
                .collect();
            fill_under(p, &pts, base, alpha(sk.label, 0.28), alpha(sk.label, 0.05));
        }
        for b in self.blobs {
            let a = sk.accent(b.accent);
            let pts: Vec<Pos2> = (0..=60)
                .map(|i| {
                    let t = i as f32 / 60.0;
                    let d = (t - b.center) / b.width.max(0.01);
                    pos2(rect.left() + rect.width() * t, base - (rect.height() - 40.0) * b.height * (-d * d).exp())
                })
                .collect();
            fill_under(p, &pts, base, alpha(a.hi, 0.85), alpha(a.lo, 0.85));
        }
        if let Some(t) = &self.title {
            p.text(pos2(rect.center().x, rect.top() + rect.height() * 0.38), Align2::CENTER_CENTER, t, FontId::proportional(30.0), white(0.14));
        }
        resp
    }
}

/// One band of an [`EqState`].
#[derive(Clone, Copy, Debug)]
pub struct EqBand {
    pub freq: f32,
    pub gain: f32,
    pub q: f32,
    pub accent: Accent,
}

/// Bands plus the index of the selected band.
#[derive(Clone, Debug)]
pub struct EqState {
    pub bands: Vec<EqBand>,
    pub selected: usize,
}

impl Default for EqState {
    fn default() -> Self {
        Self {
            bands: vec![
                EqBand { freq: 80.0, gain: 2.5, q: 0.8, accent: Accent::Coral },
                EqBand { freq: 400.0, gain: -3.0, q: 1.0, accent: Accent::Amber },
                EqBand { freq: 3100.0, gain: 5.1, q: 1.2, accent: Accent::Violet },
                EqBand { freq: 9500.0, gain: 1.5, q: 0.7, accent: Accent::Blue },
            ],
            selected: 2,
        }
    }
}

/// Parametric EQ with draggable band nodes over an optional spectrum.
/// Drag a node for frequency and gain, scroll over a node for Q.
pub struct EqEditor<'a> {
    state: &'a mut EqState,
    spectrum: Option<&'a [f32]>,
    size: egui::Vec2,
}

impl<'a> EqEditor<'a> {
    pub fn new(state: &'a mut EqState) -> Self {
        Self { state, spectrum: None, size: vec2(740.0, 210.0) }
    }
    pub fn spectrum(mut self, s: &'a [f32]) -> Self {
        self.spectrum = Some(s);
        self
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
}

const F_LO: f32 = 20.0;
const F_HI: f32 = 20000.0;

fn fx(f: f32, w: f32) -> f32 {
    w * (f / F_LO).log10() / (F_HI / F_LO).log10()
}

fn xf(x: f32, w: f32) -> f32 {
    F_LO * 10f32.powf(x / w * (F_HI / F_LO).log10())
}

fn response_db(bands: &[EqBand], f: f32) -> f32 {
    bands
        .iter()
        .map(|b| {
            let oct = (f / b.freq).log2();
            let sigma = 0.9 / b.q.max(0.2);
            b.gain * (-(oct * oct) / (2.0 * sigma * sigma)).exp()
        })
        .sum()
}

impl Widget for EqEditor<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::hover());
        let plot = Rect::from_min_max(rect.min + vec2(0.0, 8.0), rect.max - vec2(0.0, 22.0));
        let ymap = |db: f32| plot.center().y - db / 12.0 * (plot.height() / 2.0 - 4.0);
        let to_db = |y: f32| (plot.center().y - y) / (plot.height() / 2.0 - 4.0) * 12.0;
        let mut changed = false;
        let st = &mut *self.state;
        for i in 0..st.bands.len() {
            let b = st.bands[i];
            let c = pos2(rect.left() + fx(b.freq, rect.width()), ymap(b.gain));
            let r = ui.interact(Rect::from_center_size(c, vec2(26.0, 26.0)), resp.id.with(i), Sense::click_and_drag());
            if r.clicked() || r.drag_started() {
                st.selected = i;
            }
            if r.dragged() {
                if let Some(pos) = r.interact_pointer_pos() {
                    let bb = &mut st.bands[i];
                    bb.freq = xf((pos.x - rect.left()).clamp(1.0, rect.width()), rect.width()).clamp(F_LO, F_HI);
                    bb.gain = to_db(pos.y).clamp(-12.0, 12.0);
                    changed = true;
                }
            }
            if r.hovered() {
                let s = ui.input(|i| i.smooth_scroll_delta.y);
                if s != 0.0 {
                    st.bands[i].q = (st.bands[i].q * (1.0 + s * 0.004)).clamp(0.2, 8.0);
                    changed = true;
                }
            }
        }
        if changed {
            resp.mark_changed();
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Parametric EQ"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        sk.glass(p, rect, sk.r(16.0));
        for db in [-12.0, -6.0, 6.0, 12.0] {
            p.line_segment([pos2(rect.left(), ymap(db)), pos2(rect.right(), ymap(db))], Stroke::new(1.0, white(0.05)));
        }
        for f in [100.0, 1000.0, 10000.0] {
            let x = rect.left() + fx(f, rect.width());
            p.line_segment([pos2(x, plot.top()), pos2(x, plot.bottom())], Stroke::new(1.0, white(0.05)));
            let t = if f >= 1000.0 { format!("{}k", f / 1000.0) } else { format!("{f}") };
            p.text(pos2(x + 4.0, rect.bottom() - 9.0), Align2::LEFT_CENTER, t, FontId::monospace(9.0), sk.text_dim);
        }
        p.line_segment([pos2(rect.left(), ymap(0.0)), pos2(rect.right(), ymap(0.0))], Stroke::new(1.0, white(0.14)));
        for (db, t) in [(12.0, "+12"), (0.0, "0"), (-12.0, "−12")] {
            p.text(pos2(rect.left() + 6.0, ymap(db) - 4.0), Align2::LEFT_CENTER, t, FontId::monospace(9.0), sk.text_dim);
        }
        if let Some(s) = self.spectrum.filter(|s| s.len() > 1) {
            let pts: Vec<Pos2> = s
                .iter()
                .enumerate()
                .map(|(i, v)| pos2(rect.left() + rect.width() * i as f32 / (s.len() - 1) as f32, plot.bottom() - plot.height() * 0.8 * v.clamp(0.0, 1.0)))
                .collect();
            fill_under(p, &pts, plot.bottom(), alpha(sk.label, 0.28), alpha(sk.label, 0.04));
        }
        let n = 160;
        let curve: Vec<Pos2> = (0..=n)
            .map(|i| {
                let x = rect.width() * i as f32 / n as f32;
                pos2(rect.left() + x, ymap(response_db(&st.bands, xf(x.max(1.0), rect.width()))))
            })
            .collect();
        let first = sk.accent(st.bands.first().map_or(Accent::Coral, |b| b.accent)).solid;
        let last = sk.accent(st.bands.last().map_or(Accent::Blue, |b| b.accent)).solid;
        for w in curve.windows(2) {
            let t = (w[0].x - rect.left()) / rect.width();
            let col = mix(first, last, t);
            let (a, b) = (w[0], w[1]);
            p.add(Shape::convex_polygon(vec![a, b, pos2(b.x, ymap(0.0)), pos2(a.x, ymap(0.0))], alpha(col, 0.16), Stroke::NONE));
            if sk.glow > 0.0 {
                p.line_segment([a, b], Stroke::new(7.0, alpha(col, 0.12 * sk.glow)));
            }
            p.line_segment([a, b], Stroke::new(3.0, col));
        }
        for (i, b) in st.bands.iter().enumerate() {
            let c = pos2(rect.left() + fx(b.freq, rect.width()), ymap(b.gain));
            let a = sk.accent(b.accent).solid;
            let sel = i == st.selected;
            if sel {
                p.circle_stroke(c, 12.0 + 22.0 / b.q.clamp(0.5, 4.0), Stroke::new(2.0, alpha(a, 0.4)));
            }
            sk.raised_disc(p, c, 10.0);
            sk.dial_face(p, c, 6.5);
            glow_disc(p, c, 3.0, a, if sel { sk.glow } else { 0.0 });
            p.circle_filled(c, if sel { 4.0 } else { 3.0 }, a);
        }
        resp
    }
}

/// Analog needle meter. `value` is `0.0..=1.0`.
pub struct VuMeter {
    value: f32,
    size: egui::Vec2,
}

impl VuMeter {
    pub fn new(value: f32) -> Self {
        Self { value, size: vec2(240.0, 156.0) }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for VuMeter {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::hover());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let rad = sk.r(14.0);
        sk.drop_shadow_rect(p, rect, rad, 10.0);
        sk.grad_rect(p, rect, rad, sk.rim);
        sk.outline_rect(p, rect, rad);
        let face = rect.shrink(8.0);
        let analog = sk.is_skeuo();
        let pivot = pos2(face.center().x, face.bottom() - face.height() * 0.1);
        let r = face.height() * 0.78;
        let ink = if analog { Color32::from_rgb(0x3b, 0x2f, 0x1c) } else { sk.text };
        if analog {
            let (c0, c1) = (Color32::from_rgb(0xf6, 0xe7, 0xbd), Color32::from_rgb(0xa9, 0x86, 0x48));
            let ctr = pos2(face.center().x, face.bottom());
            let far = face.size().length() * 0.55;
            fill_convex(p, &rrect_pts(face, 8.0, 6), |q| mix(c0, c1, (q.distance(ctr) / far).powf(1.4)));
            p.rect_stroke(face, 8.0, Stroke::new(1.0, sk.edge), StrokeKind::Inside);
        } else {
            p.rect_filled(face, 6.0, sk.glass.0);
        }
        let red = Color32::from_rgb(0xc0, 0x39, 0x2b);
        arc_line(p, pivot, r, -50.0, 15.0, Stroke::new(2.5, ink));
        arc_line(p, pivot, r, 15.0, 50.0, Stroke::new(4.0, red));
        for (a, t) in [(-50.0, "−20"), (-25.0, "−7"), (0.0, "0"), (15.0, ""), (50.0, "+3")] {
            p.line_segment([pol(pivot, r, a), pol(pivot, r + 8.0, a)], Stroke::new(1.5, ink));
            if !t.is_empty() {
                p.text(pol(pivot, r + 18.0, a), Align2::CENTER_CENTER, t, FontId::monospace(9.0), ink);
            }
        }
        p.text(pivot + vec2(0.0, -r * 0.42), Align2::CENTER_CENTER, "VU", FontId::proportional(13.0), ink);
        let a = -50.0 + 100.0 * self.value.clamp(0.0, 1.0);
        let tip = pol(pivot, r - 2.0, a);
        p.line_segment([pivot + vec2(2.0, 2.0), tip + vec2(2.0, 2.0)], Stroke::new(2.0, black(0.25)));
        let needle = if analog { Color32::from_rgb(0x1a, 0x13, 0x0a) } else { sk.accent(Accent::Amber).solid };
        p.line_segment([pivot, tip], Stroke::new(1.8, needle));
        sk.raised_disc(p, pivot, 7.0);
        if analog {
            p.add(Shape::convex_polygon(
                vec![face.left_top(), face.right_top(), pos2(face.right(), face.top() + face.height() * 0.28), pos2(face.left(), face.top() + face.height() * 0.2)],
                white(0.07),
                Stroke::NONE,
            ));
        }
        resp
    }
}

/// Waveform interaction state. Positions are normalised `0..1`.
#[derive(Clone, Copy, Debug)]
pub struct WaveState {
    pub playhead: f32,
    pub loop_start: f32,
    pub loop_end: f32,
    pub loop_on: bool,
}

impl Default for WaveState {
    fn default() -> Self {
        Self { playhead: 0.3, loop_start: 0.25, loop_end: 0.65, loop_on: true }
    }
}

/// Waveform with ruler, loop region and playhead. Click to seek, drag the loop flags to resize.
pub struct Waveform<'a> {
    peaks: &'a [f32],
    state: &'a mut WaveState,
    size: egui::Vec2,
    bars: usize,
    accent: Accent,
}

impl<'a> Waveform<'a> {
    pub fn new(peaks: &'a [f32], state: &'a mut WaveState) -> Self {
        Self { peaks, state, size: vec2(740.0, 130.0), bars: 8, accent: Accent::Amber }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
    /// Number of ruler divisions.
    pub fn bars(mut self, b: usize) -> Self {
        self.bars = b.max(1);
        self
    }
    pub fn accent(mut self, a: Accent) -> Self {
        self.accent = a;
        self
    }
}

impl Widget for Waveform<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let x_of = |t: f32| rect.left() + rect.width() * t;
        let t_of = |x: f32| ((x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let st = &mut *self.state;
        let mut changed = false;
        for (i, edge) in [st.loop_start, st.loop_end].into_iter().enumerate() {
            let r = ui.interact(Rect::from_min_size(pos2(x_of(edge) - 9.0, rect.top()), vec2(18.0, 30.0)), resp.id.with(("edge", i)), Sense::drag());
            if r.dragged() {
                if let Some(pos) = r.interact_pointer_pos() {
                    if i == 0 {
                        st.loop_start = t_of(pos.x).min(st.loop_end - 0.02);
                    } else {
                        st.loop_end = t_of(pos.x).max(st.loop_start + 0.02);
                    }
                    changed = true;
                }
            }
        }
        if !changed && (resp.clicked() || resp.dragged()) {
            if let Some(pos) = resp.interact_pointer_pos() {
                st.playhead = t_of(pos.x);
                changed = true;
            }
        }
        if changed {
            resp.mark_changed();
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Waveform"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        let acc = sk.accent(self.accent);
        sk.glass(p, rect, sk.r(14.0));
        for i in 0..self.bars {
            let x = x_of(i as f32 / self.bars as f32);
            if i > 0 {
                p.line_segment([pos2(x, rect.top() + 6.0), pos2(x, rect.bottom() - 6.0)], Stroke::new(1.0, white(0.12)));
            }
            p.text(pos2(x + 6.0, rect.top() + 13.0), Align2::LEFT_CENTER, format!("{}", i + 1), FontId::monospace(9.0), sk.text_dim);
        }
        let mid = rect.top() + 22.0 + (rect.height() - 22.0) / 2.0;
        let amp = (rect.height() - 34.0) / 2.0;
        let cols = ((rect.width() - 4.0) / 4.0) as usize;
        let n = self.peaks.len().max(1);
        for c in 0..cols {
            let t = c as f32 / cols as f32;
            let x = rect.left() + 3.0 + c as f32 * 4.0;
            let v = self.peaks.get((t * n as f32) as usize).copied().unwrap_or(0.0).clamp(0.0, 1.0).max(0.05);
            let col = if t < st.playhead { mix(acc.lo, acc.hi, t / st.playhead.max(0.01)) } else { sk.text_dim.gamma_multiply(0.55) };
            p.line_segment([pos2(x, mid - amp * v), pos2(x, mid + amp * v)], Stroke::new(2.0, col));
        }
        if st.loop_on {
            let teal = sk.accent(Accent::Teal).solid;
            let (a, b) = (x_of(st.loop_start), x_of(st.loop_end));
            p.rect_filled(Rect::from_min_max(pos2(a, rect.top() + 20.0), pos2(b, rect.bottom() - 4.0)), 0.0, alpha(teal, 0.12));
            for x in [a, b] {
                p.rect_filled(Rect::from_min_max(pos2(x - 1.5, rect.top() + 20.0), pos2(x + 1.5, rect.bottom() - 4.0)), 0.0, teal);
                let flag = Rect::from_center_size(pos2(x, rect.top() + 26.0), vec2(14.0, 16.0));
                sk.grad_rect(p, flag, sk.r(4.0), sk.cap);
                sk.outline_rect(p, flag, sk.r(4.0));
            }
        }
        let x = x_of(st.playhead);
        p.line_segment([pos2(x, rect.top() + 14.0), pos2(x, rect.bottom() - 3.0)], Stroke::new(1.5, alpha(sk.playhead, 0.9)));
        p.add(Shape::convex_polygon(
            vec![pos2(x - 8.0, rect.top() + 4.0), pos2(x + 8.0, rect.top() + 4.0), pos2(x, rect.top() + 17.0)],
            sk.playhead,
            Stroke::NONE,
        ));
        resp
    }
}

/// One band of a [`BandDisplay`].
#[derive(Clone, Debug)]
pub struct Band {
    /// Bar heights, `0..1`.
    pub bars: Vec<f32>,
    /// Threshold line, `0..1`.
    pub level: f32,
    pub accent: Accent,
}

/// Multiband bar graph with draggable threshold lines and numbered badges.
pub struct BandDisplay<'a> {
    bands: &'a mut [Band],
    size: egui::Vec2,
}

impl<'a> BandDisplay<'a> {
    pub fn new(bands: &'a mut [Band]) -> Self {
        Self { bands, size: vec2(720.0, 230.0) }
    }
    pub fn size(mut self, s: egui::Vec2) -> Self {
        self.size = s;
        self
    }
}

impl Widget for BandDisplay<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let (rect, mut resp) = ui.allocate_exact_size(self.size, Sense::hover());
        let nb = self.bands.len().max(1);
        let gw = (rect.width() - 32.0) / nb as f32;
        let (top, base) = (rect.top() + 14.0, rect.bottom() - 14.0);
        let mut changed = false;
        for i in 0..self.bands.len() {
            let x0 = rect.left() + 16.0 + i as f32 * gw;
            let ly = base - self.bands[i].level * (base - top);
            let r = ui.interact(Rect::from_min_max(pos2(x0, ly - 12.0), pos2(x0 + gw - 6.0, ly + 12.0)), resp.id.with(i), Sense::drag());
            if r.dragged() {
                if let Some(pos) = r.interact_pointer_pos() {
                    self.bands[i].level = ((base - pos.y) / (base - top)).clamp(0.0, 1.0);
                    changed = true;
                }
            }
        }
        if changed {
            resp.mark_changed();
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Band display"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        sk.glass(p, rect, sk.r(16.0));
        for (i, b) in self.bands.iter().enumerate() {
            let x0 = rect.left() + 16.0 + i as f32 * gw;
            let a = sk.accent(b.accent);
            let nbar = b.bars.len().max(1);
            let bw = (gw - 6.0) / nbar as f32;
            for (k, h) in b.bars.iter().enumerate() {
                let hh = (base - top) * h.clamp(0.05, 1.0);
                let col = mix(a.lo, a.hi, k as f32 / nbar.max(2) as f32);
                let bar = Rect::from_min_max(pos2(x0 + k as f32 * bw, base - hh), pos2(x0 + k as f32 * bw + bw - 2.0, base));
                p.rect_filled(bar, 0.0, col);
                p.rect_filled(Rect::from_min_max(pos2(bar.left(), bar.top() + hh * 0.4), bar.right_bottom()), 0.0, alpha(sk.module, 0.45));
            }
            let ly = base - b.level * (base - top);
            let mid = x0 + (gw - 6.0) / 2.0;
            let wl = Stroke::new(2.0, white(0.85));
            p.line_segment([pos2(x0, ly), pos2(mid - 22.0, ly)], wl);
            p.line_segment([pos2(mid + 22.0, ly), pos2(x0 + gw - 6.0, ly)], wl);
            let badge = Rect::from_center_size(pos2(mid, ly), vec2(40.0, 22.0));
            sk.raised_rect(p, badge, sk.r(7.0), false);
            p.text(badge.center(), Align2::CENTER_CENTER, format!("{}", (b.level * 12.0).round() as i32), FontId::monospace(13.0), sk.text);
        }
        resp
    }
}
