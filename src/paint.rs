//! Low-level painting helpers used by the skin and the widgets.
//!
//! All angles are in degrees, measured clockwise from 12 o'clock.

use egui::epaint::Mesh;
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Vec2};

/// Point on a circle, angle in degrees clockwise from the top.
pub fn pol(c: Pos2, r: f32, deg: f32) -> Pos2 {
    let t = deg.to_radians();
    pos2(c.x + r * t.sin(), c.y - r * t.cos())
}

/// Linear blend between two colours (gamma space).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Scale a colour's opacity.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

pub fn black(a: f32) -> Color32 {
    Color32::from_black_alpha((a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn white(a: f32) -> Color32 {
    Color32::from_white_alpha((a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn circle_pts(c: Pos2, r: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

/// Rounded-rectangle outline as a convex polygon.
pub fn rrect_pts(rect: Rect, rad: f32, seg: usize) -> Vec<Pos2> {
    let rad = rad.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    if rad < 0.5 {
        return vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    let corners = [
        (pos2(rect.right() - rad, rect.top() + rad), -90.0f32),
        (pos2(rect.right() - rad, rect.bottom() - rad), 0.0),
        (pos2(rect.left() + rad, rect.bottom() - rad), 90.0),
        (pos2(rect.left() + rad, rect.top() + rad), 180.0),
    ];
    let mut pts = Vec::with_capacity(4 * (seg + 1));
    for (c, start) in corners {
        for i in 0..=seg {
            let a = (start + 90.0 * i as f32 / seg as f32).to_radians();
            pts.push(pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
        }
    }
    pts
}

/// Fill a convex polygon with a per-vertex colour function (exact for linear gradients).
pub fn fill_convex(p: &Painter, pts: &[Pos2], color_at: impl Fn(Pos2) -> Color32) {
    if pts.len() < 3 {
        return;
    }
    let mut c = Vec2::ZERO;
    for q in pts {
        c += q.to_vec2();
    }
    let c = (c / pts.len() as f32).to_pos2();
    let mut m = Mesh::default();
    m.colored_vertex(c, color_at(c));
    for q in pts {
        m.colored_vertex(*q, color_at(*q));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
}

pub fn vgrad_rrect(p: &Painter, rect: Rect, rad: f32, top: Color32, bot: Color32) {
    let h = rect.height().max(1.0);
    fill_convex(p, &rrect_pts(rect, rad, 6), |q| mix(top, bot, (q.y - rect.top()) / h));
}

pub fn hgrad_rrect(p: &Painter, rect: Rect, rad: f32, left: Color32, right: Color32) {
    let w = rect.width().max(1.0);
    fill_convex(p, &rrect_pts(rect, rad, 6), |q| mix(left, right, (q.x - rect.left()) / w));
}

pub fn vgrad_circle(p: &Painter, c: Pos2, r: f32, top: Color32, bot: Color32) {
    fill_convex(p, &circle_pts(c, r, 40), |q| mix(top, bot, (q.y - (c.y - r)) / (2.0 * r)));
}

pub fn radial_circle(p: &Painter, c: Pos2, r: f32, inner: Color32, outer: Color32) {
    fill_convex(p, &circle_pts(c, r, 40), |q| mix(inner, outer, q.distance(c) / r));
}

/// Soft drop shadow built from stacked translucent circles.
pub fn shadow_disc(p: &Painter, c: Pos2, r: f32, off: Vec2, spread: f32, a: f32) {
    let n = 6;
    for i in 0..n {
        let t = i as f32 / n as f32;
        p.circle_filled(c + off, r + spread * (1.0 - t), black(a / (n as f32 * 1.4)));
    }
}

/// Soft drop shadow built from stacked translucent rounded rectangles.
pub fn shadow_rect(p: &Painter, rect: Rect, rad: f32, off: Vec2, spread: f32, a: f32) {
    let n = 6;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let e = spread * (1.0 - t);
        p.rect_filled(rect.translate(off).expand(e), rad + e, black(a / (n as f32 * 1.4)));
    }
}

/// Thick arc drawn as a gradient strip with round caps.
pub fn arc_band(p: &Painter, c: Pos2, r: f32, w: f32, a0: f32, a1: f32, c0: Color32, c1: Color32) {
    if (a1 - a0).abs() < 0.01 {
        return;
    }
    let n = (((a1 - a0).abs() / 4.0).ceil() as usize).max(2);
    let mut m = Mesh::default();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = a0 + (a1 - a0) * t;
        let col = mix(c0, c1, t);
        m.colored_vertex(pol(c, r - w / 2.0, a), col);
        m.colored_vertex(pol(c, r + w / 2.0, a), col);
    }
    for i in 0..n as u32 {
        let k = i * 2;
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 3, k + 2);
    }
    p.add(Shape::mesh(m));
    p.circle_filled(pol(c, r, a0), w / 2.0, c0);
    p.circle_filled(pol(c, r, a1), w / 2.0, c1);
}

/// Plain stroked arc (anti-aliased).
pub fn arc_line(p: &Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: egui::Stroke) {
    let n = (((a1 - a0).abs() / 3.0).ceil() as usize).max(2);
    let pts: Vec<Pos2> = (0..=n).map(|i| pol(c, r, a0 + (a1 - a0) * i as f32 / n as f32)).collect();
    p.add(Shape::line(pts, stroke));
}

/// Line segment with round caps.
pub fn round_line(p: &Painter, a: Pos2, b: Pos2, w: f32, col: Color32) {
    p.line_segment([a, b], egui::Stroke::new(w, col));
    p.circle_filled(a, w / 2.0, col);
    p.circle_filled(b, w / 2.0, col);
}

/// Glow behind a line (stacked translucent strokes).
pub fn glow_line(p: &Painter, a: Pos2, b: Pos2, w: f32, col: Color32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    round_line(p, a, b, w + 6.0, alpha(col, 0.10 * strength));
    round_line(p, a, b, w + 3.0, alpha(col, 0.18 * strength));
}

/// Glow behind a disc.
pub fn glow_disc(p: &Painter, c: Pos2, r: f32, col: Color32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    for i in 0..4 {
        let k = i as f32 / 4.0;
        p.circle_filled(c, r + 7.0 * (1.0 - k), alpha(col, 0.07 * strength));
    }
}

/// Glow behind a rounded rectangle.
pub fn glow_rect(p: &Painter, rect: Rect, rad: f32, col: Color32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    for i in 0..4 {
        let e = 8.0 * (1.0 - i as f32 / 4.0);
        p.rect_filled(rect.expand(e), rad + e, alpha(col, 0.06 * strength));
    }
}

/// Normalise `v` from `lo..hi` into `0..1`.
pub fn norm(v: f32, lo: f32, hi: f32) -> f32 {
    if (hi - lo).abs() < f32::EPSILON {
        0.0
    } else {
        ((v - lo) / (hi - lo)).clamp(0.0, 1.0)
    }
}

pub fn denorm(t: f32, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * t.clamp(0.0, 1.0)
}

pub fn square(c: Pos2, half: f32) -> Rect {
    Rect::from_center_size(c, vec2(half * 2.0, half * 2.0))
}

/// Fill the area between a polyline (left to right) and a horizontal baseline with a vertical fade.
pub fn fill_under(p: &Painter, pts: &[Pos2], base_y: f32, top: Color32, bottom: Color32) {
    if pts.len() < 2 {
        return;
    }
    let mut m = Mesh::default();
    for q in pts {
        m.colored_vertex(*q, top);
        m.colored_vertex(pos2(q.x, base_y), bottom);
    }
    for i in 0..(pts.len() as u32 - 1) {
        let k = i * 2;
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 3, k + 2);
    }
    p.add(Shape::mesh(m));
}
