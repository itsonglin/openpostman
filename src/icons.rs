//! Hand-drawn vector icons used across the UI (no external image assets).

use crate::theme::WHITE;
use eframe::egui::{self, Color32, Pos2, Rect, Rounding, Stroke, Vec2};

pub(crate) fn draw_grid_icon(p: &egui::Painter, center: Pos2, color: Color32) {
    for dx in [-3.5_f32, 2.5_f32] {
        for dy in [-3.5_f32, 2.5_f32] {
            p.rect_filled(
                Rect::from_min_size(
                    Pos2::new(center.x + dx, center.y + dy),
                    Vec2::new(4.0, 4.0),
                ),
                0.0,
                color,
            );
        }
    }
}

pub(crate) fn draw_gear_icon(p: &egui::Painter, c: Pos2, color: Color32, bg: Color32) {
    // Solid eight-toothed cog with a transparent center hole.
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4 - std::f32::consts::FRAC_PI_2;
        let (sin, cos) = a.sin_cos();
        let (nx, ny) = (-sin, cos);
        let tooth = [
            Pos2::new(c.x + cos * 4.2 + nx * 1.5, c.y + sin * 4.2 + ny * 1.5),
            Pos2::new(c.x + cos * 8.0 + nx * 1.25, c.y + sin * 8.0 + ny * 1.25),
            Pos2::new(c.x + cos * 8.0 - nx * 1.25, c.y + sin * 8.0 - ny * 1.25),
            Pos2::new(c.x + cos * 4.2 - nx * 1.5, c.y + sin * 4.2 - ny * 1.5),
        ];
        p.add(egui::Shape::convex_polygon(tooth.to_vec(), color, Stroke::NONE));
    }
    p.circle_filled(c, 5.6, color);
    p.circle_filled(c, 2.1, bg);
}

pub(crate) fn draw_eye_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    // Classic almond-shaped eye outline with a small pupil.
    let half_w = 7.0;
    let cp_x = 4.6;
    let cp_y = 4.8;
    let mut points = Vec::with_capacity(50);
    let cubic = |p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, t: f32| {
        let u = 1.0 - t;
        Pos2::new(
            u * u * u * p0.x + 3.0 * u * u * t * p1.x + 3.0 * u * t * t * p2.x + t * t * t * p3.x,
            u * u * u * p0.y + 3.0 * u * u * t * p1.y + 3.0 * u * t * t * p2.y + t * t * t * p3.y,
        )
    };
    let steps = 24;
    // Upper lid from left corner to right corner.
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        points.push(cubic(
            Pos2::new(c.x - half_w, c.y),
            Pos2::new(c.x - cp_x, c.y - cp_y),
            Pos2::new(c.x + cp_x, c.y - cp_y),
            Pos2::new(c.x + half_w, c.y),
            t,
        ));
    }
    // Lower lid from right corner back to left corner.
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        points.push(cubic(
            Pos2::new(c.x + half_w, c.y),
            Pos2::new(c.x + cp_x, c.y + cp_y),
            Pos2::new(c.x - cp_x, c.y + cp_y),
            Pos2::new(c.x - half_w, c.y),
            t,
        ));
    }
    p.add(egui::Shape::line(points, Stroke::new(1.9, color)));
    p.circle_filled(c, 2.0, color);
}

pub(crate) fn draw_dropdown_triangle(p: &egui::Painter, c: Pos2, color: Color32) {
    let tri = [
        Pos2::new(c.x - 4.0, c.y - 2.3),
        Pos2::new(c.x + 4.0, c.y - 2.3),
        Pos2::new(c.x, c.y + 2.3),
    ];
    p.add(egui::Shape::convex_polygon(tri.to_vec(), color, Stroke::NONE));
}

/// "Wrap Line" icon: a full-width top line, a middle line that hooks down at
/// the right and returns left into a filled left-pointing arrowhead, plus a
/// short separate line at the lower left.
pub(crate) fn draw_wrap_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let left = c.x - 7.5;
    let right = c.x + 7.5;
    let y_top = c.y - 5.5;
    let y_mid = c.y;
    let y_bot = c.y + 5.5;
    // Top full-width line.
    p.line_segment([Pos2::new(left, y_top), Pos2::new(right, y_top)], stroke);
    // Middle line runs right, then curls down around the right edge.
    let r = (y_bot - y_mid) / 2.0;
    let hook_x = right - r;
    p.line_segment([Pos2::new(left, y_mid), Pos2::new(hook_x, y_mid)], stroke);
    let arc_c = Pos2::new(hook_x, y_mid + r);
    let mut arc = Vec::with_capacity(13);
    for i in 0..=12 {
        let t = i as f32 / 12.0;
        let a = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::PI;
        arc.push(Pos2::new(arc_c.x + r * a.cos(), arc_c.y + r * a.sin()));
    }
    p.add(egui::Shape::line(arc, stroke));
    // Lower row returns left into a solid left-pointing arrowhead.
    let head_back = c.x + 2.6;
    p.line_segment(
        [Pos2::new(arc_c.x, y_bot), Pos2::new(head_back, y_bot)],
        stroke,
    );
    let half_w = 3.6;
    let tip = Pos2::new(head_back - half_w, y_bot);
    let head = vec![
        tip,
        Pos2::new(head_back, y_bot - 3.1),
        Pos2::new(head_back, y_bot + 3.1),
    ];
    p.add(egui::Shape::convex_polygon(head, color, Stroke::NONE));
    // Short line on the lower left, separated from the arrow tip.
    p.line_segment(
        [Pos2::new(left, y_bot), Pos2::new(left + 4.6, y_bot)],
        stroke,
    );
}

pub(crate) fn draw_magnifier_icon(p: &egui::Painter, c: Pos2, color: Color32) {    p.circle_stroke(c, 4.5, Stroke::new(1.4, color));
    p.line_segment(
        [Pos2::new(c.x + 3.5, c.y + 3.5), Pos2::new(c.x + 7.5, c.y + 7.5)],
        Stroke::new(1.4, color),
    );
}

pub(crate) fn draw_copy_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    p.rect_stroke(
        Rect::from_min_size(Pos2::new(c.x - 6.0, c.y - 6.0), Vec2::new(9.0, 9.0)),
        1.0,
        Stroke::new(1.3, color),
    );
    p.rect_stroke(
        Rect::from_min_size(Pos2::new(c.x - 2.0, c.y - 2.0), Vec2::new(9.0, 9.0)),
        1.0,
        Stroke::new(1.3, color),
    );
}

pub(crate) fn draw_chevron_down(p: &egui::Painter, c: Pos2, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    p.line_segment(
        [Pos2::new(c.x - 4.0, c.y - 1.5), Pos2::new(c.x, c.y + 2.5)],
        stroke,
    );
    p.line_segment(
        [Pos2::new(c.x, c.y + 2.5), Pos2::new(c.x + 4.0, c.y - 1.5)],
        stroke,
    );
}

pub(crate) fn draw_disclosure_triangle(p: &egui::Painter, c: Pos2, collapsed: bool, color: Color32) {
    let points = if collapsed {
        vec![
            Pos2::new(c.x - 3.0, c.y - 4.0),
            Pos2::new(c.x - 3.0, c.y + 4.0),
            Pos2::new(c.x + 4.0, c.y),
        ]
    } else {
        vec![
            Pos2::new(c.x - 4.0, c.y - 3.0),
            Pos2::new(c.x + 4.0, c.y - 3.0),
            Pos2::new(c.x, c.y + 4.0),
        ]
    };
    p.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
}

pub(crate) fn draw_plus_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.5, color);
    p.line_segment([Pos2::new(c.x - 4.5, c.y), Pos2::new(c.x + 4.5, c.y)], s);
    p.line_segment([Pos2::new(c.x, c.y - 4.5), Pos2::new(c.x, c.y + 4.5)], s);
}

pub(crate) fn draw_ellipsis_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    for dx in [-4.5_f32, 0.0, 4.5] {
        p.circle_filled(Pos2::new(c.x + dx, c.y), 1.4, color);
    }
}

pub(crate) fn draw_trash_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.3, color);
    // lid + handle
    p.line_segment(
        [Pos2::new(c.x - 5.5, c.y - 3.5), Pos2::new(c.x + 5.5, c.y - 3.5)],
        s,
    );
    p.line_segment(
        [Pos2::new(c.x - 2.0, c.y - 3.5), Pos2::new(c.x - 2.0, c.y - 5.2)],
        s,
    );
    p.line_segment(
        [Pos2::new(c.x + 2.0, c.y - 3.5), Pos2::new(c.x + 2.0, c.y - 5.2)],
        s,
    );
    p.line_segment(
        [Pos2::new(c.x - 2.0, c.y - 5.2), Pos2::new(c.x + 2.0, c.y - 5.2)],
        s,
    );
    // slightly tapered body
    let body = [
        Pos2::new(c.x - 4.2, c.y - 2.0),
        Pos2::new(c.x - 3.3, c.y + 5.5),
        Pos2::new(c.x + 3.3, c.y + 5.5),
        Pos2::new(c.x + 4.2, c.y - 2.0),
    ];
    for w in body.windows(2) {
        p.line_segment([w[0], w[1]], s);
    }
    // slats
    p.line_segment(
        [Pos2::new(c.x - 1.4, c.y + 0.2), Pos2::new(c.x - 1.1, c.y + 3.8)],
        Stroke::new(1.1, color),
    );
    p.line_segment(
        [Pos2::new(c.x + 1.4, c.y + 0.2), Pos2::new(c.x + 1.1, c.y + 3.8)],
        Stroke::new(1.1, color),
    );
}

pub(crate) fn draw_pulse_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let pts = [
        Pos2::new(c.x - 7.0, c.y + 0.5),
        Pos2::new(c.x - 3.2, c.y + 0.5),
        Pos2::new(c.x - 1.4, c.y - 4.2),
        Pos2::new(c.x + 0.8, c.y + 4.2),
        Pos2::new(c.x + 2.6, c.y - 1.2),
        Pos2::new(c.x + 7.0, c.y - 1.2),
    ];
    for w in pts.windows(2) {
        p.line_segment([w[0], w[1]], Stroke::new(1.4, color));
    }
}

pub(crate) fn draw_document_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let rect = Rect::from_min_size(Pos2::new(c.x - 4.5, c.y - 6.0), Vec2::new(9.0, 12.0));
    p.rect_filled(rect, Rounding::same(1.0), color);
    for &dy in &[-2.4_f32, 0.0, 2.4] {
        p.line_segment(
            [Pos2::new(c.x - 2.6, c.y + dy), Pos2::new(c.x + 2.6, c.y + dy)],
            Stroke::new(1.2, WHITE),
        );
    }
}

pub(crate) fn draw_mock_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let rect = Rect::from_min_size(Pos2::new(c.x - 6.0, c.y - 4.5), Vec2::new(12.0, 9.0));
    p.rect_stroke(rect, Rounding::same(1.5), Stroke::new(1.3, color));
    p.line_segment(
        [Pos2::new(c.x - 6.0, c.y + 0.8), Pos2::new(c.x + 6.0, c.y + 0.8)],
        Stroke::new(1.2, color),
    );
    p.circle_filled(Pos2::new(c.x - 3.6, c.y - 1.8), 1.0, color);
    p.circle_filled(Pos2::new(c.x - 3.6, c.y + 2.8), 1.0, color);
}

pub(crate) fn draw_history_menu_icon(p: &egui::Painter, c: Pos2, icon: usize, color: Color32) {
    match icon {
        0 => draw_plus_icon(p, c, color),
        1 => draw_pulse_icon(p, c, color),
        2 => draw_document_icon(p, c, color),
        3 => draw_mock_icon(p, c, color),
        _ => draw_trash_icon(p, c, color),
    }
}

// ---- Status bar icons ----
// Drawn in a compact 11px box so they fit the 22px status bar.
const SK: f32 = 0.68;

pub(crate) fn draw_sidebar_toggle_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    // Outline panel with a narrow left column holding four rows.
    let s = Stroke::new(1.1, color);
    let r = Rect::from_center_size(c, Vec2::new(16.0 * SK, 14.0 * SK));
    p.rect_stroke(r, Rounding::same(0.0), s);
    let split_x = r.left() + 6.0 * SK;
    p.line_segment(
        [Pos2::new(split_x, r.top()), Pos2::new(split_x, r.bottom())],
        Stroke::new(1.0, color),
    );
    for i in 0..4 {
        let y = r.top() + (2.7 + i as f32 * 2.8) * SK;
        p.line_segment(
            [Pos2::new(r.left() + 1.7 * SK, y), Pos2::new(split_x - 1.2 * SK, y)],
            Stroke::new(1.1, color),
        );
    }
}

pub(crate) fn draw_status_search_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let cc = Pos2::new(c.x - 1.2 * SK, c.y - 1.2 * SK);
    let s = Stroke::new(1.15, color);
    p.circle_stroke(cc, 5.0 * SK, s);
    p.line_segment(
        [
            Pos2::new(cc.x + 3.6 * SK, cc.y + 3.6 * SK),
            Pos2::new(cc.x + 7.4 * SK, cc.y + 7.4 * SK),
        ],
        s,
    );
}

pub(crate) fn draw_console_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.15, color);
    let r = Rect::from_center_size(c, Vec2::new(15.0 * SK, 14.0 * SK));
    p.rect_stroke(r, Rounding::same(0.0), s);
    // Title bar divider.
    p.line_segment(
        [
            Pos2::new(r.left(), r.top() + 3.6 * SK),
            Pos2::new(r.right(), r.top() + 3.6 * SK),
        ],
        Stroke::new(1.05, color),
    );
    // ">_" prompt.
    let q = |x: f32, y: f32| Pos2::new(c.x + x * SK, c.y + y * SK);
    let ps = Stroke::new(1.05, color);
    let px = -4.5;
    let py = -0.6;
    p.line_segment([q(px, py), q(px + 2.0, py + 1.6)], ps);
    p.line_segment([q(px + 2.0, py + 1.6), q(px, py + 3.2)], ps);
    p.line_segment([q(px + 3.6, py + 3.4), q(px + 6.4, py + 3.4)], ps);
}

pub(crate) fn draw_bulb_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let q = |x: f32, y: f32| Pos2::new(c.x + x * SK, c.y + y * SK);
    let s = Stroke::new(1.05, color);
    let cc = q(0.0, -1.8);
    p.circle_stroke(cc, 4.8 * SK, s);
    // Neck tapering into the socket.
    p.line_segment([q(-3.6, 1.9), q(-1.8, 4.4)], s);
    p.line_segment([q(3.6, 1.9), q(1.8, 4.4)], s);
    // Solid screw base.
    let base = [q(-1.8, 4.2), q(1.8, 4.2), q(2.0, 6.6), q(-2.0, 6.6)];
    p.add(egui::Shape::convex_polygon(
        base.to_vec(),
        color,
        Stroke::NONE,
    ));
}

pub(crate) fn draw_panel_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let r = Rect::from_center_size(c, Vec2::new(16.0 * SK, 14.0 * SK));
    p.rect_stroke(r, Rounding::same(0.0), Stroke::new(1.15, color));
    p.line_segment(
        [Pos2::new(c.x, r.top()), Pos2::new(c.x, r.bottom())],
        Stroke::new(1.0, color),
    );
    p.rect_filled(
        Rect::from_center_size(
            Pos2::new(c.x - 4.3 * SK, c.y),
            Vec2::new(3.6 * SK, 3.6 * SK),
        ),
        Rounding::same(0.3),
        color,
    );
    p.rect_filled(
        Rect::from_center_size(
            Pos2::new(c.x + 4.0 * SK, c.y),
            Vec2::new(2.8 * SK, 2.8 * SK),
        ),
        Rounding::same(0.3),
        color,
    );
}

pub(crate) fn draw_keyboard_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    let s = Stroke::new(1.05, color);
    let q = |x: f32, y: f32| Pos2::new(c.x + x * SK, c.y + y * SK);
    let body = Rect::from_min_max(q(-7.5, 0.8), q(7.5, 7.8));
    p.rect_stroke(body, Rounding::same(1.0), s);
    // Cable looping down into the top-left corner of the keyboard.
    let wire = Stroke::new(1.05, color);
    p.line_segment([q(-5.2, 0.8), q(-5.2, -4.6)], wire);
    p.line_segment([q(-5.2, -4.6), q(-4.4, -6.0)], wire);
    p.line_segment([q(-4.4, -6.0), q(-2.2, -6.0)], wire);
    p.line_segment([q(-2.2, -6.0), q(-1.0, -4.6)], wire);
    p.line_segment([q(-1.0, -4.6), q(-1.0, 0.8)], wire);
    // Two rows of keys.
    for row in 0..2 {
        let y = c.y + (3.0 + row as f32 * 2.0) * SK;
        for i in 0..7 {
            let x = c.x + (-5.4 + i as f32 * 1.8) * SK;
            p.rect_filled(
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(0.8, 0.8)),
                0.0,
                color,
            );
        }
    }
    // Space bar.
    p.line_segment([q(-2.4, 6.3), q(2.4, 6.3)], Stroke::new(1.1, color));
}

pub(crate) fn draw_help_icon(p: &egui::Painter, c: Pos2, color: Color32) {
    p.circle_stroke(c, 8.0 * SK, Stroke::new(1.05, color));
    p.text(
        Pos2::new(c.x, c.y + 0.2),
        egui::Align2::CENTER_CENTER,
        "?",
        egui::FontId::proportional(8.0),
        color,
    );
}
