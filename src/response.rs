//! Response viewer: status line, Pretty/Raw/Preview body, response headers and empty states.

use crate::icons::{
    draw_copy_icon, draw_dropdown_triangle, draw_magnifier_icon, draw_wrap_icon,
};
use crate::models::format_size;
use crate::request::RequestTab;
use crate::theme::*;
use crate::widgets::{draw_section_tab, hline, vline};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Frame, Label, Layout, Pos2, Rect, RichText,
    Rounding, Sense, Stroke, TextWrapMode, Ui, Vec2,
};

/// Content-type selector options shown in the Pretty toolbar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResponseFormat {
    Json,
    Xml,
    Html,
    Text,
    Auto,
}

impl ResponseFormat {
    pub(crate) const ALL: [ResponseFormat; 5] = [
        ResponseFormat::Json,
        ResponseFormat::Xml,
        ResponseFormat::Html,
        ResponseFormat::Text,
        ResponseFormat::Auto,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            ResponseFormat::Json => "JSON",
            ResponseFormat::Xml => "XML",
            ResponseFormat::Html => "HTML",
            ResponseFormat::Text => "Text",
            ResponseFormat::Auto => "Auto",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResponseSection {
    Body,
    Cookies,
    Headers,
    TestResults,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResponseView {
    Pretty,
    Raw,
    Preview,
}

pub(crate) fn draw_response_section(ui: &mut Ui, tab: &mut RequestTab) {
    let w = ui.available_width();
    let h = ui.available_height();
    let header_h = 34.0;
    let has_response = tab.response.is_some();
    let has_error = tab.response_error.is_some();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if has_response || has_error {
            if draw_section_tab(ui, "Body", tab.response_section == ResponseSection::Body, None, 70.0) {
                tab.response_section = ResponseSection::Body;
            }
            if draw_section_tab(ui, "Cookies", tab.response_section == ResponseSection::Cookies, None, 80.0) {
                tab.response_section = ResponseSection::Cookies;
            }
            let headers_count = tab.response.as_ref().map(|r| r.headers.len()).unwrap_or(0);
            if draw_section_tab(
                ui,
                &format!("Headers ({})", headers_count),
                tab.response_section == ResponseSection::Headers,
                None,
                110.0,
            ) {
                tab.response_section = ResponseSection::Headers;
            }
            if draw_section_tab(ui, "Test Results", tab.response_section == ResponseSection::TestResults, None, 100.0) {
                tab.response_section = ResponseSection::TestResults;
            }
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), header_h),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    ui.add_space(12.0);
                    if let Some(resp) = &tab.response {
                        ui.label(
                            RichText::new(format!("Size: {}", format_size(resp.body.len())))
                                .size(11.5)
                                .color(MUTED),
                        );
                        ui.label(
                            RichText::new(format!("Time: {} ms", resp.elapsed_ms))
                                .size(11.5)
                                .color(MUTED),
                        );
                        ui.label(
                            RichText::new(format!("Status: {} {}", resp.status, resp.status_text))
                                .size(11.5)
                                .strong()
                                .color(resp.status_color()),
                        );
                    } else if let Some(err) = &tab.response_error {
                        ui.label(
                            RichText::new(format!("Status: Error — {}", err))
                                .size(11.5)
                                .color(RED),
                        );
                    }
                },
            );
        } else {
            ui.add_space(12.0);
            ui.label(RichText::new("Response").size(12.0).color(MUTED));
        }
    });
    // Loaded responses show a section tab strip whose bottom edge is the
    // separator; the plain "Response" placeholder has no underline.
    if has_response || has_error {
        hline(ui, ui.cursor().top());
    }

    let body_h = h - header_h;
    ui.allocate_ui_with_layout(Vec2::new(w, body_h), Layout::top_down(Align::Min), |ui| {
        if !has_response && !has_error {
            draw_response_empty_state(ui);
            return;
        }
        if let Some(err) = &tab.response_error {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Request failed").size(16.0).color(RED));
                ui.add_space(8.0);
                ui.allocate_ui_with_layout(
                    Vec2::new((w - 80.0).max(200.0), 80.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.add(
                            Label::new(RichText::new(err).size(12.0).color(MUTED))
                                .wrap_mode(TextWrapMode::Wrap),
                        );
                    },
                );
            });
            return;
        }
        match tab.response_section {
            ResponseSection::Body => draw_response_body(ui, tab),
            ResponseSection::Headers => draw_response_headers(ui, tab),
            ResponseSection::Cookies | ResponseSection::TestResults => {}
        }
    });
}

pub(crate) fn draw_response_empty_state(ui: &mut Ui) {
    let h = ui.available_height();
    ui.vertical_centered(|ui| {
        ui.add_space((h * 0.35).max(40.0));
        ui.label(
            RichText::new("Hit the Send button to get a response.")
                .size(16.0)
                .color(MUTED),
        );
        ui.add_space(14.0);
        let cx = ui.max_rect().center().x;
        let y = ui.cursor().top();
        let p = ui.painter();
        let gray = Color32::from_rgb(232, 232, 232);
        p.rect_filled(Rect::from_min_size(Pos2::new(cx - 178.0, y), Vec2::new(180.0, 12.0)), 0.0, gray);
        p.rect_filled(Rect::from_min_size(Pos2::new(cx + 8.0, y), Vec2::new(70.0, 12.0)), 0.0, BLUE);
        p.rect_filled(Rect::from_min_size(Pos2::new(cx + 84.0, y), Vec2::new(90.0, 12.0)), 0.0, gray);
    });
}

pub(crate) fn draw_response_body(ui: &mut Ui, tab: &mut RequestTab) {
    let w = ui.available_width();
    // 8px padding above and below the toolbar buttons.
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
        ui.add_space(10.0);
        draw_view_switcher(ui, tab);
        // Content-type selector and Wrap Line toggle only apply to Pretty.
        if tab.response_view == ResponseView::Pretty {
            ui.add_space(8.0);
            draw_format_combo(ui, tab);
            ui.add_space(8.0);
            draw_wrap_toggle(ui, tab);
        }
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 28.0),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let c = ui.cursor().left() + 7.0;
                let cy = ui.max_rect().center().y;
                draw_magnifier_icon(ui.painter(), Pos2::new(c, cy), MUTED);
                ui.add_space(22.0);
                draw_copy_icon(ui.painter(), Pos2::new(ui.cursor().left() + 7.0, cy), MUTED);
                ui.add_space(18.0);
            },
        );
    });
    ui.add_space(8.0);
    hline(ui, ui.cursor().top());

    let Some(resp) = &tab.response else {
        return;
    };
    if tab.response_view == ResponseView::Preview {
        ui.add_space(20.0);
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new("Preview is not available in this version").size(13.0).color(MUTED));
        });
        return;
    }

    let view = tab.response_view;
    let format = tab.response_format;
    let wrap = tab.response_wrap;
    let text = if view == ResponseView::Pretty {
        resp.pretty_body()
    } else {
        resp.body_text()
    };
    let is_json = view == ResponseView::Pretty
        && match format {
            ResponseFormat::Json => true,
            ResponseFormat::Auto => {
                resp.content_type.to_lowercase().contains("json")
                    || text.trim_start().starts_with('{')
                    || text.trim_start().starts_with('[')
            }
            _ => false,
        };
    let job = highlighted_code(&text, is_json);
    let line_count = text.lines().count().max(1);
    let font = code_font();
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
    let wrap_mode = if wrap {
        TextWrapMode::Wrap
    } else {
        TextWrapMode::Extend
    };

    crate::widgets::thin_scroll_area(ui, true, "response_body_scroll", |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let gutter_w = 40.0;
            ui.allocate_ui_with_layout(
                Vec2::new(gutter_w, (line_count as f32 * row_h).max(ui.available_height())),
                Layout::top_down(Align::Max),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for i in 1..=line_count {
                        ui.add_sized(
                            [gutter_w - 8.0, row_h],
                            Label::new(
                                RichText::new(i.to_string())
                                    .font(font.clone())
                                    .color(TEXT_LIGHT),
                            ),
                        );
                    }
                },
            );
            vline(ui, ui.cursor().left());
            ui.add_space(10.0);
            ui.add(Label::new(job).wrap_mode(wrap_mode));
        });
    });
}

/// Segmented Pretty / Raw / Preview control: one light-grey rounded track with
/// the active option raised as a white bordered card, matching the reference.
fn draw_view_switcher(ui: &mut Ui, tab: &mut RequestTab) {
    const H: f32 = 28.0;
    const PAD: f32 = 0.0;
    const TEXT_PAD: f32 = 12.0;
    let font = FontId::proportional(12.5);
    let items = [
        ("Pretty", ResponseView::Pretty),
        ("Raw", ResponseView::Raw),
        ("Preview", ResponseView::Preview),
    ];
    let mut widths = [0.0f32; 3];
    for (i, (label, _)) in items.iter().enumerate() {
        let text_w = ui
            .painter()
            .layout_no_wrap((*label).to_owned(), font.clone(), TEXT)
            .size()
            .x;
        widths[i] = (text_w + TEXT_PAD * 2.0).max(50.0);
    }
    let total_w = widths.iter().sum::<f32>() + PAD * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, H), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, Rounding::same(4.0), LIGHT_FILL);

    let mut x = rect.left() + PAD;
    for (i, (label, view)) in items.iter().enumerate() {
        let item_rect = Rect::from_min_size(
            Pos2::new(x, rect.top() + PAD),
            Vec2::new(widths[i], H - PAD * 2.0),
        );
        let resp = ui.interact(
            item_rect,
            ui.id().with(("resp_view", tab.id, i)),
            Sense::click(),
        );
        if resp.clicked() {
            tab.response_view = *view;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let active = tab.response_view == *view;
        let radius = if i == 0 {
            Rounding {
                nw: 4.0,
                sw: 4.0,
                ne: 0.0,
                se: 0.0,
            }
        } else if i == items.len() - 1 {
            Rounding {
                nw: 0.0,
                sw: 0.0,
                ne: 4.0,
                se: 4.0,
            }
        } else {
            Rounding::same(0.0)
        };
        if active {
            p.rect_filled(item_rect, radius, Color32::from_rgb(226, 226, 226));
        } else if resp.hovered() {
            p.rect_filled(item_rect, radius, Color32::from_rgb(236, 236, 236));
        }
        let color = if active {
            TEXT
        } else if resp.hovered() {
            Color32::from_rgb(70, 70, 70)
        } else {
            Color32::from_rgb(100, 100, 100)
        };
        let galley = p.layout_no_wrap((*label).to_owned(), font.clone(), color);
        p.galley(
            Pos2::new(
                item_rect.center().x - galley.size().x / 2.0,
                item_rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            color,
        );
        x += widths[i];
    }
}

/// Content-type dropdown ("JSON ▾") shown in the Pretty toolbar.
fn draw_format_combo(ui: &mut Ui, tab: &mut RequestTab) {
    const W: f32 = 92.0;
    const H: f32 = 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(W, H), Sense::click());
    let menu_id = ui.id().with(("resp_format_menu", tab.id));
    let mut open = ui.memory(|m| m.data.get_temp::<bool>(menu_id).unwrap_or(false));
    if resp.clicked() {
        open = !open;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if open || resp.hovered() {
        LIGHT_FILL_HOVER
    } else {
        LIGHT_FILL
    };
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), fill);
    let font = FontId::proportional(12.5);
    let label = tab.response_format.label();
    let galley = p.layout_no_wrap(label.to_string(), font, TEXT);
    p.galley(
        Pos2::new(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0),
        galley,
        TEXT,
    );
    draw_dropdown_triangle(
        ui.painter(),
        Pos2::new(rect.right() - 14.0, rect.center().y),
        ICON_GRAY,
    );

    if open {
        let ctx = ui.ctx().clone();
        let area = egui::Area::new(menu_id.with("popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(rect.left(), rect.bottom() + 2.0))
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
                        ui.set_width(112.0);
                        for fmt in ResponseFormat::ALL {
                            let (r, item) =
                                ui.allocate_exact_size(Vec2::new(112.0, 28.0), Sense::click());
                            if item.hovered() {
                                ui.painter().rect_filled(r, Rounding::same(2.0), LIGHT_FILL);
                            }
                            ui.painter().text(
                                Pos2::new(r.left() + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                fmt.label(),
                                FontId::proportional(12.5),
                                TEXT,
                            );
                            if item.clicked() {
                                tab.response_format = fmt;
                                open = false;
                            }
                        }
                    });
            });
        if let Some(pos) = ui
            .input(|i| i.pointer.interact_pos().filter(|_| i.pointer.primary_pressed()))
        {
            if !rect.contains(pos) && !area.response.rect.contains(pos) {
                open = false;
            }
        }
    }
    ui.memory_mut(|m| m.data.insert_temp(menu_id, open));
}

/// Wrap Line toggle: orange when active, grey when off; tooltip "Wrap Line".
fn draw_wrap_toggle(ui: &mut Ui, tab: &mut RequestTab) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(30.0, 28.0), Sense::click());
    if resp.clicked() {
        tab.response_wrap = !tab.response_wrap;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.hovered() {
        LIGHT_FILL_HOVER
    } else {
        LIGHT_FILL
    };
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), bg);
    let color = if tab.response_wrap {
        ORANGE
    } else {
        Color32::from_rgb(160, 160, 160)
    };
    draw_wrap_icon(p, rect.center(), color);
    resp.on_hover_text("Wrap Line");
}

pub(crate) fn draw_response_headers(ui: &mut Ui, tab: &RequestTab) {
    let w = ui.available_width();
    let Some(resp) = &tab.response else {
        return;
    };
    crate::widgets::thin_scroll_area(ui, false, "response_headers_scroll", |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let key_w = w * 0.30;
        let mut y = ui.cursor().top();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_sized(
                [key_w, 28.0],
                Label::new(RichText::new("Name").strong().size(11.5).color(MUTED)),
            );
            ui.add(Label::new(RichText::new("Value").strong().size(11.5).color(MUTED)));
        });
        hline(ui, y + 28.0);
        y += 28.0;
        for (name, value) in &resp.headers {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.add_sized(
                    [key_w, 26.0],
                    Label::new(RichText::new(name).size(12.0).color(TEXT)),
                );
                ui.allocate_ui_with_layout(
                    Vec2::new((w - key_w - 16.0).max(100.0), 26.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.add(
                            Label::new(RichText::new(value).size(12.0).color(TEXT))
                                .wrap_mode(TextWrapMode::Wrap),
                        );
                    },
                );
            });
            hline(ui, ui.cursor().top());
        }
        let _ = y;
    });
}
