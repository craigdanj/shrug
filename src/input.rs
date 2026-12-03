//! Shared interaction logic: drag, fine drag (Shift), scroll wheel, arrow keys, double-click reset.

use egui::{Key, Response, Ui};

/// Drive a normalised (0..1) value from pointer and keyboard input on `resp`.
/// Returns `true` when the value changed. `length_px` is the drag distance for the full range.
pub fn drive_norm(ui: &Ui, resp: &mut Response, n: &mut f32, vertical: bool, length_px: f32, default_norm: f32) -> bool {
    let before = *n;
    let fine = ui.input(|i| i.modifiers.shift);
    let k = if fine { 0.1 } else { 1.0 };
    if resp.dragged() {
        let d = resp.drag_delta();
        let delta = if vertical { -d.y } else { d.x };
        *n += delta * k / length_px.max(1.0);
    }
    if resp.double_clicked() {
        *n = default_norm;
    }
    if resp.hovered() {
        let s = ui.input(|i| i.smooth_scroll_delta.y);
        if s != 0.0 {
            *n += s * 0.002 * k;
        }
    }
    if resp.has_focus() {
        let step = 0.01 * if fine { 0.1 } else { 10.0 };
        ui.input(|i| {
            if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowRight) {
                *n += step;
            }
            if i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowLeft) {
                *n -= step;
            }
        });
    }
    *n = n.clamp(0.0, 1.0);
    let changed = (*n - before).abs() > f32::EPSILON;
    if changed {
        resp.mark_changed();
    }
    changed
}

/// Same as [`drive_norm`] for a value in `lo..=hi`.
pub fn drive_ranged(
    ui: &Ui,
    resp: &mut Response,
    v: &mut f32,
    lo: f32,
    hi: f32,
    default: f32,
    vertical: bool,
    length_px: f32,
) -> bool {
    let mut n = crate::paint::norm(*v, lo, hi);
    let dn = crate::paint::norm(default, lo, hi);
    let changed = drive_norm(ui, resp, &mut n, vertical, length_px, dn);
    if changed {
        *v = crate::paint::denorm(n, lo, hi);
    }
    changed
}
