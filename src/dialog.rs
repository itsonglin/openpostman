//! Modal dialogs (currently the destructive "DELETE HISTORY" confirmation).

use crate::app::{Action, ConfirmDelete, PostmanApp};
use crate::theme::*;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Rounding, Sense, Stroke, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogResult {
    None,
    Cancel,
    Delete,
}

const DLG_W: f32 = 560.0;
const DLG_H: f32 = 184.0;
const DLG_HEADER_H: f32 = 47.0;
const DLG_PAD_X: f32 = 24.0;
const DLG_BTN_W: f32 = 110.0;
const DLG_BTN_H: f32 = 46.0;

/// Custom modal dialog matching Postman's "DELETE HISTORY" confirmation.
pub(crate) fn draw_delete_history_dialog(ctx: &egui::Context) -> DialogResult {
    let mut result = DialogResult::None;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        result = DialogResult::Cancel;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        result = DialogResult::Delete;
    }

    let screen = ctx.screen_rect();
    let pointer = ctx.pointer_hover_pos();

    // Dim overlay: blocks clicks on the UI behind the dialog.
    egui::Area::new(egui::Id::new("delete_history_dim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(120));
            if resp.clicked() {
                result = DialogResult::Cancel;
            }
        });

    let size = Vec2::new(DLG_W, DLG_H);
    let pos = Pos2::new(
        (screen.center().x - size.x / 2.0).round(),
        (screen.center().y - size.y / 2.0).round(),
    );

    let header_bg = Color32::from_rgb(48, 48, 48);
    let cancel_bg = Color32::from_rgb(236, 236, 236);
    let cancel_bg_hover = Color32::from_rgb(222, 222, 222);
    let cancel_fg = Color32::from_rgb(110, 110, 110);
    let delete_bg = Color32::from_rgb(235, 57, 53);
    let delete_bg_hover = Color32::from_rgb(214, 44, 40);
    let focus_blue = Color32::from_rgb(9, 123, 237);
    let body_fg = Color32::from_rgb(55, 55, 55);
    let close_fg = Color32::from_rgb(160, 160, 160);

    egui::Area::new(egui::Id::new("delete_history_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let p = ui.painter();

            // Soft drop shadow.
            p.add(
                egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 6.0),
                    blur: 24.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(70),
                }
                .as_shape(rect, Rounding::same(2.0)),
            );

            // Card background.
            p.rect_filled(rect, Rounding::same(2.0), WHITE);

            // Dark header bar.
            let header_rect = Rect::from_min_size(rect.min, Vec2::new(size.x, DLG_HEADER_H));
            p.rect_filled(
                header_rect,
                Rounding {
                    nw: 2.0,
                    ne: 2.0,
                    sw: 0.0,
                    se: 0.0,
                },
                header_bg,
            );
            // Title (drawn twice for a slightly bolder weight).
            for dx in [0.0, 0.6] {
                p.text(
                    Pos2::new(rect.left() + DLG_PAD_X + dx, header_rect.center().y),
                    Align2::LEFT_CENTER,
                    "DELETE HISTORY",
                    FontId::proportional(16.0),
                    WHITE,
                );
            }

            // Close (X) button on the right of the header.
            let close_center = Pos2::new(header_rect.right() - 26.0, header_rect.center().y);
            let close_rect = Rect::from_center_size(close_center, Vec2::new(34.0, 34.0));
            let close_resp = ui.interact(
                close_rect,
                ui.id().with("delete_history_close"),
                Sense::click(),
            );
            let close_hover = pointer.map_or(false, |pt| close_rect.contains(pt));
            if close_hover {
                p.rect_filled(close_rect, Rounding::same(2.0), Color32::from_white_alpha(28));
            }
            let xc = if close_hover {
                Color32::from_rgb(235, 235, 235)
            } else {
                close_fg
            };
            let arm = 6.0;
            let x_stroke = Stroke::new(1.6, xc);
            p.line_segment(
                [
                    Pos2::new(close_center.x - arm, close_center.y - arm),
                    Pos2::new(close_center.x + arm, close_center.y + arm),
                ],
                x_stroke,
            );
            p.line_segment(
                [
                    Pos2::new(close_center.x + arm, close_center.y - arm),
                    Pos2::new(close_center.x - arm, close_center.y + arm),
                ],
                x_stroke,
            );
            if close_resp.clicked() {
                result = DialogResult::Cancel;
            }
            if close_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            // Confirmation message.
            p.text(
                Pos2::new(rect.left() + DLG_PAD_X, header_rect.bottom() + 34.0),
                Align2::LEFT_CENTER,
                "Are you sure you want to delete ?",
                FontId::proportional(15.0),
                body_fg,
            );

            // Buttons anchored to the bottom-right.
            let btn_y = rect.bottom() - 23.0 - DLG_BTN_H;
            let delete_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 27.0 - DLG_BTN_W, btn_y),
                Vec2::new(DLG_BTN_W, DLG_BTN_H),
            );
            let cancel_rect = Rect::from_min_size(
                Pos2::new(delete_rect.left() - 19.0 - DLG_BTN_W, btn_y),
                Vec2::new(DLG_BTN_W, DLG_BTN_H),
            );

            let cancel_resp = ui.interact(
                cancel_rect,
                ui.id().with("delete_history_cancel"),
                Sense::click(),
            );
            let delete_resp = ui.interact(
                delete_rect,
                ui.id().with("delete_history_confirm"),
                Sense::click(),
            );

            // Cancel: light gray button with muted text.
            let cancel_hovered = pointer.map_or(false, |pt| cancel_rect.contains(pt));
            p.rect_filled(
                cancel_rect,
                Rounding::same(2.0),
                if cancel_hovered {
                    cancel_bg_hover
                } else {
                    cancel_bg
                },
            );
            p.text(
                cancel_rect.center(),
                Align2::CENTER_CENTER,
                "Cancel",
                FontId::proportional(15.0),
                cancel_fg,
            );

            // Delete: red button, white text, blue focus ring (as in Postman).
            let delete_hovered = pointer.map_or(false, |pt| delete_rect.contains(pt));
            p.rect_filled(
                delete_rect.expand(2.0),
                Rounding::same(3.0),
                focus_blue,
            );
            p.rect_filled(
                delete_rect,
                Rounding::same(2.0),
                if delete_hovered {
                    delete_bg_hover
                } else {
                    delete_bg
                },
            );
            p.text(
                delete_rect.center(),
                Align2::CENTER_CENTER,
                "Delete",
                FontId::proportional(15.0),
                WHITE,
            );

            if cancel_hovered || delete_hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if cancel_resp.clicked() {
                result = DialogResult::Cancel;
            }
            if delete_resp.clicked() {
                result = DialogResult::Delete;
            }
        });

    result
}

impl PostmanApp {
    /// Renders the delete confirmation dialog on top of everything, if open.
    pub(crate) fn draw_confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(target) = self.confirm_delete.clone() else {
            return;
        };
        match draw_delete_history_dialog(ctx) {
            DialogResult::None => {}
            DialogResult::Cancel => self.confirm_delete = None,
            DialogResult::Delete => {
                self.confirm_delete = None;
                match target {
                    ConfirmDelete::Date(date) => {
                        self.handle_action(Action::DeleteHistoryDate(date))
                    }
                    ConfirmDelete::AllHistory => self.handle_action(Action::ClearHistory),
                }
            }
        }
    }
}
