//! Application entry point: window state, global actions, main layout and event loop.
//!
//! Feature areas live in sibling modules:
//! - [`crate::sidebar`]: left sidebar (history, collections, history menus)
//! - [`crate::request`]: request tabs and request editor (authorization/headers/body)
//! - [`crate::response`]: response viewer
//! - [`crate::topbar`]: menu bar, main toolbar, "New" menu
//! - [`crate::dialog`]: modal confirmation dialog
//! - [`crate::widgets`] / [`crate::icons`]: shared widgets and vector icons

use crate::http_client::{execute, HttpOutcome};
use crate::models::{format_date_group, load_history, save_history, HistoryEntry};
use crate::request::{
    draw_request_bar, draw_request_section, RequestTab,
};
use crate::response::ResponseSection;
use crate::sidebar::{HistoryMenuState, SidebarTab};
use crate::theme::*;
use crate::topbar::{draw_menu_bar, draw_top_toolbar};
use crate::widgets::vline_strong;
use eframe::egui::{self, Align, CursorIcon, Frame, Layout, Pos2, Rect, Sense, Vec2};
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NewMenu {
    HttpRequest,
    Collection,
    Environment,
    Documentation,
}

/// Global UI actions produced by individual feature areas and handled centrally.
pub(crate) enum Action {
    None,
    Send,
    NewTab,
    CloseTab(usize),
    SelectTab(usize),
    LoadHistory(usize),
    RequestClearHistory,
    ClearHistory,
    DeleteHistory(usize),
    RequestDeleteHistoryDate(String),
    DeleteHistoryDate(String),
}

/// Target of the "DELETE HISTORY" confirmation dialog.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ConfirmDelete {
    Date(String),
    AllHistory,
}

pub struct PostmanApp {
    pub(crate) tabs: Vec<RequestTab>,
    pub(crate) active_tab: usize,
    next_id: u64,
    pub(crate) sidebar: SidebarTab,
    pub(crate) history: Vec<HistoryEntry>,
    pub(crate) filter: String,
    tx: Sender<HttpOutcome>,
    rx: Receiver<HttpOutcome>,
    pub(crate) new_menu: Option<(Pos2, NewMenu)>,
    pub(crate) new_menu_rect: Option<Rect>,
    pub(crate) new_btn_rect: Option<Rect>,
    pub(crate) collapsed_dates: HashSet<String>,
    sidebar_width: f32,
    sidebar_dragging: bool,
    sidebar_visible: bool,
    pub(crate) history_menu: Option<HistoryMenuState>,
    pub(crate) history_menu_rect: Option<Rect>,
    pub(crate)     confirm_delete: Option<ConfirmDelete>,
    centered: bool,
}

impl PostmanApp {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        let tabs = vec![RequestTab::new(1)];
        Self {
            tabs,
            active_tab: 0,
            next_id: 2,
            sidebar: SidebarTab::History,
            history: load_history(),
            filter: String::new(),
            tx,
            rx,
            new_menu: None,
            new_menu_rect: None,
            new_btn_rect: None,
            collapsed_dates: HashSet::new(),
            sidebar_width: 320.0,
            sidebar_dragging: false,
            sidebar_visible: true,
            history_menu: None,
            history_menu_rect: None,
            confirm_delete: None,
            centered: false,
        }
    }

    fn open_new_tab(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(RequestTab::new(id));
        self.active_tab = self.tabs.len() - 1;
    }

    fn open_from_history(&mut self, index: usize) {
        let Some(entry) = self.history.get(index).cloned() else {
            return;
        };
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(RequestTab::from_history(id, &entry));
        self.active_tab = self.tabs.len() - 1;
    }

    pub(crate) fn close_history_menu(&mut self) {
        self.history_menu = None;
        self.history_menu_rect = None;
    }

    fn send_active(&mut self) {
        let tab = &mut self.tabs[self.active_tab];
        if tab.sending {
            return;
        }
        // Empty URL: do nothing (no request, no history entry).
        if tab.url.trim().is_empty() {
            return;
        }
        let snapshot = tab.snapshot();
        let tab_id = tab.id;
        tab.sending = true;
        tab.response_error = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let outcome = execute(&snapshot, tab_id);
            let _ = tx.send(outcome);
        });
    }

    fn drain_results(&mut self) {
        while let Ok(outcome) = self.rx.try_recv() {
            let mut entry = HistoryEntry {
                id: self.next_id,
                timestamp: outcome.timestamp,
                request: outcome.snapshot,
                response: outcome.response.clone(),
                error: outcome.error.clone(),
            };
            self.next_id += 1;
            for tab in &mut self.tabs {
                if tab.id == outcome.tab_id {
                    tab.sending = false;
                    tab.response = outcome.response;
                    tab.response_error = outcome.error;
                    tab.response_section = ResponseSection::Body;
                    entry.id = tab.id;
                    break;
                }
            }
            self.history.insert(0, entry);
            save_history(&self.history);
        }
    }

    pub(crate) fn handle_action(&mut self, action: Action) {
        match action {
            Action::None => {}
            Action::Send => self.send_active(),
            Action::NewTab => self.open_new_tab(),
            Action::CloseTab(index) => {
                if self.tabs.len() <= 1 {
                    let id = self.next_id;
                    self.next_id += 1;
                    self.tabs = vec![RequestTab::new(id)];
                    self.active_tab = 0;
                } else {
                    self.tabs.remove(index);
                    if self.active_tab >= self.tabs.len() {
                        self.active_tab = self.tabs.len() - 1;
                    } else if index < self.active_tab {
                        self.active_tab -= 1;
                    }
                }
            }
            Action::SelectTab(index) => self.active_tab = index.min(self.tabs.len() - 1),
            Action::LoadHistory(index) => self.open_from_history(index),
            Action::RequestClearHistory => {
                // Clearing the whole history requires explicit confirmation.
                self.close_history_menu();
                self.new_menu = None;
                self.confirm_delete = Some(ConfirmDelete::AllHistory);
            }
            Action::ClearHistory => {
                self.history.clear();
                save_history(&self.history);
                self.close_history_menu();
                self.confirm_delete = None;
            }
            Action::DeleteHistory(index) => {
                if index < self.history.len() {
                    self.history.remove(index);
                    save_history(&self.history);
                }
                self.close_history_menu();
            }
            Action::RequestDeleteHistoryDate(date) => {
                // Deleting a whole date group requires explicit confirmation.
                self.close_history_menu();
                self.new_menu = None;
                self.confirm_delete = Some(ConfirmDelete::Date(date));
            }
            Action::DeleteHistoryDate(date) => {
                let before = self.history.len();
                self.history
                    .retain(|e| format_date_group(e.timestamp) != date);
                if self.history.len() != before {
                    save_history(&self.history);
                }
                self.close_history_menu();
                self.confirm_delete = None;
            }
        }
    }

    /// Right workspace: request tabs, request bar/editor, splitter and response viewer.
    fn draw_workspace(&mut self, ui: &mut egui::Ui) -> Action {
        let mut action = Action::None;
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        action = self.draw_tab_strip(ui);
        let tab = &mut self.tabs[self.active_tab];
        let bar_action = draw_request_bar(ui, tab);
        if matches!(action, Action::None) {
            action = bar_action;
        }
        let rest_h = ui.available_height();
        // Content-driven sections hug their content by default so the response
        // pane sits right below the request content (no dead space), until the
        // user drags the divider.
        // Bulk-edit text areas fill the pane with their own split height, so
        // auto-fit only applies to the key/value grids of Params and Headers.
        let auto_fit = match tab.section {
            crate::request::RequestSection::Params => !tab.params_bulk,
            crate::request::RequestSection::Headers => !tab.headers_bulk,
            crate::request::RequestSection::Authorization => true,
            _ => false,
        };
        // Content-driven sections hug their content by default; that content
        // height is also the top limit for the response pane (the divider
        // stops there and cannot be dragged any higher). Other sections use
        // the fixed minimum height.
        let min_h = crate::request::MIN_REQ_H;
        // Key/value grids (Params, Headers) show at most 4 rows: beyond that
        // the request pane stops growing and a thin vertical scrollbar appears
        // inside it (the user explicitly requested this compact default).
        let content_cap = if auto_fit
            && matches!(
                tab.section,
                crate::request::RequestSection::Params
                    | crate::request::RequestSection::Headers
            )
        {
            let line_h =
                ui.fonts(|f| f.row_height(&egui::FontId::proportional(11.5)));
            10.0 + line_h + 6.0 + 30.0 + 30.0 * 4.0
        } else {
            f32::INFINITY
        };
        let fit_h = if auto_fit && tab.req_content_h > 0.0 {
            // 42px section-tab row + measured content + 2px safety margin.
            (crate::request::SECTION_TAB_ROW_H + tab.req_content_h.min(content_cap) + 2.0)
                .clamp(min_h, (rest_h - 170.0).max(min_h))
        } else {
            min_h
        };
        let req_h = if auto_fit && !tab.split_manual && tab.req_content_h > 0.0 {
            fit_h
        } else {
            // Raw body gets a taller default request pane so the code editor
            // is usable out of the box (the divider remains freely draggable).
            let default_split = if !tab.split_manual
                && tab.section == crate::request::RequestSection::Body
                && tab.body_type == crate::models::BodyType::Raw
            {
                0.55
            } else {
                tab.split
            };
            (rest_h * default_split).clamp(fit_h, (rest_h - 170.0).max(fit_h))
        };
        let editor_w = ui.available_width();
        let editor_rect =
            Rect::from_min_size(ui.cursor().min, Vec2::new(editor_w, req_h));
        let mut editor_action = Action::None;
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(editor_rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                editor_action = draw_request_section(ui, tab);
            },
        );
        // Reserve the request editor's full height in the parent layout: the
        // scope above only reports the height its content used, so shrink-
        // wrapping tabs (Params/Headers tables) would otherwise pull the
        // shared request/response divider up and make it undraggable.
        ui.advance_cursor_after_rect(editor_rect);
        if matches!(action, Action::None) {
            action = editor_action;
        }

        // Resizable divider + response viewer (see `response_pane`).
        let tab = &mut self.tabs[self.active_tab];
        crate::response_pane::draw_response_pane(ui, tab, rest_h, req_h, fit_h);
        action
    }
}

impl eframe::App for PostmanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.centered {
            if let Some(cmd) = egui::ViewportCommand::center_on_screen(ctx) {
                ctx.send_viewport_cmd(cmd);
                self.centered = true;
            } else {
                // Viewport geometry is not available yet; try again next frame.
                ctx.request_repaint();
            }
        }
        self.drain_results();
        if self.tabs.iter().any(|t| t.sending) {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        let modal_open = self.confirm_delete.is_some();

        // Keyboard shortcuts: Ctrl+Enter to send, Ctrl+T for new tab.
        // While the confirmation dialog is open, the background UI is blocked.
        if !modal_open {
            let mut shortcut = Action::None;
            ctx.input(|i| {
                let ctrl = i.modifiers.ctrl || i.modifiers.command;
                if ctrl && i.key_pressed(egui::Key::Enter) {
                    shortcut = Action::Send;
                } else if ctrl && i.key_pressed(egui::Key::T) {
                    shortcut = Action::NewTab;
                }
            });
            self.handle_action(shortcut);
        }

        let mut action = Action::None;
        egui::CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                ui.painter().rect_filled(ui.max_rect(), 0.0, WHITE);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                draw_menu_bar(ui);
                action = draw_top_toolbar(ui, self);
                let main_h = ui.available_height() - crate::statusbar::STATUS_BAR_H;
                let total_w = ui.available_width();
                let min_side_w = total_w / 8.0;
                let max_side_w = total_w / 3.0;
                let side_w = self.sidebar_width.clamp(min_side_w, max_side_w);
                let divider_w = 8.0;
                let sidebar_inner_w = (side_w - divider_w / 2.0).max(0.0);
                let top_y = ui.cursor().min.y;
                let mut sidebar_action = Action::None;
                let mut workspace_action = Action::None;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if self.sidebar_visible {
                        ui.allocate_ui_with_layout(
                            Vec2::new(sidebar_inner_w, main_h),
                            Layout::top_down(Align::Min),
                            |ui| {
                                sidebar_action = self.draw_sidebar(ui, sidebar_inner_w);
                            },
                        );
                        let divider_rect = Rect::from_min_size(
                            Pos2::new(ui.cursor().left(), top_y),
                            Vec2::new(divider_w, main_h),
                        );
                        let divider = ui.interact(
                            divider_rect,
                            ui.id().with("sidebar_resizer"),
                            Sense::drag(),
                        );
                        if divider.drag_started() {
                            self.sidebar_dragging = true;
                        }
                        if divider.drag_stopped() {
                            self.sidebar_dragging = false;
                        }
                        if divider.hovered() || self.sidebar_dragging {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                        }
                        if self.sidebar_dragging {
                            let dx = ui.ctx().input(|i| i.pointer.delta().x);
                            let new_w = (side_w + dx).clamp(min_side_w, max_side_w);
                            self.sidebar_width = new_w;
                        }
                        let x = divider.rect.center().x;
                        vline_strong(ui, x);
                        ui.allocate_space(divider_rect.size());
                    } else {
                        // Keep the row at full height so the status bar stays pinned
                        // to the very bottom of the window.
                        ui.allocate_space(Vec2::new(0.0, main_h));
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(ui.available_width(), main_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            workspace_action = self.draw_workspace(ui);
                        },
                    );
                });
                if matches!(action, Action::None) {
                    action = sidebar_action;
                }
                if matches!(action, Action::None) {
                    action = workspace_action;
                }
                if crate::statusbar::draw_status_bar(ui, self.sidebar_visible) {
                    self.sidebar_visible = !self.sidebar_visible;
                }
            });

        if modal_open {
            action = Action::None;
        }
        self.handle_action(action);

        // Overlays drawn on top of the main UI.
        self.draw_new_menu(ctx);
        self.draw_history_context_menu(ctx);
        self.draw_confirm_dialog(ctx);
    }
}
