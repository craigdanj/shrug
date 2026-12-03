use crate::paint::*;
use crate::skin::{Accent, Skin};
use egui::{pos2, vec2, Align2, FontId, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, Widget};

/// One note of a [`PianoRoll`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    /// Start in beats from the beginning of the roll.
    pub start: f32,
    /// Length in beats.
    pub len: f32,
    /// MIDI note number.
    pub pitch: u8,
    /// `0.0..=1.0`.
    pub velocity: f32,
    pub selected: bool,
}

impl Note {
    pub fn new(start: f32, len: f32, pitch: u8, velocity: f32) -> Self {
        Self { start, len, pitch, velocity, selected: false }
    }
}

/// Editing tool of a [`PianoRoll`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollTool {
    /// Click to select (Shift adds), drag to move, drag a note's right edge to resize.
    Select,
    /// Click an empty cell to add a note; drag to set its length.
    Draw,
    /// Click or drag over notes to delete them.
    Erase,
}

/// Notes plus transport markers, in beats.
#[derive(Clone, Debug, Default)]
pub struct RollState {
    pub notes: Vec<Note>,
    pub playhead: f32,
    /// Loop region `(start, end)` in beats.
    pub loop_range: Option<(f32, f32)>,
}

/// Piano roll: key column, ruler with loop region, note grid and a velocity lane.
pub struct PianoRoll<'a> {
    state: &'a mut RollState,
    tool: RollTool,
    bars: usize,
    lowest: u8,
    octaves: usize,
    snap: f32,
    width: Option<f32>,
}

impl<'a> PianoRoll<'a> {
    pub fn new(state: &'a mut RollState) -> Self {
        Self { state, tool: RollTool::Select, bars: 4, lowest: 48, octaves: 2, snap: 0.25, width: None }
    }
    pub fn tool(mut self, t: RollTool) -> Self {
        self.tool = t;
        self
    }
    /// Number of 4-beat bars shown.
    pub fn bars(mut self, b: usize) -> Self {
        self.bars = b.max(1);
        self
    }
    /// Lowest MIDI note shown.
    pub fn lowest(mut self, n: u8) -> Self {
        self.lowest = n;
        self
    }
    pub fn octaves(mut self, o: usize) -> Self {
        self.octaves = o.max(1);
        self
    }
    /// Snap grid in beats (`0.25` = 1/16).
    pub fn snap(mut self, beats: f32) -> Self {
        self.snap = beats.max(1.0 / 64.0);
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    None,
    Move,
    Resize,
    Erase,
    Velocity(usize),
}

#[derive(Clone, Copy)]
struct DragState {
    mode: Mode,
    acc: Vec2,
}

const KEYS_W: f32 = 70.0;
const RULER_H: f32 = 24.0;
const ROW_H: f32 = 16.0;
const VEL_H: f32 = 74.0;

fn is_black(p: u8) -> bool {
    matches!(p % 12, 1 | 3 | 6 | 8 | 10)
}

impl Widget for PianoRoll<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let sk = Skin::of(ui);
        let rows = self.octaves * 12;
        let total_beats = self.bars as f32 * 4.0;
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let grid_h = rows as f32 * ROW_H;
        let h = RULER_H + grid_h + 10.0 + VEL_H + 8.0;
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let grid = Rect::from_min_size(pos2(rect.left() + KEYS_W, rect.top() + RULER_H), vec2(w - KEYS_W - 6.0, grid_h));
        let vel = Rect::from_min_size(pos2(grid.left(), grid.bottom() + 10.0), vec2(grid.width(), VEL_H));
        let ppb = grid.width() / total_beats;
        let lowest = self.lowest;
        let x_of = |beat: f32| grid.left() + beat * ppb;
        let y_of = |pitch: u8| grid.bottom() - (pitch as f32 - lowest as f32 + 1.0) * ROW_H;
        let note_rect = |n: &Note| Rect::from_min_size(pos2(x_of(n.start) + 1.0, y_of(n.pitch) + 1.0), vec2((n.len * ppb - 2.0).max(4.0), ROW_H - 2.0));
        let snap_beat = |x: f32| ((((x - grid.left()) / ppb) / self.snap).floor() * self.snap).clamp(0.0, total_beats - self.snap);

        let grid_resp = ui.interact(grid, resp.id.with("grid"), Sense::click_and_drag());
        let vel_resp = ui.interact(vel, resp.id.with("vel"), Sense::click_and_drag());
        let drag_id = resp.id.with("drag");
        let mut ds: DragState = ui.data(|d| d.get_temp(drag_id)).unwrap_or(DragState { mode: Mode::None, acc: Vec2::ZERO });
        let mut changed = false;
        let shift = ui.input(|i| i.modifiers.shift);

        let hit = |notes: &[Note], pos: egui::Pos2| -> Option<(usize, bool)> {
            notes.iter().enumerate().rev().find_map(|(i, n)| {
                let r = note_rect(n);
                r.contains(pos).then_some((i, pos.x > r.right() - 6.0))
            })
        };

        // --- note grid
        if grid_resp.drag_started() || grid_resp.clicked() {
            if let Some(pos) = grid_resp.interact_pointer_pos() {
                let found = hit(&self.state.notes, pos);
                ds.acc = Vec2::ZERO;
                match self.tool {
                    RollTool::Select => {
                        match found {
                            Some((i, edge)) => {
                                if !self.state.notes[i].selected && !shift {
                                    self.state.notes.iter_mut().for_each(|n| n.selected = false);
                                }
                                self.state.notes[i].selected = true;
                                ds.mode = if edge { Mode::Resize } else { Mode::Move };
                            }
                            None => {
                                if !shift {
                                    self.state.notes.iter_mut().for_each(|n| n.selected = false);
                                }
                                ds.mode = Mode::None;
                            }
                        }
                        changed = true;
                    }
                    RollTool::Draw => {
                        if found.is_none() {
                            let pitch = (lowest as f32 + ((grid.bottom() - pos.y) / ROW_H).floor()).clamp(lowest as f32, (lowest as usize + rows - 1) as f32) as u8;
                            self.state.notes.iter_mut().for_each(|n| n.selected = false);
                            self.state.notes.push(Note { start: snap_beat(pos.x), len: self.snap, pitch, velocity: 0.8, selected: true });
                            ds.mode = Mode::Resize;
                            changed = true;
                        }
                    }
                    RollTool::Erase => {
                        ds.mode = Mode::Erase;
                    }
                }
            }
        }
        if grid_resp.dragged() || grid_resp.drag_started() {
            let d = grid_resp.drag_delta();
            ds.acc += d;
            let step_px = self.snap * ppb;
            match ds.mode {
                Mode::Move => {
                    let dx = (ds.acc.x / step_px).trunc();
                    let dy = (ds.acc.y / ROW_H).trunc();
                    if dx != 0.0 || dy != 0.0 {
                        for n in self.state.notes.iter_mut().filter(|n| n.selected) {
                            n.start = (n.start + dx * self.snap).clamp(0.0, total_beats - n.len);
                            n.pitch = (n.pitch as f32 - dy).clamp(lowest as f32, (lowest as usize + rows - 1) as f32) as u8;
                        }
                        ds.acc.x -= dx * step_px;
                        ds.acc.y -= dy * ROW_H;
                        changed = true;
                    }
                }
                Mode::Resize => {
                    let dx = (ds.acc.x / step_px).trunc();
                    if dx != 0.0 {
                        for n in self.state.notes.iter_mut().filter(|n| n.selected) {
                            n.len = (n.len + dx * self.snap).clamp(self.snap, total_beats - n.start);
                        }
                        ds.acc.x -= dx * step_px;
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        if ds.mode == Mode::Erase && (grid_resp.dragged() || grid_resp.clicked()) {
            if let Some(pos) = grid_resp.interact_pointer_pos() {
                if let Some((i, _)) = hit(&self.state.notes, pos) {
                    self.state.notes.remove(i);
                    changed = true;
                }
            }
        }
        if grid_resp.drag_stopped() || (!grid_resp.dragged() && !grid_resp.is_pointer_button_down_on()) {
            ds.mode = if matches!(ds.mode, Mode::Velocity(_)) { ds.mode } else { Mode::None };
        }

        // --- velocity lane
        if vel_resp.drag_started() || vel_resp.clicked() {
            if let Some(pos) = vel_resp.interact_pointer_pos() {
                let near = self
                    .state
                    .notes
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (i, (x_of(n.start) + 6.0 - pos.x).abs()))
                    .filter(|(_, d)| *d < 12.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((i, _)) = near {
                    ds.mode = Mode::Velocity(i);
                }
            }
        }
        if let Mode::Velocity(i) = ds.mode {
            if vel_resp.dragged() || vel_resp.clicked() || vel_resp.drag_started() {
                if let (Some(pos), Some(n)) = (vel_resp.interact_pointer_pos(), self.state.notes.get_mut(i)) {
                    n.velocity = ((vel.bottom() - 6.0 - pos.y) / (VEL_H - 22.0)).clamp(0.0, 1.0);
                    changed = true;
                }
            }
            if vel_resp.drag_stopped() || !vel_resp.is_pointer_button_down_on() && !vel_resp.dragged() {
                ds.mode = Mode::None;
            }
        }
        ui.data_mut(|d| d.insert_temp(drag_id, ds));

        // --- ruler: click to seek
        let ruler = Rect::from_min_max(pos2(grid.left(), rect.top()), pos2(grid.right(), grid.top()));
        let ruler_resp = ui.interact(ruler, resp.id.with("ruler"), Sense::click_and_drag());
        if ruler_resp.clicked() || ruler_resp.dragged() {
            if let Some(pos) = ruler_resp.interact_pointer_pos() {
                self.state.playhead = ((pos.x - grid.left()) / ppb).clamp(0.0, total_beats);
                changed = true;
            }
        }
        if changed {
            resp.mark_changed();
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Piano roll"));
        if !ui.is_rect_visible(rect) {
            return resp;
        }

        // ------------------------------------------------------------------ paint
        let p = ui.painter();
        let teal = sk.accent(Accent::Teal).solid;
        sk.glass(p, rect, sk.r(16.0));
        // ruler
        p.rect_filled(ruler, 0.0, sk.field);
        if let Some((a, b)) = self.state.loop_range {
            let r = Rect::from_min_max(pos2(x_of(a), ruler.top()), pos2(x_of(b), ruler.bottom()));
            p.rect_filled(r, 0.0, alpha(teal, 0.2));
            p.rect_filled(Rect::from_min_size(r.left_top(), vec2(3.0, r.height())), 0.0, teal);
            p.rect_filled(Rect::from_min_size(r.right_top() - vec2(3.0, 0.0), vec2(3.0, r.height())), 0.0, teal);
        }
        for b in 0..self.bars {
            p.text(pos2(x_of(b as f32 * 4.0) + 8.0, ruler.center().y), Align2::LEFT_CENTER, format!("{}", b + 1), FontId::monospace(11.0), sk.label);
        }
        // rows
        for r in 0..rows {
            let pitch = lowest + r as u8;
            let row = Rect::from_min_size(pos2(grid.left(), y_of(pitch)), vec2(grid.width(), ROW_H));
            p.rect_filled(row, 0.0, if is_black(pitch) { alpha(sk.field, 0.9) } else { white(0.035) });
            let octave_line = pitch % 12 == 0;
            p.line_segment([row.left_bottom(), row.right_bottom()], Stroke::new(1.0, white(if octave_line { 0.12 } else { 0.04 })));
        }
        // beat lines
        let sub = (self.snap).max(0.25);
        let n_lines = (total_beats / sub).round() as usize;
        for i in 0..=n_lines {
            let beat = i as f32 * sub;
            let x = x_of(beat);
            let a = if (beat % 4.0).abs() < 0.001 { 0.22 } else if (beat % 1.0).abs() < 0.001 { 0.1 } else { 0.04 };
            p.line_segment([pos2(x, grid.top()), pos2(x, grid.bottom())], Stroke::new(1.0, white(a)));
        }
        // keys
        for r in 0..rows {
            let pitch = lowest + r as u8;
            if is_black(pitch) {
                continue;
            }
            let k = Rect::from_min_size(pos2(rect.left() + 2.0, y_of(pitch)), vec2(KEYS_W - 6.0, ROW_H));
            sk.grad_rect(p, k, sk.r(2.0), sk.white_key);
            p.rect_stroke(k, sk.r(2.0), Stroke::new(1.0, sk.edge), StrokeKind::Inside);
            if pitch % 12 == 0 {
                p.text(k.right_center() - vec2(5.0, 0.0), Align2::RIGHT_CENTER, format!("C{}", pitch / 12 - 1), FontId::monospace(9.0), sk.text_dim);
            }
        }
        for r in 0..rows {
            let pitch = lowest + r as u8;
            if !is_black(pitch) {
                continue;
            }
            let k = Rect::from_min_size(pos2(rect.left() + 2.0, y_of(pitch) + 1.0), vec2(42.0, ROW_H - 2.0));
            sk.grad_rect(p, k, sk.r(3.0), sk.black_key);
            p.rect_stroke(k, sk.r(3.0), Stroke::new(1.0, sk.edge), StrokeKind::Inside);
        }
        // notes
        let cool = sk.accent(Accent::Violet);
        let hot = sk.accent(Accent::Amber);
        for n in &self.state.notes {
            let r = note_rect(n);
            let col = mix(cool.lo, hot.solid, n.velocity);
            if sk.is_skeuo() {
                p.rect_filled(r.translate(vec2(0.0, 2.0)), 3.0, black(0.4));
            }
            p.rect_filled(r, 3.0, col);
            if sk.is_skeuo() {
                p.rect_filled(Rect::from_min_size(r.min + vec2(2.0, 1.0), vec2((r.width() - 4.0).max(0.0), 3.0)), 1.5, white(0.3));
                p.rect_filled(Rect::from_min_size(r.min + vec2(2.0, ROW_H - 6.0), vec2((r.width() - 4.0).max(0.0), 3.0)), 1.5, black(0.25));
            }
            if n.selected {
                glow_rect(p, r, 3.0, teal, sk.glow * 0.6);
                p.rect_stroke(r, 3.0, Stroke::new(2.0, teal), StrokeKind::Inside);
            } else {
                p.rect_stroke(r, 3.0, Stroke::new(1.0, alpha(sk.edge, 0.5)), StrokeKind::Inside);
            }
        }
        // velocity lane
        sk.well(p, vel, sk.r(10.0));
        p.text(pos2(rect.left() + 36.0, vel.center().y), Align2::CENTER_CENTER, "VEL", FontId::proportional(10.0), sk.text_dim);
        for f in [0.33, 0.66] {
            let y = vel.bottom() - 6.0 - (VEL_H - 22.0) * f;
            p.line_segment([pos2(vel.left() + 8.0, y), pos2(vel.right() - 8.0, y)], Stroke::new(1.0, white(0.05)));
        }
        for n in &self.state.notes {
            let x = x_of(n.start) + 6.0;
            let y = vel.bottom() - 6.0 - (VEL_H - 22.0) * n.velocity;
            let col = mix(cool.lo, hot.solid, n.velocity);
            p.line_segment([pos2(x, vel.bottom() - 6.0), pos2(x, y)], Stroke::new(2.0, col));
            if n.selected {
                glow_disc(p, pos2(x, y), 5.5, teal, sk.glow);
            }
            p.circle_filled(pos2(x, y), 5.5, col);
            p.circle_stroke(pos2(x, y), 5.5, Stroke::new(if n.selected { 2.0 } else { 1.0 }, if n.selected { teal } else { sk.edge }));
        }
        // playhead
        let x = x_of(self.state.playhead);
        p.line_segment([pos2(x, ruler.top() + 12.0), pos2(x, vel.bottom())], Stroke::new(1.5, alpha(sk.playhead, 0.9)));
        p.add(Shape::convex_polygon(
            vec![pos2(x - 8.5, ruler.top() + 1.0), pos2(x + 8.5, ruler.top() + 1.0), pos2(x, ruler.top() + 14.0)],
            sk.playhead,
            Stroke::NONE,
        ));
        let _ = Align2::CENTER_CENTER;
        resp
    }
}
