//! Shared low-level widgets: dividers, section tabs, key/value tables and code editors.

use crate::models::KeyValueRow;
use crate::theme::*;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Label, Layout, Pos2, Rect, RichText, Rounding, ScrollArea,
    Sense, Stroke, TextEdit, Ui, Vec2,
};

/// A slim, light scroll area (6px pill handle on an invisible track). `both`
/// enables horizontal scrolling as well. Only the scrollbar itself uses the
/// restyled visuals: the content keeps the caller's original style.
pub(crate) fn thin_scroll_area<R>(
    ui: &mut Ui,
    both: bool,
    id_salt: impl std::hash::Hash,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let orig = ui.style().clone();
    {
        let style = ui.style_mut();
        style.spacing.scroll.floating = false;
        style.spacing.scroll.foreground_color = true;
        style.spacing.scroll.bar_width = 6.0;
        style.spacing.scroll.bar_inner_margin = 3.0;
        style.spacing.scroll.bar_outer_margin = 2.0;
        style.spacing.scroll.handle_min_length = 28.0;
        // Track background is drawn with `extreme_bg_color`; white keeps it invisible.
        style.visuals.extreme_bg_color = WHITE;
        style.visuals.widgets.inactive.fg_stroke.color = SCROLL_HANDLE;
        style.visuals.widgets.hovered.fg_stroke.color = SCROLL_HANDLE_HOVER;
        style.visuals.widgets.active.fg_stroke.color = SCROLL_HANDLE_ACTIVE;
        style.visuals.widgets.inactive.rounding = Rounding::same(3.0);
        style.visuals.widgets.hovered.rounding = Rounding::same(3.0);
        style.visuals.widgets.active.rounding = Rounding::same(3.0);
    }
    let area = if both {
        ScrollArea::both()
    } else {
        ScrollArea::vertical()
    };
    let out = area
        .id_salt(id_salt)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            ui.set_style(orig.clone());
            add_contents(ui)
        });
    ui.set_style(orig);
    out.inner
}

pub(crate) fn hline(ui: &Ui, y: f32) {
    ui.painter()
        .hline(ui.max_rect().x_range(), y, Stroke::new(1.0, BORDER));
}

pub(crate) fn vline(ui: &Ui, x: f32) {
    ui.painter()
        .vline(x, ui.max_rect().y_range(), Stroke::new(1.0, BORDER));
}

pub(crate) fn vline_strong(ui: &Ui, x: f32) {
    ui.painter()
        .vline(x, ui.max_rect().y_range(), Stroke::new(1.0, BORDER_STRONG));
}

pub(crate) fn draw_section_tab(ui: &mut Ui, label: &str, active: bool, dot: Option<Color32>, width: f32) -> bool {
    let h = 34.0;
    let r = ui.allocate_response(Vec2::new(width, h), Sense::click());
    let color = if active { ORANGE } else { MUTED };
    let text_x = r.rect.left() + 8.0;
    ui.painter().text(
        Pos2::new(text_x, r.rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        color,
    );
    if let Some(color) = dot {
        let text_w = ui
            .ctx()
            .fonts(|f| f.layout_no_wrap(label.to_string(), FontId::proportional(12.0), TEXT))
            .size()
            .x;
        ui.painter().circle_filled(
            Pos2::new(text_x + text_w + 7.0, r.rect.center().y),
            3.5,
            color,
        );
    }
    if active {
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(r.rect.left(), r.rect.bottom() - 2.0),
                Pos2::new(r.rect.right(), r.rect.bottom()),
            ),
            0.0,
            ORANGE,
        );
    }
    r.clicked()
}

pub(crate) fn draw_key_value_table(ui: &mut Ui, rows: &mut Vec<KeyValueRow>, show_checkbox: bool) {
    let w = ui.available_width();
    let checkbox_w = if show_checkbox { 26.0 } else { 0.0 };
    let actions_w = 156.0;
    let key_w = (w - checkbox_w - actions_w) * 0.30;
    let value_w = (w - checkbox_w - actions_w) * 0.42;
    let desc_w = (w - checkbox_w - actions_w) - key_w - value_w;

    // Header row
    let header_h = 30.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if show_checkbox {
            ui.add_space(checkbox_w);
        }
        for (label, width) in [("Key", key_w), ("Value", value_w), ("Description", desc_w)] {
            ui.allocate_ui_with_layout(
                Vec2::new(width, header_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_space(8.0);
                    ui.label(RichText::new(label).size(11.0).strong().color(MUTED));
                },
            );
        }
        ui.allocate_ui_with_layout(
            Vec2::new(actions_w, header_h),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.add(Label::new(RichText::new("Bulk Edit").size(11.5).color(ORANGE)));
                ui.add(Label::new(RichText::new("Recents").size(11.5).color(ORANGE)));
                ui.add(Label::new(RichText::new("⋯").size(12.0).color(TEXT)));
            },
        );
    });
    hline(ui, ui.cursor().top());

    let mut row_count = rows.len();
    for idx in 0..row_count {
        let row_h = 30.0;
        let start_y = ui.cursor().top();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if show_checkbox {
                ui.allocate_ui_with_layout(
                    Vec2::new(checkbox_w, row_h),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add_space(8.0);
                        ui.add(egui::Checkbox::without_text(&mut rows[idx].enabled));
                    },
                );
            }
            let r = &mut rows[idx];
            ui.allocate_ui_with_layout(
                Vec2::new(key_w, row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_sized(
                        [key_w - 2.0, 24.0],
                        TextEdit::singleline(&mut r.key)
                            .hint_text(if idx == 0 { "Key" } else { "New key" })
                            .font(FontId::proportional(12.0))
                            .frame(false),
                    );
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new(value_w, row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_sized(
                        [value_w - 2.0, 24.0],
                        TextEdit::singleline(&mut r.value)
                            .hint_text("Value")
                            .font(FontId::proportional(12.0))
                            .frame(false),
                    );
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new(desc_w, row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_sized(
                        [desc_w - 2.0, 24.0],
                        TextEdit::singleline(&mut r.description)
                            .hint_text("Description")
                            .font(FontId::proportional(12.0))
                            .frame(false),
                    );
                },
            );
            ui.add_space(actions_w);
        });
        hline(ui, start_y + row_h);
    }

    // Automatically add a fresh empty row once the last row is filled.
    if rows
        .last()
        .map(|r| !r.key.is_empty() || !r.value.is_empty())
        .unwrap_or(false)
    {
        rows.push(KeyValueRow {
            enabled: true,
            ..Default::default()
        });
        row_count += 1;
    }
    let _ = row_count;
}

pub(crate) fn draw_placeholder_editor(ui: &mut Ui) {
    let w = ui.available_width();
    let h = ui.available_height();
    let mut empty = String::new();
    ui.allocate_ui_with_layout(Vec2::new(w, h), Layout::top_down(Align::Min), |ui| {
        let _ = draw_code_editor(ui, &mut empty);
    });
}

pub(crate) fn draw_code_editor(ui: &mut Ui, text: &mut String) -> bool {
    let font = code_font();
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
    let lines = text.lines().count().max(1);
    let rows = (lines + 4).max(10);
    let content_h = (rows as f32 * row_h).max(ui.available_height());
    let mut changed = false;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let gutter_w = 36.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.allocate_ui_with_layout(
                    Vec2::new(gutter_w, content_h),
                    Layout::top_down(Align::Max),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for i in 1..=rows {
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
                ui.add_space(8.0);
                let edit_w = ui.available_width() - 8.0;
                let resp = ui.add_sized(
                    [edit_w, content_h],
                    TextEdit::multiline(text)
                        .font(font)
                        .frame(false)
                        .desired_width(edit_w)
                        .hint_text(""),
                );
                changed = resp.changed();
            });
        });
    changed
}
