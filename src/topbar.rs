//! Top chrome: menu bar, dark main toolbar and the "New" dropdown menu.

use crate::app::{Action, NewMenu, PostmanApp};
use crate::icons::{draw_chevron_down, draw_grid_icon};
use crate::theme::*;
use eframe::egui::{
    self, Align, Color32, Frame, Label, Layout, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui,
    Vec2,
};

pub(crate) fn draw_menu_bar(ui: &mut Ui) {
    let height = 24.0;
    let start = ui.cursor().min;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), height),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.add_space(8.0);
            for item in ["File", "Edit", "View", "Help"] {
                ui.add(Label::new(
                    RichText::new(item).size(12.0).color(Color32::from_rgb(40, 40, 40)),
                ));
            }
        },
    );
    ui.painter()
        .hline(start.x..=start.x + ui.max_rect().width(), start.y + height - 1.0, Stroke::new(1.0, BORDER));
}

pub(crate) fn draw_top_toolbar(ui: &mut Ui, app: &mut PostmanApp) -> Action {
    let height = 44.0;
    let rect = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.max_rect().width(), height));
    ui.painter().rect_filled(rect, 0.0, DARK_BAR);
    let mut action = Action::None;

    ui.allocate_ui_with_layout(rect.size(), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add_space(10.0);

        let new_btn = ui.add_sized(
            [74.0, 30.0],
            egui::Button::new(RichText::new("+  New").size(13.0).color(WHITE).strong())
                .fill(ORANGE)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(2.0)),
        );
        if new_btn.clicked() {
            action = Action::NewTab;
        }
        app.new_btn_rect = Some(new_btn.rect);

        let caret = ui.add_sized(
            [20.0, 30.0],
            egui::Button::new("")
                .fill(ORANGE)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(2.0)),
        );
        draw_chevron_down(ui.painter(), caret.rect.center(), WHITE);
        if caret.clicked() {
            app.new_menu = if app.new_menu.is_some() {
                None
            } else {
                Some((caret.rect.left_bottom(), NewMenu::HttpRequest))
            };
        }

        ui.add_space(8.0);
        for label in ["Import", "Runner"] {
            ui.add_sized(
                [70.0, 30.0],
                egui::Button::new(RichText::new(label).size(12.0).color(Color32::from_rgb(190, 190, 190)))
                    .fill(DARK_BTN)
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::same(2.0)),
            );
        }
        let plus_btn = ui.add_sized(
            [42.0, 30.0],
            egui::Button::new("+")
                .fill(DARK_BTN)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(2.0)),
        );
        draw_chevron_down(
            ui.painter(),
            Pos2::new(plus_btn.rect.center().x + 9.0, plus_btn.rect.center().y),
            Color32::from_rgb(190, 190, 190),
        );

        // Center workspace switcher
        let center_space = (rect.center().x - 90.0) - ui.cursor().left();
        if center_space > 0.0 {
            ui.add_space(center_space);
        }
        draw_grid_icon(ui.painter(), Pos2::new(ui.cursor().left() + 8.0, rect.center().y), Color32::from_rgb(235, 235, 235));
        ui.add_space(22.0);
        let ws = ui.add(
            Label::new(
                RichText::new("My Workspace")
                    .size(13.0)
                    .color(Color32::from_rgb(235, 235, 235)),
            )
            .sense(Sense::click()),
        );
        draw_chevron_down(
            ui.painter(),
            Pos2::new(ws.rect.right() + 10.0, ws.rect.center().y),
            Color32::from_rgb(235, 235, 235),
        );

    });
    action
}

impl PostmanApp {
    /// Renders the "New" dropdown on top of the main UI.
    pub(crate) fn draw_new_menu(&mut self, ctx: &egui::Context) {
        if self.confirm_delete.is_some() {
            self.new_menu_rect = None;
            return;
        }
        let clicked_outside = ctx.input(|i| {
            if !i.pointer.primary_clicked() {
                return false;
            }
            let Some(pointer) = i.pointer.interact_pos() else {
                return false;
            };
            let in_menu = self
                .new_menu_rect
                .map(|r| r.contains(pointer))
                .unwrap_or(false);
            let in_btn = self
                .new_btn_rect
                .map(|r| r.contains(pointer))
                .unwrap_or(false);
            self.new_menu.is_some() && !in_menu && !in_btn
        });
        if clicked_outside {
            self.new_menu = None;
        }
        let Some((pos, _)) = self.new_menu else {
            self.new_menu_rect = None;
            return;
        };
        let mut menu_action = Action::None;
        let response = egui::Window::new("new_menu")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(
                Frame::none()
                    .fill(WHITE)
                    .stroke(Stroke::new(1.0, BORDER_STRONG)),
            )
            .fixed_pos(pos)
            .show(ctx, |ui| {
                ui.set_width(184.0);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (label, kind) in [
                    ("HTTP Request", NewMenu::HttpRequest),
                    ("Collection", NewMenu::Collection),
                    ("Environment", NewMenu::Environment),
                    ("Documentation", NewMenu::Documentation),
                ] {
                    let r = ui.add_sized(
                        [184.0, 30.0],
                        Label::new(RichText::new(label).size(13.0).color(TEXT))
                            .sense(Sense::click()),
                    );
                    if r.hovered() {
                        ui.painter().rect_filled(r.rect, 0.0, SELECTED_ROW);
                    }
                    if r.clicked() {
                        menu_action = if kind == NewMenu::HttpRequest {
                            Action::NewTab
                        } else {
                            Action::None
                        };
                        self.new_menu = None;
                    }
                }
            });
        self.new_menu_rect = response.map(|r| r.response.rect);
        self.handle_action(menu_action);
    }
}
