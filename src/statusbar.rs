//! Full-width status bar pinned to the bottom of the window.

use crate::icons::{
    draw_bulb_icon, draw_console_icon, draw_help_icon, draw_keyboard_icon, draw_panel_icon,
    draw_sidebar_toggle_icon, draw_status_search_icon,
};
use crate::theme::{LIGHT_FILL_HOVER, ORANGE};
use eframe::egui::{Color32, CursorIcon, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

/// Height of the status bar including its 1px top border.
pub(crate) const STATUS_BAR_H: f32 = 22.0;

const BAR_BG: Color32 = Color32::from_rgb(250, 250, 250);
const BAR_BORDER: Color32 = Color32::from_rgb(212, 212, 212);
const ICON_GRAY: Color32 = Color32::from_rgb(128, 128, 128);
const BUTTON_W: f32 = 22.0;
const BUTTON_H: f32 = 18.0;
/// Horizontal pitch between icon centers.
const ICON_PITCH: f32 = 26.0;
/// Distance from the window edge to the nearest icon center.
const ICON_INSET: f32 = 13.0;

/// Draws the bottom status bar at the current cursor position and consumes the
/// remaining horizontal space of the parent layout.
///
/// Returns `true` when the sidebar toggle (first left button) was clicked.
pub(crate) fn draw_status_bar(ui: &mut Ui, sidebar_visible: bool) -> bool {
    let mut toggle_sidebar = false;
    let bounds = ui.max_rect();
    let rect = Rect::from_min_size(
        Pos2::new(ui.cursor().min.x, bounds.bottom() - STATUS_BAR_H),
        Vec2::new(bounds.width(), STATUS_BAR_H),
    );
    let p = ui.painter();
    p.rect_filled(rect, 0.0, BAR_BG);
    p.hline(
        rect.left()..=rect.right(),
        rect.top(),
        Stroke::new(1.0, BAR_BORDER),
    );
    ui.allocate_rect(rect, Sense::hover());

    let cy = rect.center().y + 0.5;

    // Left group: sidebar toggle (orange when expanded, gray when collapsed),
    // search, console.
    let left = [
        (rect.left() + ICON_INSET, 0usize),
        (rect.left() + ICON_INSET + ICON_PITCH, 1),
        (rect.left() + ICON_INSET + ICON_PITCH * 2.0, 2),
    ];
    for (cx, kind) in left {
        let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(BUTTON_W, BUTTON_H));
        let resp = ui.interact(r, ui.id().with(("status_left", kind)), Sense::click());
        if resp.hovered() {
            ui.painter()
                .rect_filled(r, Rounding::same(3.0), LIGHT_FILL_HOVER);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if kind == 0 && resp.clicked() {
            toggle_sidebar = true;
        }
        let c = r.center();
        match kind {
            0 => {
                let color = if sidebar_visible { ORANGE } else { ICON_GRAY };
                draw_sidebar_toggle_icon(ui.painter(), c, color)
            }
            1 => draw_status_search_icon(ui.painter(), c, ICON_GRAY),
            _ => draw_console_icon(ui.painter(), c, ICON_GRAY),
        }
    }

    // Right group: lightbulb, layout, keyboard, help.
    let right = [
        (rect.right() - ICON_INSET - ICON_PITCH * 3.0, 0usize),
        (rect.right() - ICON_INSET - ICON_PITCH * 2.0, 1),
        (rect.right() - ICON_INSET - ICON_PITCH, 2),
        (rect.right() - ICON_INSET, 3),
    ];
    for (cx, kind) in right {
        let r = Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(BUTTON_W, BUTTON_H));
        let resp = ui.interact(r, ui.id().with(("status_right", kind)), Sense::click());
        if resp.hovered() {
            ui.painter()
                .rect_filled(r, Rounding::same(3.0), LIGHT_FILL_HOVER);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let c = r.center();
        match kind {
            0 => draw_bulb_icon(ui.painter(), c, ICON_GRAY),
            1 => draw_panel_icon(ui.painter(), c, ICON_GRAY),
            2 => draw_keyboard_icon(ui.painter(), c, ICON_GRAY),
            _ => draw_help_icon(ui.painter(), c, ICON_GRAY),
        }
    }
    toggle_sidebar
}
