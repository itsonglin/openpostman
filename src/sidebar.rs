//! Left sidebar: filter box, History / Collections tabs, history list with hover
//! actions and the entry context menu, plus the Collections placeholder tree.

use crate::app::{Action, PostmanApp};
use crate::icons::{
    draw_disclosure_triangle, draw_ellipsis_icon, draw_grid_icon, draw_history_menu_icon,
    draw_plus_icon, draw_trash_icon,
};
use crate::models::{format_date_group, Method};
use crate::theme::*;
use crate::widgets::hline;
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Frame, Label, Layout, Pos2, Rect, RichText,
    Rounding, ScrollArea, Sense, Stroke, TextEdit, TextFormat, Ui, Vec2,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SidebarTab {
    History,
    Collections,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum HistoryTarget {
    Entry(usize),
    Date(String),
}

#[derive(Clone)]
pub(crate) struct HistoryMenuState {
    pub(crate) target: HistoryTarget,
    pub(crate) pos: Pos2,
    pub(crate) trigger_rect: Rect,
}

const HIST_ACTION_BTN: f32 = 22.0;
const HIST_ACTION_GAP: f32 = 2.0;
/// The hover action buttons float over the URL text instead of reserving
/// right-side space, so links get the full row width.
const HIST_ACTIONS_RIGHT_PAD: f32 = 8.0;
/// Small gap kept on the right so the text never touches the row edge.
const HIST_TEXT_RIGHT_PAD: f32 = 10.0;
/// Slightly gray background used for the sidebar header area (filter + tabs + Clear all strip).
const SIDEBAR_HEADER_BG: Color32 = Color32::from_rgb(250, 250, 250);
/// Bottom divider of the "Clear all" strip.
const SIDEBAR_STRIP_LINE: Color32 = Color32::from_rgb(232, 232, 232);
const CLEAR_ALL_STRIP_H: f32 = 40.0;
/// Height of the orange underline below the selected History/Collections tab.
const TAB_UNDERLINE_H: f32 = 3.0;

impl PostmanApp {
    pub(crate) fn draw_sidebar(&mut self, ui: &mut Ui, side_w: f32) -> Action {
        let mut action = Action::None;
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        // Tinted header band behind the filter input and tabs (the history list below stays white).
        // Layout matches Postman: 8px top gap + 30px filter + 40px tabs = 78px.
        let band_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(side_w, 78.0));
        ui.painter().rect_filled(band_rect, 0.0, SIDEBAR_HEADER_BG);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(10.0);
            // Magnifier icon (clicking it focuses the filter input).
            let icon_rect = Rect::from_min_size(
                Pos2::new(ui.cursor().left(), ui.cursor().top()),
                Vec2::new(20.0, 30.0),
            );
            let icon_resp = ui.interact(
                icon_rect,
                ui.id().with("sidebar_filter_icon"),
                Sense::click(),
            );
            let p = ui.painter();
            let c = Pos2::new(ui.cursor().left() + 8.0, ui.cursor().top() + 15.0);
            p.circle_stroke(c, 5.5, Stroke::new(1.4, MUTED));
            p.line_segment(
                [Pos2::new(c.x + 4.0, c.y + 4.0), Pos2::new(c.x + 8.0, c.y + 8.0)],
                Stroke::new(1.4, MUTED),
            );
            ui.add_space(20.0);
            let edit = ui.add_sized(
                [side_w - 40.0, 30.0],
                TextEdit::singleline(&mut self.filter)
                    .hint_text("Filter")
                    .font(ui_font())
                    .frame(true)
                    .vertical_align(Align::Center),
            );
            if icon_resp.clicked() {
                edit.request_focus();
            }
            if icon_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Text);
            }
        });

        // Sidebar tabs (sit directly below the filter input, like Postman).
        let tab_h = 40.0;
        let tab_w = side_w / 2.0;
        let tabs_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(side_w, tab_h));
        let mut active_tab_rect = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for (label, kind) in [("History", SidebarTab::History), ("Collections", SidebarTab::Collections)] {
                let r = ui.add_sized(
                    [tab_w, tab_h],
                    Label::new(
                        RichText::new(label)
                            .size(13.0)
                            .color(if self.sidebar == kind { TEXT } else { MUTED }),
                    )
                    .sense(Sense::click()),
                );
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    self.sidebar = kind;
                }
                if self.sidebar == kind {
                    active_tab_rect = Some(r.rect);
                }
            }
        });
        ui.painter().hline(
            tabs_rect.left()..=tabs_rect.right(),
            tabs_rect.bottom(),
            Stroke::new(1.0, SIDEBAR_STRIP_LINE),
        );
        // Selected-tab highlight bar: 3px tall, full half-width, sitting on the divider line.
        if let Some(r) = active_tab_rect {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(r.left(), tabs_rect.bottom() - TAB_UNDERLINE_H),
                    Pos2::new(r.right(), tabs_rect.bottom()),
                ),
                0.0,
                ORANGE,
            );
        }

        let content_h = ui.available_height();
        ui.allocate_ui_with_layout(
            Vec2::new(side_w, content_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                match self.sidebar {
                    SidebarTab::History => {
                        action = self.draw_history(ui, side_w);
                    }
                    SidebarTab::Collections => {
                        draw_collections(ui, side_w);
                    }
                }
            },
        );

        action
    }

    pub(crate) fn draw_history(&mut self, ui: &mut Ui, side_w: f32) -> Action {
        let mut action = Action::None;
        // "Clear all" strip: tinted background distinct from the white list below,
        // with the text vertically centered and aligned to the right edge.
        let strip_rect =
            ui.allocate_exact_size(Vec2::new(side_w, CLEAR_ALL_STRIP_H), Sense::hover()).0;
        ui.painter()
            .rect_filled(strip_rect, 0.0, SIDEBAR_HEADER_BG);
        ui.painter().hline(
            strip_rect.left()..=strip_rect.right(),
            strip_rect.bottom(),
            Stroke::new(1.0, SIDEBAR_STRIP_LINE),
        );
        let clear_galley = ui.painter().layout_no_wrap(
            "Clear all".to_string(),
            FontId::proportional(12.5),
            ORANGE,
        );
        let clear_size = clear_galley.size();
        let clear_pos = Pos2::new(
            strip_rect.right() - 16.0 - clear_size.x,
            strip_rect.center().y - clear_size.y / 2.0,
        );
        let clear_hit = Rect::from_min_max(
            Pos2::new(clear_pos.x - 8.0, strip_rect.center().y - 15.0),
            Pos2::new(strip_rect.right() - 8.0, strip_rect.center().y + 15.0),
        );
        let clear = ui.interact(clear_hit, ui.id().with("history_clear_all"), Sense::click());
        if clear.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().galley(clear_pos, clear_galley, ORANGE);
        if clear.clicked() {
            action = Action::RequestClearHistory;
        }

        // Trim so stray leading/trailing spaces never break matching.
        let filter = self.filter.trim().to_lowercase();
        let filtering = !filter.is_empty();
        let entries: Vec<(usize, Method, String, i64)> = self
            .history
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                filter.is_empty()
                    || e.request.url.to_lowercase().contains(&filter)
                    || e.request.method.as_str().to_lowercase().contains(&filter)
            })
            .map(|(idx, e)| (idx, e.request.method, e.request.url.clone(), e.timestamp))
            .collect();

        if entries.is_empty() {
            ui.add_space(28.0);
            let msg = if filtering {
                "No matching history"
            } else {
                "No history yet"
            };
            ui.allocate_ui_with_layout(
                Vec2::new(side_w, 20.0),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.label(RichText::new(msg).size(13.0).color(MUTED));
                },
            );
            return action;
        }

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                // Shrink the method column to the widest verb in the current list so the
                // longest label starts exactly at the date-title indent (30px) and short
                // verbs (GET/PUT) stay right-aligned with a minimal inset.
                let max_method_w = entries
                    .iter()
                    .map(|(_, m, _, _)| {
                        ui.painter()
                            .layout_no_wrap(
                                m.as_str().to_string(),
                                FontId::proportional(11.0),
                                Color32::WHITE,
                            )
                            .size()
                            .x
                    })
                    .fold(0.0f32, f32::max)
                    .max(24.0);
                let mut last_date = String::new();
                let mut first_in_group = true;
                // Iterate in descending order of timestamp (history is newest-first).
                for (idx, method, url, timestamp) in entries {
                    let date = format_date_group(timestamp);
                    if date != last_date {
                        last_date = date.clone();
                        first_in_group = true;
                        ui.add_space(6.0);
                        // While filtering, always show matching entries even if the
                        // date group was collapsed — otherwise search looks broken.
                        let collapsed = !filtering && self.collapsed_dates.contains(&date);
                        let row_h = 28.0;
                        let r = ui.allocate_response(Vec2::new(side_w, row_h), Sense::click());
                        let row_rect = r.rect;
                        let pointer_on_row = ui
                            .ctx()
                            .pointer_hover_pos()
                            .map_or(false, |p| row_rect.contains(p));
                        let menu_open = self
                            .history_menu
                            .as_ref()
                            .map_or(false, |m| m.target == HistoryTarget::Date(date.clone()));
                        // Paint hover background BEFORE the text so it never covers the label.
                        if pointer_on_row || menu_open {
                            ui.painter().rect_filled(row_rect, 0.0, LIGHT_FILL);
                        }
                        draw_disclosure_triangle(
                            ui.painter(),
                            Pos2::new(row_rect.left() + 14.0, row_rect.center().y),
                            collapsed,
                            MUTED,
                        );
                        ui.painter().text(
                            Pos2::new(row_rect.left() + 30.0, row_rect.center().y),
                            Align2::LEFT_CENTER,
                            date.as_str(),
                            FontId::proportional(12.5),
                            TEXT,
                        );
                        let over_actions = if pointer_on_row || menu_open {
                            match history_action_buttons(
                                ui,
                                row_rect,
                                ui.id().with(("hist_date_actions", date.as_str())),
                            ) {
                                Some(1) => {
                                    action = Action::RequestDeleteHistoryDate(date.clone());
                                    true
                                }
                                Some(2) => {
                                    toggle_history_menu(
                                        &mut self.history_menu,
                                        HistoryTarget::Date(date.clone()),
                                        ui.ctx(),
                                        row_rect,
                                        menu_open,
                                    );
                                    true
                                }
                                Some(_) => true,
                                None => false,
                            }
                        } else {
                            false
                        };
                        if r.clicked() && !over_actions {
                            if collapsed {
                                self.collapsed_dates.remove(&date);
                            } else {
                                self.collapsed_dates.insert(date.clone());
                            }
                        }
                    }
                    if !filtering && self.collapsed_dates.contains(&date) {
                        continue;
                    }
                    if first_in_group {
                        ui.add_space(2.0);
                        first_in_group = false;
                    }

                    // Fixed method column (right-aligned) + fixed URL start, so links line up
                    // for every verb (GET / POST / PUT / DELETE), like Postman.
                    let method_left = 30.0;
                    let method_col_w = max_method_w;
                    let method_gap = 8.0;
                    let url_offset = method_left + method_col_w + method_gap;

                    // Build the URL galley first so long URLs can wrap to two lines and the
                    // row height (and its hover/click rect) always matches the text.
                    let text_w = (side_w - url_offset - HIST_TEXT_RIGHT_PAD).max(30.0);
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = text_w;
                    job.wrap.max_rows = 2;
                    job.wrap.break_anywhere = true;
                    job.append(
                        &url,
                        0.0,
                        TextFormat::simple(FontId::proportional(11.5), TEXT),
                    );
                    let galley = ui.painter().layout_job(job);
                    let text_h = galley.size().y;
                    let row_h = (text_h + 14.0).max(34.0);
                    let r = ui.allocate_response(Vec2::new(side_w, row_h), Sense::click());
                    let row_rect = r.rect;
                    let pointer_on_row = ui
                        .ctx()
                        .pointer_hover_pos()
                        .map_or(false, |p| row_rect.contains(p));
                    let menu_open = self
                        .history_menu
                        .as_ref()
                        .map_or(false, |m| m.target == HistoryTarget::Entry(idx));
                    if pointer_on_row || menu_open {
                        ui.painter().rect_filled(row_rect, 0.0, LIGHT_FILL);
                    }
                    let text_pos = Pos2::new(
                        row_rect.left() + url_offset,
                        row_rect.center().y - text_h / 2.0,
                    );
                    ui.painter().galley(text_pos, galley, TEXT);
                    // Method label, right-aligned inside its column on the first text line.
                    let method_galley = ui.painter().layout_no_wrap(
                        method.as_str().to_string(),
                        FontId::proportional(11.0),
                        method.color(),
                    );
                    let mw = method_galley.size().x;
                    let mh = method_galley.size().y;
                    let method_pos = Pos2::new(
                        row_rect.left() + method_left + method_col_w - mw,
                        text_pos.y + (16.0 - mh) / 2.0,
                    );
                    ui.painter().galley(method_pos, method_galley, method.color());
                    let over_actions = if pointer_on_row || menu_open {
                        match history_action_buttons(
                            ui,
                            row_rect,
                            ui.id().with(("hist_row_actions", idx)),
                        ) {
                            Some(1) => {
                                action = Action::DeleteHistory(idx);
                                true
                            }
                            Some(2) => {
                                toggle_history_menu(
                                    &mut self.history_menu,
                                    HistoryTarget::Entry(idx),
                                    ui.ctx(),
                                    row_rect,
                                    menu_open,
                                );
                                true
                            }
                            Some(_) => true,
                            None => false,
                        }
                    } else {
                        false
                    };
                    if r.clicked() && !over_actions {
                        action = Action::LoadHistory(idx);
                    }
                }
            });
        action
    }
}

fn draw_collections(ui: &mut Ui, side_w: f32) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.horizontal(|ui| {
                ui.add_space(side_w - 36.0);
                draw_grid_icon(ui.painter(), Pos2::new(ui.cursor().left() + 6.0, ui.cursor().top() + 14.0), TEXT);
                ui.add_space(20.0);
                ui.add(Label::new(RichText::new("+").size(14.0).color(TEXT)));
            });
            hline(ui, ui.cursor().top() + 2.0);
            ui.add_space(8.0);

            // Collections are not implemented in v1 — keep the list empty for now.
        });
}

fn history_action_rects(row_rect: Rect) -> [Rect; 3] {
    let h = HIST_ACTION_BTN;
    let y0 = row_rect.center().y - h / 2.0;
    let right = row_rect.right() - HIST_ACTIONS_RIGHT_PAD;
    let mut rects = [Rect::NOTHING; 3];
    for (i, slot) in rects.iter_mut().enumerate() {
        let x1 = right - (2 - i) as f32 * (HIST_ACTION_BTN + HIST_ACTION_GAP);
        *slot = Rect::from_min_size(
            Pos2::new(x1 - HIST_ACTION_BTN, y0),
            Vec2::new(HIST_ACTION_BTN, h),
        );
    }
    rects
}

/// Draws the plus / trash / ... buttons floating over `row_rect` and returns which one was clicked.
fn history_action_buttons(ui: &mut Ui, row_rect: Rect, base_id: egui::Id) -> Option<usize> {
    let rects = history_action_rects(row_rect);
    // Opaque pill behind the whole button group so URL text underneath stays
    // hidden while the actions are visible on hover.
    let group = rects[0].union(rects[2]).expand2(Vec2::new(3.0, 3.0));
    ui.painter().rect_filled(group, Rounding::same(4.0), LIGHT_FILL);
    let mut clicked = None;
    for (i, rect) in rects.into_iter().enumerate() {
        let r = ui.interact(rect, base_id.with(i + 1), Sense::click());
        if r.hovered() {
            ui.painter()
                .rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(224, 224, 224));
        }
        let c = rect.center();
        let color = Color32::from_rgb(94, 94, 94);
        match i {
            0 => draw_plus_icon(ui.painter(), c, color),
            1 => draw_trash_icon(ui.painter(), c, color),
            _ => draw_ellipsis_icon(ui.painter(), c, color),
        }
        if r.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

fn toggle_history_menu(
    menu: &mut Option<HistoryMenuState>,
    target: HistoryTarget,
    ctx: &egui::Context,
    row_rect: Rect,
    currently_open: bool,
) {
    if currently_open {
        *menu = None;
    } else {
        let trigger = history_action_rects(row_rect)[2];
        let pos = history_menu_pos(ctx, row_rect);
        *menu = Some(HistoryMenuState {
            target,
            pos,
            trigger_rect: trigger,
        });
    }
}

fn history_menu_pos(ctx: &egui::Context, row_rect: Rect) -> Pos2 {
    let menu_w = 176.0;
    let menu_h = 5.0 * 30.0 + 8.0;
    let screen = ctx.screen_rect();
    let max_x = (screen.right() - menu_w - 4.0).max(screen.left() + 4.0);
    let x = (row_rect.right() - menu_w - 4.0).clamp(screen.left() + 4.0, max_x);
    let mut y = row_rect.bottom() + 2.0;
    if y + menu_h > screen.bottom() - 4.0 {
        y = (row_rect.top() - menu_h - 2.0).max(screen.top() + 4.0);
    }
    Pos2::new(x, y)
}

impl PostmanApp {
    /// Renders the history entry/date context menu (opened from the "..." button).
    pub(crate) fn draw_history_context_menu(&mut self, ctx: &egui::Context) {
        if self.confirm_delete.is_some() {
            self.history_menu_rect = None;
            return;
        }
        let clicked_outside = ctx.input(|i| {
            if !i.pointer.primary_clicked() {
                return false;
            }
            let Some(menu) = &self.history_menu else {
                return false;
            };
            let Some(pointer) = i.pointer.interact_pos() else {
                return false;
            };
            let in_menu = self
                .history_menu_rect
                .map(|r| r.contains(pointer))
                .unwrap_or(false);
            let in_trigger = menu.trigger_rect.contains(pointer);
            !in_menu && !in_trigger
        });
        if clicked_outside {
            self.close_history_menu();
        }
        let Some(state) = self.history_menu.clone() else {
            self.history_menu_rect = None;
            return;
        };
        let mut menu_action = Action::None;
        let mut close = false;
        let response = egui::Window::new("history_item_menu")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .frame(
                Frame::none()
                    .fill(WHITE)
                    .stroke(Stroke::new(1.0, BORDER_STRONG))
                    .rounding(Rounding::same(2.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 2.0),
                        blur: 10.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(40),
                    }),
            )
            .fixed_pos(state.pos)
            .show(ctx, |ui| {
                ui.set_width(176.0);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.add_space(4.0);
                let items: [(&str, usize); 5] = [
                    ("Save Request", 0),
                    ("Monitor Request", 1),
                    ("Document Request", 2),
                    ("Mock Request", 3),
                    ("Delete", 4),
                ];
                for (label, icon) in items {
                    let (rect, r) =
                        ui.allocate_exact_size(Vec2::new(176.0, 30.0), Sense::click());
                    if r.hovered() {
                        ui.painter().rect_filled(rect, 0.0, LIGHT_FILL);
                    }
                    draw_history_menu_icon(
                        ui.painter(),
                        Pos2::new(rect.left() + 20.0, rect.center().y),
                        icon,
                        Color32::from_rgb(90, 90, 90),
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 40.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(13.0),
                        TEXT,
                    );
                    if r.clicked() && icon == 4 {
                        menu_action = match &state.target {
                            HistoryTarget::Entry(index) => Action::DeleteHistory(*index),
                            HistoryTarget::Date(date) => {
                                Action::RequestDeleteHistoryDate(date.clone())
                            }
                        };
                        close = true;
                    }
                    // Other actions are intentionally not implemented yet.
                }
                ui.add_space(4.0);
            });
        self.history_menu_rect = response.map(|r| r.response.rect);
        if close {
            self.close_history_menu();
        }
        self.handle_action(menu_action);
    }
}
