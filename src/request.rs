//! Request editing: request tabs, method/URL bar, authorization, headers and body sections.

use crate::app::{Action, PostmanApp};
use crate::icons::{draw_chevron_down, draw_dropdown_triangle, draw_eye_icon, draw_gear_icon};
use crate::models::{
    BodyType, HistoryEntry, KeyValueRow, Method, RawType, RequestSnapshot, ResponseData,
};
use crate::response::{ResponseFormat, ResponseSection, ResponseView};
use crate::theme::*;
use crate::widgets::{
    draw_code_editor, draw_key_value_table, draw_placeholder_editor, draw_section_tab, hline,
    vline,
};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Label, Layout, Pos2, Rect, RichText, Rounding, ScrollArea,
    Sense, Stroke, TextEdit, TextFormat, TextWrapMode, Ui, Vec2,
};
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

/// Characters kept verbatim inside query keys/values; everything else is
/// percent-encoded when the URL is composed from the Params table.
const QUERY_ESCAPE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RequestSection {
    Params,
    Authorization,
    Headers,
    Body,
    PreRequestScript,
    Tests,
}

pub(crate) struct RequestTab {
    pub(crate) id: u64,
    pub(crate) method: Method,
    pub(crate) url: String,
    pub(crate) dirty: bool,
    pub(crate) section: RequestSection,
    pub(crate) params: Vec<KeyValueRow>,
    /// Whether the Params section is showing the bulk text editor instead of
    /// the key/value grid.
    pub(crate) params_bulk: bool,
    /// Raw contents of the bulk editor (`key:value` lines, `//` disables).
    pub(crate) params_bulk_text: String,
    pub(crate) headers: Vec<KeyValueRow>,
    pub(crate) body_type: BodyType,
    pub(crate) raw_type: RawType,
    pub(crate) raw_body: String,
    pub(crate) form_rows: Vec<KeyValueRow>,
    pub(crate) urlencoded_rows: Vec<KeyValueRow>,
    pub(crate) response: Option<ResponseData>,
    pub(crate) response_error: Option<String>,
    pub(crate) response_section: ResponseSection,
    pub(crate) response_view: ResponseView,
    pub(crate) response_format: ResponseFormat,
    /// Whether Pretty view soft-wraps long lines (Wrap Line toggle).
    pub(crate) response_wrap: bool,
    pub(crate) split: f32,
    pub(crate) sending: bool,
}

impl RequestTab {
    pub(crate) fn new(id: u64) -> Self {
        Self {
            id,
            method: Method::GET,
            url: String::new(),
            dirty: false,
            section: RequestSection::Params,
            params: vec![KeyValueRow {
                enabled: true,
                ..Default::default()
            }],
            params_bulk: false,
            params_bulk_text: String::new(),
            headers: vec![KeyValueRow::empty()],
            body_type: BodyType::None,
            raw_type: RawType::Json,
            raw_body: String::new(),
            form_rows: vec![KeyValueRow::empty()],
            urlencoded_rows: vec![KeyValueRow::empty()],
            response: None,
            response_error: None,
            response_section: ResponseSection::Body,
            response_view: ResponseView::Pretty,
            response_format: ResponseFormat::Auto,
            response_wrap: true,
            split: 0.22,
            sending: false,
        }
    }

    pub(crate) fn from_history(id: u64, entry: &HistoryEntry) -> Self {
        let mut tab = Self::new(id);
        tab.method = entry.request.method;
        tab.url = entry.request.url.clone();
        tab.params = if entry.request.params.is_empty() {
            vec![KeyValueRow {
                enabled: true,
                ..Default::default()
            }]
        } else {
            entry.request.params.clone()
        };
        tab.headers = if entry.request.headers.is_empty() {
            vec![KeyValueRow::empty()]
        } else {
            entry.request.headers.clone()
        };
        tab.body_type = entry.request.body_type;
        tab.raw_type = entry.request.raw_type;
        tab.raw_body = entry.request.raw_body.clone();
        tab.form_rows = if entry.request.form_rows.is_empty() {
            vec![KeyValueRow::empty()]
        } else {
            entry.request.form_rows.clone()
        };
        tab.urlencoded_rows = if entry.request.urlencoded_rows.is_empty() {
            vec![KeyValueRow::empty()]
        } else {
            entry.request.urlencoded_rows.clone()
        };
        tab.response = entry.response.clone();
        tab.response_error = entry.error.clone();
        tab.section = if tab.body_type != BodyType::None {
            RequestSection::Body
        } else {
            RequestSection::Params
        };
        tab.dirty = false;
        tab
    }

    pub(crate) fn snapshot(&self) -> RequestSnapshot {
        RequestSnapshot {
            method: self.method,
            url: self.url.clone(),
            params: self.params.clone(),
            headers: self.headers.clone(),
            body_type: self.body_type,
            raw_type: self.raw_type,
            raw_body: self.raw_body.clone(),
            form_rows: self.form_rows.clone(),
            urlencoded_rows: self.urlencoded_rows.clone(),
        }
    }

    pub(crate) fn tab_title(&self) -> String {
        let title = self.url.trim();
        if title.is_empty() {
            "Untitled Request".to_string()
        } else {
            title.to_string()
        }
    }

    pub(crate) fn enabled_header_count(&self) -> usize {
        self.headers
            .iter()
            .filter(|h| h.enabled && !h.key.trim().is_empty())
            .count()
    }

    pub(crate) fn has_body_content(&self) -> bool {
        match self.body_type {
            BodyType::None | BodyType::Binary => false,
            BodyType::Raw => !self.raw_body.trim().is_empty(),
            BodyType::FormData => self.form_rows.iter().any(|r| !r.key.trim().is_empty()),
            BodyType::UrlEncoded => self
                .urlencoded_rows
                .iter()
                .any(|r| !r.key.trim().is_empty()),
        }
    }

    /// Number of enabled, non-empty query params (drives the green dot on the
    /// Params tab).
    pub(crate) fn enabled_param_count(&self) -> usize {
        self.params
            .iter()
            .filter(|r| r.enabled && !r.key.trim().is_empty())
            .count()
    }

    /// Builds `k=v&...` from the enabled, non-empty rows of the Params table.
    pub(crate) fn params_query(&self) -> String {
        let mut query = String::new();
        for row in &self.params {
            if !row.enabled || row.key.trim().is_empty() {
                continue;
            }
            if !query.is_empty() {
                query.push('&');
            }
            query.push_str(&utf8_percent_encode(&row.key, QUERY_ESCAPE).to_string());
            query.push('=');
            query.push_str(&utf8_percent_encode(&row.value, QUERY_ESCAPE).to_string());
        }
        query
    }

    /// Rewrites the URL query string from the Params table, keeping the base
    /// part of the URL untouched.
    pub(crate) fn rebuild_url_from_params(&mut self) {
        let base = self.url.split('?').next().unwrap_or("").to_string();
        let query = self.params_query();
        self.url = if query.is_empty() {
            base
        } else {
            format!("{base}?{query}")
        };
        self.dirty = true;
    }

    /// Syncs the Params table from the query string of a manually edited URL.
    pub(crate) fn sync_params_from_url(&mut self) {
        let query = self.url.split_once('?').map(|(_, q)| q).unwrap_or("");
        let mut rows: Vec<KeyValueRow> = Vec::new();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (raw_key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = percent_decode_str(raw_key).decode_utf8_lossy().into_owned();
            let value = percent_decode_str(raw_value).decode_utf8_lossy().into_owned();
            rows.push(KeyValueRow {
                enabled: true,
                key,
                value,
                description: String::new(),
            });
        }
        // Always keep one trailing empty row ready for the next pair.
        rows.push(KeyValueRow {
            enabled: true,
            ..Default::default()
        });
        self.params = rows;
    }
}

impl PostmanApp {
    pub(crate) fn draw_tab_strip(&mut self, ui: &mut Ui) -> Action {
        let mut action = Action::None;
        let h = 46.0;
        let bar_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), h));
        ui.painter().rect_filled(bar_rect, 0.0, WHITE);
        ui.painter()
            .hline(bar_rect.left()..=bar_rect.right(), bar_rect.bottom(), Stroke::new(1.0, BORDER));

        let right_w = 298.0;
        let tabs_area_w = (bar_rect.width() - right_w - 60.0).max(100.0);
        let mut open_tab: Option<usize> = None;
        let mut close_tab: Option<usize> = None;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.allocate_ui_with_layout(
            Vec2::new(tabs_area_w, h),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ScrollArea::horizontal()
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for (idx, tab) in self.tabs.iter().enumerate() {
                            let is_active = idx == self.active_tab;
                            let w = 180.0;
                            let title = tab.tab_title();
                            let truncated: String = title.chars().take(24).collect();
                            let suffix = if title.chars().count() > 24 { "…" } else { "" };
                            let tr = ui.allocate_response(Vec2::new(w, h), Sense::click());
                            ui.painter().rect_filled(
                                tr.rect,
                                0.0,
                                if is_active { WHITE } else { Color32::from_rgb(242, 242, 242) },
                            );
                            vline(ui, tr.rect.right());
                            if is_active {
                                ui.painter().rect_filled(
                                    Rect::from_min_max(
                                        Pos2::new(tr.rect.left(), tr.rect.bottom() - 2.0),
                                        Pos2::new(tr.rect.right(), tr.rect.bottom()),
                                    ),
                                    0.0,
                                    ORANGE,
                                );
                            } else if tr.hovered() {
                                ui.painter().rect_filled(tr.rect, 0.0, LIGHT_FILL_HOVER);
                            }
                            ui.painter().text(
                                Pos2::new(tr.rect.left() + 10.0, tr.rect.center().y),
                                Align2::LEFT_CENTER,
                                format!("{}{}", truncated, suffix),
                                FontId::proportional(11.5),
                                TEXT,
                            );
                            if tr.clicked() {
                                open_tab = Some(idx);
                            }
                            // Dirty dot or close button
                            let dot_x = tr.rect.right() - 14.0;
                            if tab.dirty {
                                ui.painter().circle_filled(
                                    Pos2::new(dot_x, tr.rect.center().y),
                                    4.0,
                                    ORANGE,
                                );
                            } else if is_active || tr.hovered() {
                                let close_r = Rect::from_min_size(
                                    Pos2::new(dot_x - 7.0, tr.rect.center().y - 8.0),
                                    Vec2::new(14.0, 16.0),
                                );
                                let close_resp = ui.interact(
                                    close_r,
                                    egui::Id::new(("tab_close", tab.id)),
                                    Sense::click(),
                                );
                                ui.painter().text(
                                    Pos2::new(dot_x, tr.rect.center().y),
                                    Align2::CENTER_CENTER,
                                    "×",
                                    FontId::proportional(13.0),
                                    MUTED,
                                );
                                if close_resp.clicked() {
                                    close_tab = Some(idx);
                                }
                            }
                        }
                        let plus = ui.add_sized(
                            [34.0, h],
                            Label::new(RichText::new("+").size(16.0).color(MUTED))
                                .sense(Sense::click()),
                        );
                        if plus.clicked() {
                            action = Action::NewTab;
                        }
                        ui.add_sized(
                            [30.0, h],
                            Label::new(RichText::new("...").size(13.0).color(MUTED)),
                        );
                    });
            },
        );

        // Right-side environment controls: dropdown, visibility toggle, settings.
        // Push the group flush against the right edge of the tab strip.
        let controls_w = 298.0;
        let spacer = (bar_rect.right() - ui.cursor().left() - controls_w).max(0.0);
        if spacer > 0.0 {
            ui.add_space(spacer);
        }
        ui.allocate_ui_with_layout(
            Vec2::new(right_w, h),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
                ui.add_space(8.0);
                let gear = ui.add_sized(
                    [30.0, 30.0],
                    egui::Button::new("")
                        .fill(CONTROL_FILL)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(4.0)),
                );
                draw_gear_icon(ui.painter(), gear.rect.center(), ICON_GRAY, CONTROL_FILL);
                let eye = ui.add_sized(
                    [30.0, 30.0],
                    egui::Button::new("")
                        .fill(CONTROL_FILL)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(4.0)),
                );
                draw_eye_icon(ui.painter(), eye.rect.center(), ICON_GRAY);
                let env = ui.add_sized(
                    [210.0, 30.0],
                    egui::Button::new("")
                        .fill(CONTROL_FILL)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(4.0)),
                );
                ui.painter().text(
                    Pos2::new(env.rect.left() + 13.0, env.rect.center().y),
                    Align2::LEFT_CENTER,
                    "No Environment",
                    FontId::proportional(12.5),
                    Color32::from_rgb(85, 85, 85),
                );
                draw_dropdown_triangle(
                    ui.painter(),
                    Pos2::new(env.rect.right() - 17.0, env.rect.center().y),
                    ICON_GRAY,
                );
            },
        );
        });

        if let Some(idx) = close_tab {
            action = Action::CloseTab(idx);
        } else if let Some(idx) = open_tab {
            action = Action::SelectTab(idx);
        }
        action
    }
}

// Request-bar palette sampled from the reference design.
const REQ_BAR_BG: Color32 = Color32::from_rgb(250, 250, 250);
const FIELD_FILL: Color32 = Color32::from_rgb(236, 236, 236);
const FIELD_FILL_HOVER: Color32 = Color32::from_rgb(226, 226, 226);
const FIELD_BORDER: Color32 = Color32::from_rgb(212, 212, 212);
const FIELD_TEXT: Color32 = Color32::from_rgb(80, 80, 80);
const SEND_BG: Color32 = Color32::from_rgb(9, 123, 237);
const SEND_BG_HOVER: Color32 = Color32::from_rgb(8, 114, 224);
const SEND_DIVIDER: Color32 = Color32::from_rgb(7, 105, 212);
const SAVE_DIVIDER: Color32 = Color32::from_rgb(219, 219, 219);
const DISABLED_GRAY: Color32 = Color32::from_rgb(128, 128, 128);
const COOKIES_ORANGE: Color32 = Color32::from_rgb(242, 107, 58);

pub(crate) fn draw_request_bar(ui: &mut Ui, tab: &mut RequestTab) -> Action {
    let mut action = Action::None;
    let full_w = ui.available_width();
    // Band layout: 10px top gap + 40px control row + 42px section-tab row
    // (the tab row itself is painted by `draw_request_section`).
    let bar_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(full_w, 92.0));
    ui.painter().rect_filled(bar_rect, 0.0, REQ_BAR_BG);

    let row = Rect::from_min_size(
        Pos2::new(bar_rect.left() + 12.0, bar_rect.top() + 10.0),
        Vec2::new((full_w - 23.0).max(360.0), 40.0),
    );
    const METHOD_W: f32 = 115.0;
    const PARAMS_W: f32 = 80.0;
    const SEND_W: f32 = 100.0;
    const SAVE_W: f32 = 80.0;
    const GAP: f32 = 10.0;

    let method_rect = Rect::from_min_size(row.min, Vec2::new(METHOD_W, row.height()));
    let save_rect = Rect::from_min_size(
        Pos2::new(row.right() - SAVE_W, row.top()),
        Vec2::new(SAVE_W, row.height()),
    );
    let send_rect = Rect::from_min_size(
        Pos2::new(save_rect.left() - GAP - SEND_W, row.top()),
        Vec2::new(SEND_W, row.height()),
    );
    let params_rect = Rect::from_min_size(
        Pos2::new(send_rect.left() - GAP - PARAMS_W, row.top()),
        Vec2::new(PARAMS_W, row.height()),
    );
    let url_rect = Rect::from_min_max(
        Pos2::new(method_rect.right(), row.top()),
        Pos2::new(params_rect.left(), row.bottom()),
    );

    // Method + URL + Params form one continuous light-gray bordered group.
    let group_rect = Rect::from_min_max(method_rect.min, params_rect.max);
    let p = ui.painter();
    p.rect_filled(group_rect, Rounding::same(4.0), FIELD_FILL);
    p.rect_stroke(
        group_rect,
        Rounding::same(4.0),
        Stroke::new(1.0, FIELD_BORDER),
    );
    let sep = Stroke::new(1.0, FIELD_BORDER);
    p.line_segment(
        [
            Pos2::new(method_rect.right(), row.top()),
            Pos2::new(method_rect.right(), row.bottom()),
        ],
        sep,
    );
    p.line_segment(
        [
            Pos2::new(params_rect.left(), row.top()),
            Pos2::new(params_rect.left(), row.bottom()),
        ],
        sep,
    );

    // --- Method dropdown (custom painted to match the reference) ---
    let method_resp = ui.interact(method_rect, ui.id().with("req_method_btn"), Sense::click());
    if method_resp.hovered() {
        ui.painter().rect_filled(
            method_rect.shrink(1.0),
            Rounding {
                nw: 3.0,
                sw: 3.0,
                ne: 0.0,
                se: 0.0,
            },
            FIELD_FILL_HOVER,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let method_color = tab.method.color();
    let method_galley = ui.painter().layout_no_wrap(
        tab.method.as_str().to_string(),
        FontId::proportional(13.0),
        method_color,
    );
    let tw = method_galley.size().x;
    let caret_gap = 15.0;
    let caret_w = 8.0;
    let content_x = method_rect.center().x - (tw + caret_gap + caret_w) / 2.0;
    ui.painter().galley(
        Pos2::new(
            content_x,
            method_rect.center().y - method_galley.size().y / 2.0,
        ),
        method_galley,
        method_color,
    );
    draw_dropdown_triangle(
        ui.painter(),
        Pos2::new(
            content_x + tw + caret_gap + caret_w / 2.0,
            method_rect.center().y,
        ),
        ICON_GRAY,
    );

    let method_menu_id = ui.id().with("req_method_menu");
    let mut method_open = ui
        .memory(|m| m.data.get_temp::<bool>(method_menu_id).unwrap_or(false));
    if method_resp.clicked() {
        method_open = !method_open;
    }
    if method_open {
        let ctx = ui.ctx().clone();
        let area = egui::Area::new(method_menu_id.with("popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(method_rect.left(), method_rect.bottom() + 2.0))
            .show(&ctx, |ui| {
                Frame::none()
                    .fill(WHITE)
                    .stroke(Stroke::new(1.0, BORDER_STRONG))
                    .rounding(Rounding::same(3.0))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 2.0),
                        blur: 8.0,
                        spread: 0.0,
                        color: Color32::from_black_alpha(36),
                    })
                    .inner_margin(egui::Margin::same(4.0))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.set_width(METHOD_W - 8.0);
                        for method in Method::ALL {
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(METHOD_W - 8.0, 26.0),
                                Sense::click(),
                            );
                            if resp.hovered() {
                                ui.painter().rect_filled(r, Rounding::same(2.0), LIGHT_FILL);
                            }
                            ui.painter().text(
                                Pos2::new(r.left() + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                method.as_str(),
                                FontId::proportional(13.0),
                                method.color(),
                            );
                            if resp.clicked() {
                                tab.method = method;
                                tab.dirty = true;
                                method_open = false;
                            }
                        }
                    });
            });
        if let Some(pos) = ui
            .input(|i| i.pointer.interact_pos().filter(|_| i.pointer.primary_pressed()))
        {
            if !method_rect.contains(pos) && !area.response.rect.contains(pos) {
                method_open = false;
            }
        }
    }
    ui.memory_mut(|m| m.data.insert_temp(method_menu_id, method_open));

    // --- URL input (frameless TextEdit laid over the painted group) ---
    let url_edit = ui.put(
        Rect::from_min_max(
            Pos2::new(url_rect.left() + 1.0, url_rect.top() + 1.0),
            Pos2::new(url_rect.right() - 1.0, url_rect.bottom() - 1.0),
        ),
        TextEdit::singleline(&mut tab.url)
            .hint_text("Enter request URL")
            .font(FontId::proportional(13.0))
            .text_color(FIELD_TEXT)
            .frame(false)
            .margin(egui::Margin::symmetric(11.0, 0.0))
            .vertical_align(Align::Center),
    );
    if url_edit.changed() {
        tab.dirty = true;
        tab.sync_params_from_url();
    }

    // --- Params ---
    let params_resp = ui.interact(params_rect, ui.id().with("req_params_btn"), Sense::click());
    if params_resp.hovered() {
        ui.painter().rect_filled(
            params_rect.shrink(1.0),
            Rounding {
                nw: 0.0,
                sw: 0.0,
                ne: 3.0,
                se: 3.0,
            },
            FIELD_FILL_HOVER,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(
        params_rect.center(),
        Align2::CENTER_CENTER,
        "Params",
        FontId::proportional(12.5),
        FIELD_TEXT,
    );

    // --- Send + caret ---
    let send_resp = ui.interact(send_rect, ui.id().with("req_send_btn"), Sense::click());
    let send_fill = if send_resp.hovered() {
        SEND_BG_HOVER
    } else {
        SEND_BG
    };
    ui.painter()
        .rect_filled(send_rect, Rounding::same(4.0), send_fill);
    let send_div_x = send_rect.right() - 30.0;
    ui.painter().line_segment(
        [
            Pos2::new(send_div_x, send_rect.top() + 1.0),
            Pos2::new(send_div_x, send_rect.bottom() - 1.0),
        ],
        Stroke::new(1.0, SEND_DIVIDER),
    );
    ui.painter().text(
        Pos2::new(
            (send_rect.left() + send_div_x) / 2.0,
            send_rect.center().y,
        ),
        Align2::CENTER_CENTER,
        if tab.sending { "Sending" } else { "Send" },
        FontId::proportional(13.5),
        WHITE,
    );
    draw_dropdown_triangle(
        ui.painter(),
        Pos2::new(
            (send_div_x + send_rect.right()) / 2.0,
            send_rect.center().y,
        ),
        WHITE,
    );
    if send_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if send_resp.clicked() {
        action = Action::Send;
    }

    // --- Save + caret ---
    let save_resp = ui.interact(save_rect, ui.id().with("req_save_btn"), Sense::click());
    let save_fill = if save_resp.hovered() {
        FIELD_FILL_HOVER
    } else {
        FIELD_FILL
    };
    ui.painter()
        .rect_filled(save_rect, Rounding::same(4.0), save_fill);
    let save_div_x = save_rect.right() - 30.0;
    ui.painter().line_segment(
        [
            Pos2::new(save_div_x, save_rect.top() + 1.0),
            Pos2::new(save_div_x, save_rect.bottom() - 1.0),
        ],
        Stroke::new(1.0, SAVE_DIVIDER),
    );
    ui.painter().text(
        Pos2::new(
            (save_rect.left() + save_div_x) / 2.0,
            save_rect.center().y,
        ),
        Align2::CENTER_CENTER,
        "Save",
        FontId::proportional(13.0),
        DISABLED_GRAY,
    );
    draw_dropdown_triangle(
        ui.painter(),
        Pos2::new(
            (save_div_x + save_rect.right()) / 2.0,
            save_rect.center().y,
        ),
        DISABLED_GRAY,
    );
    if save_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Advance the layout cursor only past the control row (10px gap + 40px row):
    // the remaining 42px of the painted band hold the section-tab row, which is
    // rendered by `draw_request_section` right at this cursor position.
    ui.allocate_rect(
        Rect::from_min_size(bar_rect.min, Vec2::new(full_w, 50.0)),
        Sense::hover(),
    );
    action
}

// Section-tab row palette (under the request controls).
const TAB_ACTIVE_TEXT: Color32 = Color32::from_rgb(80, 80, 80);
const TAB_INACTIVE_TEXT: Color32 = Color32::from_rgb(165, 165, 165);
const TAB_BODY_DOT: Color32 = Color32::from_rgb(38, 180, 127);
const TAB_ROW_DIVIDER: Color32 = Color32::from_rgb(234, 234, 234);

pub(crate) fn draw_request_section(ui: &mut Ui, tab: &mut RequestTab) -> Action {
    let action = Action::None;
    let w = ui.available_width();
    const TAB_ROW_H: f32 = 42.0;
    let row = Rect::from_min_size(ui.cursor().min, Vec2::new(w, TAB_ROW_H));
    let p = ui.painter().clone();

    // Cookies / Code links sit at the right end of the same row as the tabs.
    let link_y = row.top() + 25.5;
    let code_galley = p.layout_no_wrap(
        "Code".to_string(),
        FontId::proportional(12.0),
        COOKIES_ORANGE,
    );
    let code_w = code_galley.size().x;
    let code_x = row.right() - 12.0 - code_w;
    p.galley(
        Pos2::new(code_x, link_y - code_galley.size().y / 2.0),
        code_galley,
        COOKIES_ORANGE,
    );
    let cookies_galley = p.layout_no_wrap(
        "Cookies".to_string(),
        FontId::proportional(12.0),
        COOKIES_ORANGE,
    );
    let cookies_w = cookies_galley.size().x;
    let cookies_x = code_x - 13.0 - cookies_w;
    p.galley(
        Pos2::new(cookies_x, link_y - cookies_galley.size().y / 2.0),
        cookies_galley,
        COOKIES_ORANGE,
    );

    // Section tabs: text sits slightly below the row centre and the active tab
    // carries a 3px orange underline flush with the bottom of the band.
    let headers_label = if tab.enabled_header_count() > 0 {
        format!("Headers ({})", tab.enabled_header_count())
    } else {
        "Headers".to_string()
    };
    let body_dot = if tab.has_body_content() {
        Some(TAB_BODY_DOT)
    } else {
        None
    };
    let params_dot = if tab.enabled_param_count() > 0 {
        Some(TAB_BODY_DOT)
    } else {
        None
    };
    let tabs: [(RequestSection, String, Option<Color32>); 6] = [
        (RequestSection::Params, "Params".to_string(), params_dot),
        (
            RequestSection::Authorization,
            "Authorization".to_string(),
            None,
        ),
        (RequestSection::Headers, headers_label, None),
        (RequestSection::Body, "Body".to_string(), body_dot),
        (
            RequestSection::PreRequestScript,
            "Pre-request Script".to_string(),
            None,
        ),
        (RequestSection::Tests, "Tests".to_string(), None),
    ];

    let mut x = row.left() + 12.0;
    let text_y = row.top() + 25.0;
    let mut clicked: Option<RequestSection> = None;
    for (i, (section, label, dot)) in tabs.iter().enumerate() {
        let active = tab.section == *section;
        let color = if active {
            TAB_ACTIVE_TEXT
        } else {
            TAB_INACTIVE_TEXT
        };
        let galley = p.layout_no_wrap(label.clone(), FontId::proportional(12.0), color);
        let text_w = galley.size().x;
        let block_w = text_w + 30.0;
        let block = Rect::from_min_size(Pos2::new(x, row.top()), Vec2::new(block_w, TAB_ROW_H));
        let resp = ui.interact(block, ui.id().with(("req_section_tab", i)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        p.galley(
            Pos2::new(x + 14.0, text_y - galley.size().y / 2.0),
            galley,
            color,
        );
        if let Some(dot) = dot {
            p.circle_filled(Pos2::new(x + 14.0 + text_w + 8.5, text_y), 4.0, *dot);
        }
        if active {
            p.rect_filled(
                Rect::from_min_max(
                    Pos2::new(block.left(), block.bottom() - 4.0),
                    Pos2::new(block.right(), block.bottom() - 1.0),
                ),
                0.0,
                COOKIES_ORANGE,
            );
        }
        if resp.clicked() {
            clicked = Some(*section);
        }
        x += block_w;
    }
    if let Some(section) = clicked {
        tab.section = section;
    }

    // Divider closing the request header band (crisp 1px, last pixel row).
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(row.left(), row.bottom() - 1.0),
            Pos2::new(row.right(), row.bottom()),
        ),
        0.0,
        TAB_ROW_DIVIDER,
    );
    ui.allocate_rect(row, Sense::hover());

    let content_h = ui.available_height();
    // Scrollable request body: tabs whose content grows beyond the request
    // area (long Params/Headers tables, tall bulk text, …) scroll inside the
    // fixed request height instead of spilling over the response pane.
    crate::widgets::thin_scroll_area(
        ui,
        false,
        ("request_section_scroll", tab.id, tab.section as u8),
        |ui| {
            let inner_w = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, content_h),
                Layout::top_down(Align::Min),
                |ui| match tab.section {
                    RequestSection::Params => {
                        if draw_params_table(
                            ui,
                            &mut tab.params,
                            &mut tab.params_bulk,
                            &mut tab.params_bulk_text,
                        ) {
                            tab.rebuild_url_from_params();
                        }
                    }
                    RequestSection::Authorization => draw_authorization(ui),
                    RequestSection::Headers => {
                        draw_key_value_table(ui, &mut tab.headers, true);
                    }
                    RequestSection::Body => draw_body(ui, tab),
                    RequestSection::PreRequestScript | RequestSection::Tests => {
                        draw_placeholder_editor(ui);
                    }
                },
            );
        },
    );
    action
}

/// Query Params section: "Query Params" heading plus either the key/value grid
/// (checkbox / Key / Value cells) or, in bulk edit mode, a plain text editor
/// with one `key:value` pair per line (`//` disables a line). The header action
/// toggles between "Bulk Edit" and "Key-Value Edit". Returns `true` when the
/// user changed any cell or the bulk text so the caller can rebuild the URL.
fn draw_params_table(
    ui: &mut Ui,
    rows: &mut Vec<KeyValueRow>,
    bulk_mode: &mut bool,
    bulk_text: &mut String,
) -> bool {
    if rows.is_empty() {
        rows.push(KeyValueRow {
            enabled: true,
            ..Default::default()
        });
    }
    let mut changed = false;
    let w = ui.available_width();

    // Heading.
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new("Query Params")
                .size(11.5)
                .strong()
                .color(MUTED),
        );
    });
    ui.add_space(6.0);

    const HEADER_H: f32 = 30.0;
    const ROW_H: f32 = 30.0;
    const MARGIN_X: f32 = 10.0;
    const CHECKBOX_W: f32 = 28.0;
    const BULK_W: f32 = 82.0;
    const BULK_MODE_W: f32 = 104.0;

    let inner_w = (w - MARGIN_X * 2.0).max(240.0);
    let start = Pos2::new(ui.cursor().min.x + MARGIN_X, ui.cursor().min.y);
    let x_end = start.x + inner_w;
    let grid = Stroke::new(1.0, BORDER);
    let header_font = FontId::proportional(11.5);
    let header_cy = start.y + HEADER_H / 2.0;

    // Header action: toggles between the grid and the bulk text editor.
    let action_label = if *bulk_mode { "Key-Value Edit" } else { "Bulk Edit" };
    let action_w = if *bulk_mode { BULK_MODE_W } else { BULK_W };
    let action_rect = Rect::from_min_max(
        Pos2::new(x_end - action_w - 10.0, start.y),
        Pos2::new(x_end, start.y + HEADER_H),
    );
    let action_resp = ui.interact(
        action_rect,
        ui.id().with("params_bulk_toggle"),
        Sense::click(),
    );
    if action_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if action_resp.clicked() {
        if *bulk_mode {
            *bulk_mode = false;
            if rows.is_empty() {
                rows.push(KeyValueRow {
                    enabled: true,
                    ..Default::default()
                });
            }
        } else {
            *bulk_text = params_bulk_text(rows);
            *bulk_mode = true;
        }
    }

    // Bulk edit mode: text area replacing the key/value grid.
    if *bulk_mode {
        let body_h = ui.available_height().max(90.0);
        let table_rect = Rect::from_min_size(start, Vec2::new(inner_w, HEADER_H + body_h));
        let p = ui.painter().clone();
        p.rect_stroke(table_rect, Rounding::same(0.0), grid);
        p.hline(start.x..=x_end, start.y + HEADER_H, grid);
        p.text(
            Pos2::new(x_end - 12.0, header_cy),
            Align2::RIGHT_CENTER,
            action_label,
            header_font,
            FIELD_TEXT,
        );

        let body_rect = Rect::from_min_max(
            Pos2::new(start.x + 2.0, start.y + HEADER_H + 2.0),
            Pos2::new(x_end - 2.0, start.y + HEADER_H + body_h - 2.0),
        );
        let line_h = 18.0;
        let desired_rows = ((body_rect.height() - 10.0) / line_h).floor().max(1.0) as usize;
        let resp = ui.put(
            body_rect,
            TextEdit::multiline(bulk_text)
                .font(FontId::monospace(12.0))
                .text_color(FIELD_TEXT)
                .hint_text("key:value")
                .frame(false)
                .margin(egui::Margin::symmetric(8.0, 4.0))
                .desired_width(body_rect.width())
                .desired_rows(desired_rows),
        );
        if resp.changed() {
            *rows = parse_bulk_params(bulk_text);
            changed = true;
        }
        ui.allocate_rect(table_rect, Sense::hover());
        return changed;
    }

    let n = rows.len();
    let table_rect = Rect::from_min_size(
        start,
        Vec2::new(inner_w, HEADER_H + ROW_H * n as f32),
    );

    let x_cb = start.x;
    let x_key = x_cb + CHECKBOX_W;
    let x_val = x_key + (inner_w - CHECKBOX_W) * 0.50;
    let p = ui.painter().clone();

    // Outer border.
    p.rect_stroke(table_rect, Rounding::same(0.0), grid);

    // Header labels.
    p.text(
        Pos2::new(x_key + 10.0, header_cy),
        Align2::LEFT_CENTER,
        "Key",
        header_font.clone(),
        FIELD_TEXT,
    );
    p.text(
        Pos2::new(x_val + 10.0, header_cy),
        Align2::LEFT_CENTER,
        "Value",
        header_font.clone(),
        FIELD_TEXT,
    );
    p.text(
        Pos2::new(x_end - 12.0, header_cy),
        Align2::RIGHT_CENTER,
        action_label,
        header_font,
        FIELD_TEXT,
    );

    // Grid: column separators across the whole table, header-only separator
    // before the Bulk Edit action, and row separators.
    p.vline(x_key, table_rect.y_range(), grid);
    p.vline(x_val, table_rect.y_range(), grid);
    p.vline(x_end - BULK_W, start.y..=start.y + HEADER_H, grid);
    p.hline(start.x..=x_end, start.y + HEADER_H, grid);
    for i in 1..n {
        let y = start.y + HEADER_H + i as f32 * ROW_H;
        p.hline(start.x..=x_end, y, grid);
    }

    for idx in 0..n {
        let row_top = start.y + HEADER_H + idx as f32 * ROW_H;
        let cy = row_top + ROW_H / 2.0;

        // Checkbox cell (custom painted: dark filled box with white tick when
        // enabled, empty outlined box when disabled, like the reference).
        let cb_rect = Rect::from_center_size(
            Pos2::new(x_cb + CHECKBOX_W / 2.0, cy),
            Vec2::new(18.0, 18.0),
        );
        let cb_resp = ui.interact(cb_rect, ui.id().with(("param_enabled", idx)), Sense::click());
        if cb_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if cb_resp.clicked() {
            rows[idx].enabled = !rows[idx].enabled;
            changed = true;
        }
        // Empty placeholder rows only reveal their checkbox on hover; filled
        // rows always show it (matches the reference screenshots).
        let row_empty = rows[idx].key.is_empty() && rows[idx].value.is_empty();
        let box_rect = Rect::from_center_size(cb_rect.center(), Vec2::new(14.0, 14.0));
        if !row_empty || cb_resp.hovered() {
            if rows[idx].enabled {
                p.rect_filled(box_rect, Rounding::same(2.0), Color32::from_rgb(32, 32, 32));
                let tick = vec![
                    Pos2::new(box_rect.left() + 3.2, box_rect.center().y + 0.2),
                    Pos2::new(box_rect.left() + 6.0, box_rect.center().y + 3.0),
                    Pos2::new(box_rect.right() - 3.0, box_rect.center().y - 2.8),
                ];
                p.add(egui::Shape::line(tick, Stroke::new(1.6, WHITE)));
            } else {
                p.rect_filled(box_rect, Rounding::same(2.0), WHITE);
                p.rect_stroke(
                    box_rect,
                    Rounding::same(2.0),
                    Stroke::new(1.0, Color32::from_rgb(175, 175, 175)),
                );
            }
        }

        // Key cell.
        let key_rect = Rect::from_min_max(
            Pos2::new(x_key + 2.0, row_top + 2.0),
            Pos2::new(x_val - 2.0, row_top + ROW_H - 2.0),
        );
        let key_resp = ui.put(
            key_rect,
            TextEdit::singleline(&mut rows[idx].key)
                .hint_text("Key")
                .font(FontId::proportional(12.0))
                .text_color(FIELD_TEXT)
                .frame(false)
                .margin(egui::Margin::symmetric(8.0, 0.0))
                .vertical_align(Align::Center),
        );
        if key_resp.changed() {
            changed = true;
        }

        // Value cell (spans to the right edge, like the reference).
        let val_rect = Rect::from_min_max(
            Pos2::new(x_val + 2.0, row_top + 2.0),
            Pos2::new(x_end - 2.0, row_top + ROW_H - 2.0),
        );
        let val_resp = ui.put(
            val_rect,
            TextEdit::singleline(&mut rows[idx].value)
                .hint_text("Value")
                .font(FontId::proportional(12.0))
                .text_color(FIELD_TEXT)
                .frame(false)
                .margin(egui::Margin::symmetric(8.0, 0.0))
                .vertical_align(Align::Center),
        );
        if val_resp.changed() {
            changed = true;
        }
    }

    // Keep one fresh empty row below the last filled row.
    if rows
        .last()
        .map(|r| !r.key.is_empty() || !r.value.is_empty())
        .unwrap_or(false)
    {
        rows.push(KeyValueRow {
            enabled: true,
            ..Default::default()
        });
    }

    ui.allocate_rect(table_rect, Sense::hover());
    changed
}

/// Renders the Params rows as bulk-edit text: one `key:value` pair per line,
/// disabled rows prefixed with `//`, empty placeholder rows omitted.
fn params_bulk_text(rows: &[KeyValueRow]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for row in rows {
        if row.key.trim().is_empty() && row.value.trim().is_empty() {
            continue;
        }
        let prefix = if row.enabled { "" } else { "//" };
        lines.push(format!("{prefix}{}:{}", row.key.trim(), row.value.trim()));
    }
    lines.join("\n")
}

/// Parses bulk-edit text into Params rows. Lines starting with `//` are kept
/// as disabled rows; blank lines are ignored. Always ends with one trailing
/// empty row so switching back to the grid keeps an empty row available.
fn parse_bulk_params(text: &str) -> Vec<KeyValueRow> {
    let mut rows: Vec<KeyValueRow> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let (enabled, rest) = match line.strip_prefix("//") {
            Some(r) => (false, r.trim()),
            None => (true, line),
        };
        if rest.is_empty() {
            continue;
        }
        let (key, value) = rest.split_once(':').unwrap_or((rest, ""));
        rows.push(KeyValueRow {
            enabled,
            key: key.trim().to_string(),
            value: value.trim().to_string(),
            description: String::new(),
        });
    }
    rows.push(KeyValueRow {
        enabled: true,
        ..Default::default()
    });
    rows
}

pub(crate) fn draw_authorization(ui: &mut Ui) {
    let w = ui.available_width();
    let h = ui.available_height();
    let left_w = (w * 0.40).min(420.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.add_space(16.0);
                ui.add_space(8.0);
                ui.label(RichText::new("TYPE").size(11.0).strong().color(TEXT));
                ui.add_space(6.0);
                egui::ComboBox::from_id_source("auth_type")
                    .selected_text("Inherit auth from parent")
                    .width((left_w - 32.0).max(120.0))
                    .height(30.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_label(true, "Inherit auth from parent");
                        ui.selectable_label(false, "No Auth");
                        ui.selectable_label(false, "Bearer Token");
                        ui.selectable_label(false, "Basic Auth");
                    });
                ui.add_space(16.0);
                let mut job = egui::text::LayoutJob::default();
                job.append(
                    "The authorization header will be automatically generated when you send the request. ",
                    0.0,
                    TextFormat::simple(FontId::proportional(12.0), MUTED),
                );
                job.append(
                    "Learn more about authorization",
                    0.0,
                    TextFormat::simple(FontId::proportional(12.0), ORANGE),
                );
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w - 32.0, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.add(Label::new(job).wrap_mode(TextWrapMode::Wrap));
                    },
                );
            },
        );
        vline(ui, ui.cursor().left());
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((h * 0.42).max(20.0));
                    ui.allocate_ui_with_layout(
                        Vec2::new((w - left_w - 60.0).max(160.0), ui.available_height()),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(
                                        "This request is not inheriting any authorization helper at the moment. Save it in a collection to use the parent's authorization helper.",
                                    )
                                    .size(12.0)
                                    .color(MUTED),
                                )
                                .wrap_mode(TextWrapMode::Wrap),
                            );
                        },
                    );
                });
            },
        );
    });
}

pub(crate) fn draw_radio(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> bool {
    let size = 14.0;
    let r = ui.add_sized(
        [label.len() as f32 * 7.0 + 32.0, 28.0],
        Label::new(
            RichText::new(label)
                .size(12.0)
                .color(if enabled { TEXT } else { TEXT_LIGHT }),
        )
        .sense(if enabled { Sense::click() } else { Sense::hover() }),
    );
    let circle_center = Pos2::new(r.rect.left() + 8.0, r.rect.center().y);
    let color = if !enabled {
        TEXT_LIGHT
    } else if selected {
        ORANGE
    } else {
        MUTED
    };
    ui.painter()
        .circle_stroke(circle_center, 5.5, Stroke::new(1.5, color));
    if selected {
        ui.painter().circle_filled(circle_center, 3.0, color);
    }
    enabled && r.clicked()
}

pub(crate) fn draw_body(ui: &mut Ui, tab: &mut RequestTab) {
    let w = ui.available_width();
    let h = ui.available_height();
    let body_allowed = matches!(tab.method, Method::POST | Method::PUT);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
        ui.add_space(8.0);
        if draw_radio(ui, "form-data", tab.body_type == BodyType::FormData, body_allowed) {
            tab.body_type = BodyType::FormData;
            tab.dirty = true;
        }
        if draw_radio(ui, "x-www-form-urlencoded", tab.body_type == BodyType::UrlEncoded, body_allowed) {
            tab.body_type = BodyType::UrlEncoded;
            tab.dirty = true;
        }
        if draw_radio(ui, "raw", tab.body_type == BodyType::Raw, body_allowed) {
            tab.body_type = BodyType::Raw;
            tab.dirty = true;
        }
        if draw_radio(ui, "binary", tab.body_type == BodyType::Binary, body_allowed) {
            tab.body_type = BodyType::Binary;
            tab.dirty = true;
        }
    });
    hline(ui, ui.cursor().top());

    if !body_allowed {
        ui.add_space(20.0);
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new("This request does not have a body")
                    .size(13.0)
                    .color(MUTED),
            );
        });
        return;
    }

    match tab.body_type {
        BodyType::None | BodyType::Binary => {
            ui.add_space(20.0);
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Select File").size(13.0).color(MUTED));
            });
        }
        BodyType::FormData => {
            draw_key_value_table(ui, &mut tab.form_rows, true);
        }
        BodyType::UrlEncoded => {
            draw_key_value_table(ui, &mut tab.urlencoded_rows, true);
        }
        BodyType::Raw => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                egui::ComboBox::from_id_source("raw_body_type")
                    .selected_text(tab.raw_type.label())
                    .width(210.0)
                    .height(28.0)
                    .show_ui(ui, |ui| {
                        for rt in RawType::ALL {
                            if ui.selectable_label(tab.raw_type == rt, rt.label()).clicked() {
                                tab.raw_type = rt;
                                tab.dirty = true;
                            }
                        }
                    });
            });
            hline(ui, ui.cursor().top());
            let editor_h = (h - 62.0).max(60.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(w, editor_h),
                    Layout::top_down(Align::Min),
                    |ui| {
                        if draw_code_editor(ui, &mut tab.raw_body) {
                            tab.dirty = true;
                        }
                    },
                );
        }
    }
}
