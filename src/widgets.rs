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

/// Slim, light horizontal scrollbar matching `thin_scroll_area`, floating over
/// the bottom edge so it never squeezes the tab cards' vertical layout.
pub(crate) fn thin_horizontal_scroll<R>(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let orig = ui.style().clone();
    {
        let style = ui.style_mut();
        let scroll = &mut style.spacing.scroll;
        scroll.floating = true;
        scroll.floating_width = 6.0;
        scroll.floating_allocated_width = 0.0;
        scroll.bar_width = 6.0;
        scroll.bar_inner_margin = 2.0;
        scroll.bar_outer_margin = 1.0;
        scroll.handle_min_length = 28.0;
        scroll.foreground_color = true;
        scroll.dormant_handle_opacity = 1.0;
        scroll.active_handle_opacity = 1.0;
        scroll.interact_handle_opacity = 1.0;
        scroll.dormant_background_opacity = 0.0;
        scroll.active_background_opacity = 0.0;
        scroll.interact_background_opacity = 0.0;
        style.visuals.extreme_bg_color = WHITE;
        style.visuals.widgets.inactive.fg_stroke.color = SCROLL_HANDLE;
        style.visuals.widgets.hovered.fg_stroke.color = SCROLL_HANDLE_HOVER;
        style.visuals.widgets.active.fg_stroke.color = SCROLL_HANDLE_ACTIVE;
        style.visuals.widgets.inactive.rounding = Rounding::same(3.0);
        style.visuals.widgets.hovered.rounding = Rounding::same(3.0);
        style.visuals.widgets.active.rounding = Rounding::same(3.0);
    }
    let out = ScrollArea::horizontal()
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

/// Three-dot "more" glyph drawn manually (the CJK fallback font lacks `⋯`).
fn draw_ellipsis(p: &egui::Painter, x: f32, cy: f32) {
    for dx in [0.0, 6.0, 12.0] {
        p.circle_filled(Pos2::new(x + dx, cy), 1.6, FIELD_TEXT);
    }
}

/// Body key/value grid (form-data / x-www-form-urlencoded): checkbox, Key,
/// Value, Description columns with a `⋯` + `Bulk Edit` header action, matching
/// the reference screenshots. Returns `true` when any cell or bulk text changed.
pub(crate) fn draw_key_value_table(
    ui: &mut Ui,
    rows: &mut Vec<KeyValueRow>,
    show_checkbox: bool,
    id_salt: &'static str,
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
    let margin_x = 10.0;
    let header_h = 34.0;
    let row_h = 34.0;
    let checkbox_w = if show_checkbox { 38.0 } else { 0.0 };
    let actions_w = 96.0;
    let inner_w = (w - margin_x * 2.0).max(240.0);
    let start = Pos2::new(ui.cursor().min.x + margin_x, ui.cursor().min.y);
    let x_end = start.x + inner_w;
    let grid_w = inner_w - checkbox_w - actions_w;
    let x_key = start.x + checkbox_w;
    let x_val = x_key + grid_w * 0.355;
    let x_desc = x_val + grid_w * 0.355;
    let x_act = x_end - actions_w;
    let grid = Stroke::new(1.0, BORDER);
    let header_font = FontId::proportional(11.5);
    let header_cy = start.y + header_h / 2.0;

    let action_label = if *bulk_mode {
        "Key-Value Edit"
    } else {
        "Bulk Edit"
    };
    let action_rect = Rect::from_min_max(
        Pos2::new(x_act, start.y),
        Pos2::new(x_end, start.y + header_h),
    );
    let action_resp = ui.interact(
        action_rect,
        ui.id().with((id_salt, "body_bulk_toggle")),
        Sense::click(),
    );
    if action_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if action_resp.clicked() {
        if *bulk_mode {
            *bulk_mode = false;
        } else {
            *bulk_text = crate::request::params_bulk_text(rows);
            *bulk_mode = true;
        }
    }

    let p = ui.painter().clone();
    if *bulk_mode {
        let body_h = ui.available_height().max(120.0);
        let table_rect = Rect::from_min_size(start, Vec2::new(inner_w, header_h + body_h));
        p.rect_stroke(table_rect, Rounding::same(0.0), grid);
        p.hline(start.x..=x_end, start.y + header_h, grid);
        p.vline(x_act, table_rect.y_range(), grid);
        draw_ellipsis(&p, x_act + 14.0, header_cy);
        p.text(
            Pos2::new(x_end - 10.0, header_cy),
            Align2::RIGHT_CENTER,
            action_label,
            header_font,
            ORANGE,
        );
        let body_rect = Rect::from_min_max(
            Pos2::new(start.x + 2.0, start.y + header_h + 2.0),
            Pos2::new(x_end - 2.0, start.y + header_h + body_h - 2.0),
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
            *rows = crate::request::parse_bulk_params(bulk_text);
            changed = true;
        }
        ui.allocate_rect(table_rect, Sense::hover());
        return changed;
    }

    let n = rows.len();
    let table_rect = Rect::from_min_size(
        start,
        Vec2::new(inner_w, header_h + row_h * n as f32),
    );
    // Grid borders: horizontal top/header/row lines and full-height column lines.
    p.hline(start.x..=x_end, start.y, grid);
    p.hline(start.x..=x_end, start.y + header_h, grid);
    for i in 1..n {
        let y = start.y + header_h + i as f32 * row_h;
        p.hline(start.x..=x_end, y, grid);
    }
    for x in [x_key, x_val, x_desc, x_act] {
        p.vline(x, table_rect.y_range(), grid);
    }

    // Header labels and action.
    for (label, x) in [("Key", x_key), ("Value", x_val), ("Description", x_desc)] {
        p.text(
            Pos2::new(x + 10.0, header_cy),
            Align2::LEFT_CENTER,
            label,
            header_font.clone(),
            FIELD_TEXT,
        );
    }
    draw_ellipsis(&p, x_act + 14.0, header_cy);
    p.text(
        Pos2::new(x_end - 10.0, header_cy),
        Align2::RIGHT_CENTER,
        action_label,
        header_font,
        ORANGE,
    );

    for idx in 0..n {
        let row_top = start.y + header_h + idx as f32 * row_h;
        let cy = row_top + row_h / 2.0;
        let r = &mut rows[idx];

        if show_checkbox {
            let cb_rect = Rect::from_center_size(
                Pos2::new(start.x + checkbox_w / 2.0, cy),
                Vec2::new(18.0, 18.0),
            );
            let cb_resp = ui.interact(
                cb_rect,
                ui.id().with((id_salt, "body_row_enabled", idx)),
                Sense::click(),
            );
            if cb_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if cb_resp.clicked() {
                r.enabled = !r.enabled;
                changed = true;
            }
            let row_empty =
                r.key.is_empty() && r.value.is_empty() && r.description.is_empty();
            if !row_empty || cb_resp.hovered() {
                let box_rect = Rect::from_center_size(cb_rect.center(), Vec2::new(14.0, 14.0));
                if r.enabled {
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
        }

        for (field, x0, x1, hint) in [
            (&mut r.key, x_key, x_val, if idx == 0 { "New key" } else { "New key" }),
            (&mut r.value, x_val, x_desc, "Value"),
            (&mut r.description, x_desc, x_act, "Description"),
        ] {
            let cell = Rect::from_min_max(
                Pos2::new(x0 + 2.0, row_top + 2.0),
                Pos2::new(x1 - 2.0, row_top + row_h - 2.0),
            );
            let resp = ui.put(
                cell,
                TextEdit::singleline(field)
                    .hint_text(hint)
                    .font(FontId::proportional(12.0))
                    .text_color(FIELD_TEXT)
                    .frame(false)
                    .margin(egui::Margin::symmetric(8.0, 0.0))
                    .vertical_align(Align::Center),
            );
            if resp.changed() {
                changed = true;
            }
        }
    }

    // Keep one fresh empty row below the last filled row.
    if rows
        .last()
        .map(|r| !r.key.is_empty() || !r.value.is_empty() || !r.description.is_empty())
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
    let w = ui.available_width();
    let origin = ui.cursor().min;
    let p = ui.painter().clone();
    let full = Rect::from_min_size(origin, Vec2::new(w, content_h));
    // Light-blue highlight on the active (last) line, like the reference.
    let active_line = lines.saturating_sub(1);
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(origin.x, origin.y + active_line as f32 * row_h),
            Pos2::new(origin.x + w, origin.y + (active_line + 1) as f32 * row_h),
        ),
        0.0,
        Color32::from_rgb(233, 242, 253),
    );
    p.rect_stroke(full, Rounding::same(0.0), Stroke::new(1.0, BORDER));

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
    ui.allocate_rect(full, Sense::hover());
    changed
}
