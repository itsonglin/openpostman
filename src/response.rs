//! Response viewer: status line, Pretty/Raw/Preview body, response headers and empty states.

use crate::icons::{draw_copy_icon, draw_magnifier_icon};
use crate::models::{format_size, RawType};
use crate::request::RequestTab;
use crate::theme::*;
use crate::widgets::{draw_section_tab, hline, vline};
use eframe::egui::{
    self, Align, Color32, Label, Layout, Pos2, Rect, RichText, Stroke, TextWrapMode, Ui, Vec2,
};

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
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        ui.add_space(8.0);
        for (label, view) in [
            ("Pretty", ResponseView::Pretty),
            ("Raw", ResponseView::Raw),
            ("Preview", ResponseView::Preview),
        ] {
            let r = ui.add_sized(
                [60.0, 26.0],
                egui::Button::new(RichText::new(label).size(12.0).color(TEXT))
                    .fill(if tab.response_view == view {
                        LIGHT_FILL
                    } else {
                        WHITE
                    })
                    .stroke(Stroke::NONE),
            );
            if r.clicked() {
                tab.response_view = view;
            }
        }
        ui.add_space(8.0);
        egui::ComboBox::from_id_source("response_format")
            .selected_text(tab.raw_type.short_label())
            .width(74.0)
            .height(26.0)
            .show_ui(ui, |ui| {
                for rt in RawType::ALL {
                    ui.selectable_label(false, rt.short_label());
                }
            });
        let fmt = ui.add_sized(
            [30.0, 26.0],
            egui::Button::new("").fill(WHITE).stroke(Stroke::NONE),
        );
        let fc = fmt.rect.center();
        for dy in [-3.0, 0.0, 3.0] {
            ui.painter().line_segment(
                [Pos2::new(fc.x - 6.0, fc.y + dy), Pos2::new(fc.x + 6.0, fc.y + dy)],
                Stroke::new(1.3, ORANGE),
            );
        }
        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), 26.0),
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

    let text = if tab.response_view == ResponseView::Pretty {
        resp.pretty_body()
    } else {
        resp.body_text()
    };
    let is_json = tab.response_view == ResponseView::Pretty
        && (resp.content_type.contains("json") || text.trim_start().starts_with('{') || text.trim_start().starts_with('['));
    let job = highlighted_code(&text, is_json);
    let line_count = text.lines().count().max(1);
    let font = code_font();
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace);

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
            ui.add(Label::new(job).wrap_mode(TextWrapMode::Extend));
        });
    });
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
