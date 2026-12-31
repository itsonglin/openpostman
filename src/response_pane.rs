//! Request/Response splitter and response pane container.
//!
//! Owns the horizontal divider between the request editor and the response
//! viewer: hovering or dragging it turns the line blue, dragging vertically
//! resizes the response area, and leaving restores the normal gray line.

use crate::request::RequestTab;
use crate::response::draw_response_section;
use crate::theme::BORDER_STRONG;
use eframe::egui::{self, Align, Color32, CursorIcon, Layout, Sense, Stroke, Ui, Vec2};

/// Height of the divider's interaction band.
const SPLITTER_H: f32 = 6.0;
/// Normal divider line color.
const SPLITTER_GRAY: Color32 = BORDER_STRONG;
/// Hovered / dragging divider line color.
const SPLITTER_BLUE: Color32 = Color32::from_rgb(9, 123, 237);

/// Draws the resizable request/response splitter followed by the response pane,
/// consuming the remaining height of the workspace.
///
/// `rest_h` is the full height shared by the request editor, splitter and
/// response pane, used to convert pixel drags into split fractions.
pub(crate) fn draw_response_pane(ui: &mut Ui, tab: &mut RequestTab, rest_h: f32) {
    // 10px breathing room between the request editor and the divider.
    ui.add_space(10.0);

    // ----- Divider between request and response -----
    let divider = ui.allocate_response(
        Vec2::new(ui.available_width(), SPLITTER_H),
        Sense::drag(),
    );
    let active = divider.hovered() || divider.dragged();
    if active {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    let (color, width) = if active {
        (SPLITTER_BLUE, 2.0)
    } else {
        (SPLITTER_GRAY, 1.0)
    };
    ui.painter().hline(
        divider.rect.left()..=divider.rect.right(),
        divider.rect.center().y,
        Stroke::new(width, color),
    );
    if divider.dragged_by(egui::PointerButton::Primary) {
        let delta = divider.drag_delta().y / rest_h.max(1.0);
        tab.split = (tab.split + delta).clamp(0.22, 0.78);
    }

    // ----- Response viewer fills the remaining height -----
    let response_h = ui.available_height();
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), response_h),
        Layout::top_down(Align::Min),
        |ui| {
            draw_response_section(ui, tab);
        },
    );
}
