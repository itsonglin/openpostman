// Release builds use the Windows GUI subsystem so no console window pops up.
// Debug builds keep the console for panic messages and log output.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dialog;
mod http_client;
mod icons;
mod models;
mod request;
mod response;
mod response_pane;
mod sidebar;
mod statusbar;
mod theme;
mod topbar;
mod widgets;

use std::io::Write;
use std::path::PathBuf;

/// Environment variable used when re-launching ourselves with another renderer.
const RENDERER_ENV: &str = "OPEN_POSTMAN_RENDERER";

fn main() {
    install_panic_hook();

    let requested = std::env::var(RENDERER_ENV).unwrap_or_default();
    // First attempt: OpenGL (glow), the historical default.
    // If an explicit renderer was requested we never fall back (avoids loops).
    let (renderer, allow_fallback) = match requested.as_str() {
        "wgpu" => (eframe::Renderer::Wgpu, false),
        "glow" => (eframe::Renderer::Glow, false),
        _ => (eframe::Renderer::Glow, true),
    };

    match run_app(renderer) {
        Ok(()) => {}
        Err(err) => {
            log_line(&format!("renderer {requested:?} failed: {err}"));
            if allow_fallback {
                // OpenGL is unavailable or too old (common on RDP sessions, VMs and
                // machines running the Microsoft Basic Display Adapter). Re-launch
                // ourselves in a fresh process using the DirectX (wgpu) renderer.
                match relaunch_with_wgpu() {
                    Ok(()) => return,
                    Err(spawn_err) => {
                        report_fatal(&format!(
                            "OpenGL 渲染启动失败：{err}\n\n使用 DirectX 重试也失败：{spawn_err}"
                        ));
                        std::process::exit(1);
                    }
                }
            }
            report_fatal(&format!("渲染后端 {requested:?} 启动失败：{err}"));
            std::process::exit(1);
        }
    }
}

fn run_app(renderer: eframe::Renderer) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1290.0, 800.0])
            .with_min_inner_size([960.0, 620.0])
            .with_icon(theme::postman_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Postman",
        options,
        Box::new(|cc| {
            let ctx = &cc.egui_ctx;
            theme::setup_fonts(ctx);
            let mut style = (*ctx.style()).clone();
            style.visuals.window_fill = theme::WHITE;
            style.visuals.panel_fill = theme::WHITE;
            style.visuals.extreme_bg_color = theme::LIGHT_FILL;
            style.visuals.widgets.noninteractive.bg_fill = theme::LIGHT_FILL;
            style.visuals.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0, theme::BORDER);
            style.visuals.widgets.inactive.bg_fill = theme::LIGHT_FILL;
            style.visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0, theme::BORDER_STRONG);
            style.visuals.widgets.hovered.bg_fill = theme::LIGHT_FILL_HOVER;
            style.visuals.widgets.hovered.bg_stroke =
                egui::Stroke::new(1.0, theme::BORDER_STRONG);
            style.visuals.widgets.active.bg_fill = theme::LIGHT_FILL_HOVER;
            style.visuals.widgets.active.bg_stroke =
                egui::Stroke::new(1.0, theme::ORANGE);
            style.visuals.selection.bg_fill = theme::SELECTED_ROW;
            style.visuals.selection.stroke = egui::Stroke::new(1.0, theme::BLUE);
            style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(2.0);
            style.visuals.widgets.inactive.rounding = egui::Rounding::same(2.0);
            style.visuals.widgets.hovered.rounding = egui::Rounding::same(2.0);
            style.visuals.widgets.active.rounding = egui::Rounding::same(2.0);
            style.spacing.item_spacing = egui::vec2(6.0, 4.0);
            ctx.set_style(style);
            Ok(Box::new(app::PostmanApp::new()))
        }),
    )
}

/// Start a detached copy of this executable that uses the wgpu (DirectX) renderer.
fn relaunch_with_wgpu() -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    std::process::Command::new(exe)
        .env(RENDERER_ENV, "wgpu")
        .spawn()
        .map(|_| ())
}

/// Show a native error dialog and write the same text to the log file.
/// The release build has no console, so without this a startup failure looks
/// like "nothing happened" when the exe is double-clicked.
fn report_fatal(message: &str) {
    let log_path = log_line(message);
    let body = match log_path {
        Some(path) => format!("{message}\n\n日志文件：{}", path.display()),
        None => message.to_string(),
    };
    show_error_box("Postman - 启动失败", &body);
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let message = format!("程序内部错误：\n{info}");
        report_fatal(&message);
    }));
}

/// Append a line with a local timestamp to `%APPDATA%/open_postman/app.log`.
fn log_line(message: &str) -> Option<PathBuf> {
    let dir = std::env::var("APPDATA")
        .ok()
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("open_postman");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("app.log");
    let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "[{stamp}] {message}");
        Some(path)
    } else {
        None
    }
}

#[cfg(windows)]
fn show_error_box(title: &str, message: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(hwnd: isize, text: *const u16, caption: *const u16, utype: u32) -> i32;
    }
    const MB_OK: u32 = 0x0;
    const MB_ICONERROR: u32 = 0x10;
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let caption: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            0,
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_error_box(_title: &str, message: &str) {
    eprintln!("{message}");
}
