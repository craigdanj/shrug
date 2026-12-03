//! Vector icons drawn with the egui painter, so skins can recolour and glow them.

use egui::{vec2, Color32, Painter, Pos2, Shape, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Power,
    Phase,
    Cue,
    Play,
    Stop,
    Record,
    Loop,
    Return,
    Select,
    Draw,
    Erase,
    Slice,
    Settings,
    Save,
    Load,
    Prev,
    Next,
    ZoomIn,
    ZoomOut,
    Check,
}

fn draw(p: &Painter, icon: Icon, c: Pos2, s: f32, w: f32, col: Color32) {
    let pt = |x: f32, y: f32| c + vec2(x * s, y * s);
    let st = Stroke::new(w, col);
    let line = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| pt(*x, *y)).collect();
        p.add(Shape::line(v, st));
    };
    match icon {
        Icon::Power => {
            line(&[(0.0, -0.75), (0.0, -0.05)]);
            crate::paint::arc_line(p, c, 0.65 * s, 40.0, 320.0, st);
        }
        Icon::Phase => {
            p.circle_stroke(c, 0.55 * s, st);
            line(&[(-0.45, 0.45), (0.45, -0.45)]);
        }
        Icon::Cue => {
            crate::paint::arc_line(p, pt(0.0, 0.1), 0.62 * s, -90.0, 90.0, st);
            line(&[(-0.62, 0.1), (-0.62, 0.35)]);
            line(&[(0.62, 0.1), (0.62, 0.35)]);
            p.rect_filled(egui::Rect::from_center_size(pt(-0.62, 0.45), vec2(0.3 * s, 0.5 * s)), 2.0, col);
            p.rect_filled(egui::Rect::from_center_size(pt(0.62, 0.45), vec2(0.3 * s, 0.5 * s)), 2.0, col);
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(vec![pt(-0.5, -0.7), pt(0.7, 0.0), pt(-0.5, 0.7)], col, Stroke::NONE));
        }
        Icon::Stop => {
            p.rect_filled(egui::Rect::from_center_size(c, vec2(1.2 * s, 1.2 * s)), 2.0, col);
        }
        Icon::Record => {
            p.circle_filled(c, 0.6 * s, col);
        }
        Icon::Loop => {
            line(&[(-0.65, -0.05), (-0.65, -0.4), (0.5, -0.4)]);
            line(&[(0.25, -0.65), (0.5, -0.4), (0.25, -0.15)]);
            line(&[(0.65, 0.05), (0.65, 0.4), (-0.5, 0.4)]);
            line(&[(-0.25, 0.15), (-0.5, 0.4), (-0.25, 0.65)]);
        }
        Icon::Return => {
            line(&[(-0.65, -0.65), (-0.65, 0.65)]);
            p.add(Shape::convex_polygon(vec![pt(0.65, -0.65), pt(-0.3, 0.0), pt(0.65, 0.65)], col, Stroke::NONE));
        }
        Icon::Select => {
            p.add(Shape::convex_polygon(vec![pt(-0.45, -0.7), pt(0.55, 0.05), pt(0.0, 0.2)], col, Stroke::NONE));
            line(&[(0.05, 0.1), (0.35, 0.7)]);
        }
        Icon::Draw => {
            line(&[(-0.65, 0.65), (0.45, -0.45)]);
            line(&[(-0.65, 0.65), (-0.5, 0.2)]);
            line(&[(-0.65, 0.65), (-0.2, 0.5)]);
            line(&[(0.45, -0.45), (0.65, -0.65)]);
        }
        Icon::Erase => {
            p.add(Shape::closed_line(vec![pt(-0.65, 0.15), pt(0.1, -0.65), pt(0.65, -0.2), pt(-0.1, 0.6)], st));
            line(&[(-0.35, 0.45), (0.3, -0.2)]);
        }
        Icon::Slice => {
            line(&[(0.0, -0.75), (0.0, 0.75)]);
            line(&[(-0.35, -0.4), (0.0, -0.75), (0.35, -0.4)]);
            line(&[(-0.35, 0.4), (0.0, 0.75), (0.35, 0.4)]);
        }
        Icon::Settings => {
            p.circle_stroke(c, 0.3 * s, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 0.58 * s, c + d * 0.85 * s], Stroke::new(w * 1.4, col));
            }
        }
        Icon::Save => {
            line(&[(0.0, 0.55), (0.0, -0.55)]);
            line(&[(-0.4, -0.15), (0.0, -0.55), (0.4, -0.15)]);
        }
        Icon::Load => {
            line(&[(0.0, -0.55), (0.0, 0.55)]);
            line(&[(-0.4, 0.15), (0.0, 0.55), (0.4, 0.15)]);
        }
        Icon::Prev => line(&[(0.3, -0.55), (-0.25, 0.0), (0.3, 0.55)]),
        Icon::Next => line(&[(-0.3, -0.55), (0.25, 0.0), (-0.3, 0.55)]),
        Icon::ZoomIn => {
            line(&[(-0.55, 0.0), (0.55, 0.0)]);
            line(&[(0.0, -0.55), (0.0, 0.55)]);
        }
        Icon::ZoomOut => line(&[(-0.55, 0.0), (0.55, 0.0)]),
        Icon::Check => line(&[(-0.55, 0.05), (-0.15, 0.45), (0.6, -0.45)]),
    }
}

/// Paint `icon` centred at `c`, `size` px across. `glow` is 0 for none.
pub fn paint_icon(p: &Painter, icon: Icon, c: Pos2, size: f32, col: Color32, glow: f32) {
    let s = size / 2.0;
    let w = (size * 0.11).max(1.6);
    if glow > 0.0 {
        draw(p, icon, c, s, w + 3.0, crate::paint::alpha(col, 0.18 * glow));
    }
    draw(p, icon, c, s, w, col);
}
