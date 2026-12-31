//! Pencari AI Gratis untuk Windows: jendela desktop sekali klik,
//! sidebar + grid kartu Konsep A Radar Oranye. Author: ADHYNFP.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    // Harness non-Windows untuk memeriksa core yang sama.
    let app = pencari_ai_gratis::App::new();
    let snap = pencari_ai_gratis::handle_command(
        &app,
        &serde_json::json!({"cmd": "get_initial"}),
    );
    println!(
        "{} v{} oleh {} — {} penawaran, {} bisa inject, data {} ({})",
        pencari_ai_gratis::APP_NAME,
        pencari_ai_gratis::VERSION,
        pencari_ai_gratis::AUTHOR,
        snap["stats"]["total"],
        snap["stats"]["injectable"],
        snap["generated"].as_str().unwrap_or("-"),
        snap["source_label"].as_str().unwrap_or("-"),
    );
}

#[cfg(windows)]
fn main() {
    windows_app::run();
}

#[cfg(windows)]
mod windows_app {
    use pencari_ai_gratis::{handle_command, App, UI_HTML};
    use std::sync::Arc;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;

    pub fn run() {
        let app = Arc::new(App::new());
        let event_loop = EventLoopBuilder::<String>::with_user_event().build();
        let proxy = event_loop.create_proxy();

        let window = WindowBuilder::new()
            .with_title("Pencari AI Gratis — Radar Provider AI Gratis")
            .with_inner_size(LogicalSize::new(1280.0, 820.0))
            .with_min_inner_size(LogicalSize::new(900.0, 600.0))
            .build(&event_loop)
            .expect("jendela gagal dibuat");

        set_window_icon(&window);

        let app_ipc = app.clone();
        let webview = wry::WebViewBuilder::new()
            .with_html(UI_HTML)
            .with_navigation_handler(|url| {
                // UI lokal saja; link provider dibuka lewat perintah
                // open_url ke browser bawaan, bukan di dalam jendela ini.
                url.starts_with("about:") || url.starts_with("data:")
            })
            .with_ipc_handler(move |req| {
                let body = req.body().clone();
                let app = app_ipc.clone();
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    let parsed: serde_json::Value =
                        serde_json::from_str(&body).unwrap_or(serde_json::json!({}));
                    let id = parsed
                        .get("_id")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let resp = handle_command(&app, &parsed);
                    let script = format!(
                        "window.__pag_callback({}, {})",
                        id,
                        serde_json::to_string(&resp.to_string())
                            .unwrap_or_else(|_| "\"{}\"".into())
                    );
                    let _ = proxy.send_event(script);
                });
            })
            .build(&window)
            .expect("WebView2 gagal dibuat. Pasang Microsoft Edge WebView2 Runtime lalu coba lagi.");

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(script) => {
                    let _ = webview.evaluate_script(&script);
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }
        });
    }

    /// Ikon jendela/taskbar dari resource EXE (ikon radar oranye).
    fn set_window_icon(window: &tao::window::Window) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            LoadIconW, SendMessageW, ICON_BIG, ICON_SMALL, WM_SETICON,
        };
        if let Ok(handle) = window.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                unsafe {
                    let hinstance = GetModuleHandleW(std::ptr::null());
                    let icon = LoadIconW(hinstance, 1 as *const u16);
                    if !icon.is_null() {
                        let hwnd = win32.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                        SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as isize);
                        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon as isize);
                    }
                }
            }
        }
    }
}
