use egui::{text::LayoutJob, Color32, FontId, TextFormat};

pub const ORANGE: Color32 = Color32::from_rgb(255, 108, 55);
pub const ORANGE_DARK: Color32 = Color32::from_rgb(232, 88, 36);
pub const DARK_BAR: Color32 = Color32::from_rgb(30, 30, 30);
pub const DARK_BTN: Color32 = Color32::from_rgb(64, 64, 64);
pub const DARK_BTN_HOVER: Color32 = Color32::from_rgb(82, 82, 82);
pub const BLUE: Color32 = Color32::from_rgb(33, 150, 243);
pub const BLUE_HOVER: Color32 = Color32::from_rgb(25, 134, 222);
pub const TEXT: Color32 = Color32::from_rgb(51, 51, 51);
pub const TEXT_LIGHT: Color32 = Color32::from_rgb(140, 140, 140);
pub const FIELD_TEXT: Color32 = Color32::from_rgb(80, 80, 80);
pub const MUTED: Color32 = Color32::from_rgb(117, 117, 117);
pub const BORDER: Color32 = Color32::from_rgb(229, 229, 229);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(210, 210, 210);
pub const LIGHT_FILL: Color32 = Color32::from_rgb(242, 242, 242);
pub const LIGHT_FILL_HOVER: Color32 = Color32::from_rgb(232, 232, 232);
pub const CONTROL_FILL: Color32 = Color32::from_rgb(236, 236, 236);
pub const ICON_GRAY: Color32 = Color32::from_rgb(128, 128, 128);
pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
pub const SELECTED_ROW: Color32 = Color32::from_rgb(235, 244, 255);
pub const GREEN: Color32 = Color32::from_rgb(16, 158, 93);
pub const RED: Color32 = Color32::from_rgb(219, 68, 68);
pub const CODE_KEY: Color32 = Color32::from_rgb(11, 92, 174);
pub const CODE_STRING: Color32 = Color32::from_rgb(124, 58, 237);
pub const CODE_NUMBER: Color32 = Color32::from_rgb(22, 128, 62);
pub const CODE_LITERAL: Color32 = Color32::from_rgb(207, 34, 46);
pub const CODE_PUNCT: Color32 = Color32::from_rgb(64, 64, 64);

// Thin, light scrollbar colours (handle, hover, drag).
pub const SCROLL_HANDLE: Color32 = Color32::from_rgb(166, 166, 166);
pub const SCROLL_HANDLE_HOVER: Color32 = Color32::from_rgb(140, 140, 140);
pub const SCROLL_HANDLE_ACTIVE: Color32 = Color32::from_rgb(120, 120, 120);

pub fn code_font() -> FontId {
    FontId::monospace(13.0)
}

pub fn ui_font() -> FontId {
    FontId::proportional(13.0)
}

/// Font used only for the Body radio labels (`form-data`, `x-www-form-urlencoded`, ...).
/// Segoe UI's lowercase `f` matches the Postman reference instead of reading as `F`.
pub fn body_radio_font() -> FontId {
    FontId::new(12.0, egui::FontFamily::Name("BodyFont".into()))
}

/// Build a syntax-highlighted layout job for JSON (falls back gracefully for plain text).
pub fn highlighted_code(text: &str, is_json: bool) -> LayoutJob {
    let font = code_font();
    let mut job = LayoutJob::default();
    if !is_json {
        job.append(text, 0.0, TextFormat::simple(font, TEXT));
        return job;
    }

    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let ch = bytes[i] as char;
        if ch == '"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i = (i + 2).min(len);
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            // Look ahead to see if this string is a JSON object key.
            let mut j = i;
            while j < len && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            let is_key = j < len && bytes[j] == b':';
            let color = if is_key { CODE_KEY } else { CODE_STRING };
            job.append(
                &text[start..i],
                0.0,
                TextFormat::simple(font.clone(), color),
            );
        } else if ch.is_ascii_digit() || ch == '-' {
            let start = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_digit()
                    || matches!(bytes[i], b'.' | b'e' | b'E' | b'+' | b'-'))
            {
                i += 1;
            }
            job.append(
                &text[start..i],
                0.0,
                TextFormat::simple(font.clone(), CODE_NUMBER),
            );
        } else if text[i..].starts_with("true")
            || text[i..].starts_with("false")
            || text[i..].starts_with("null")
        {
            let word = if text[i..].starts_with("true") {
                "true"
            } else if text[i..].starts_with("false") {
                "false"
            } else {
                "null"
            };
            i += word.len();
            job.append(word, 0.0, TextFormat::simple(font.clone(), CODE_LITERAL));
        } else {
            let start = i;
            i += 1;
            job.append(
                &text[start..i],
                0.0,
                TextFormat::simple(font.clone(), CODE_PUNCT),
            );
        }
    }
    job
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    // Segoe UI is used only for the Body radio labels: egui's bundled
    // Ubuntu-Light lowercase 'f' reads like uppercase 'F' at 12px, while
    // Segoe UI matches the Postman reference. Keeping it in a dedicated
    // family leaves every other UI font and size untouched.
    let mut body_family = Vec::new();
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        fonts
            .font_data
            .insert("BodyFont".to_owned(), egui::FontData::from_owned(bytes));
        body_family.push("BodyFont".to_owned());
    }
    body_family.push("Ubuntu-Light".to_owned()); // fallback bundled with egui
    fonts
        .families
        .insert(egui::FontFamily::Name("BodyFont".into()), body_family);
    // Use the first available CJK font on the machine so Chinese text renders
    // even if DengXian is not installed (e.g. on a fresh Windows install).
    const CANDIDATES: [&str; 5] = [
        "C:/Windows/Fonts/Deng.ttf",
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/msyh.ttf",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/simsun.ttc",
    ];
    for path in CANDIDATES {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        fonts
            .font_data
            .insert("CJK".to_owned(), egui::FontData::from_owned(bytes));
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .push("CJK".to_owned());
        fonts
            .families
            .get_mut(&egui::FontFamily::Monospace)
            .unwrap()
            .push("CJK".to_owned());
        break;
    }
    ctx.set_fonts(fonts);
}

pub fn postman_icon() -> egui::IconData {
    let size = 32;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let (r, g, b, a) = if dist <= 14.0 {
                // Orange circle with a lighter inner ring, mimicking the Postman logo.
                if dist < 7.0 {
                    (255, 255, 255, 255)
                } else if dist < 9.5 {
                    (255, 108, 55, 255)
                } else {
                    (232, 78, 36, 255)
                }
            } else {
                (0, 0, 0, 0)
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}
