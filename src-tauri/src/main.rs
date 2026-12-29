//! Multi-Chat desktop app: a thin Tauri shell around `multichat-core`.
//!
//! On start it launches the built-in server (chat, OBS overlay, theme editor)
//! and opens a window on it. The window shows exactly the page OBS uses, so
//! everything is plain HTML/CSS/JS from `public/` — no separate desktop UI.
//!
//! Command line: `multi-chat [--virtual] [--port=41414] [--data-dir=<path>]`

// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn open_external_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn should_minimize_to_tray(app: &AppHandle) -> bool {
    app.try_state::<Mutex<multichat_core::RunningServer>>()
        .and_then(|state| state.lock().ok().map(|server| server.minimize_to_tray()))
        .unwrap_or(false)
}

fn main() {
    let opts = multichat_core::Options::from_args(std::env::args().skip(1));

    tauri::Builder::default()
        // A second launch focuses the existing window instead of fighting over the port.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .setup(move |app| {
            let show_item = MenuItem::with_id(app, "show", "Show Multi-Chat", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray = TrayIconBuilder::with_id("main-tray")
                .menu(&tray_menu)
                .tooltip("Multi-Chat")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_main_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon().cloned() {
                tray = tray.icon(icon);
            }
            let _tray = tray.build(app)?;

            let started = tauri::async_runtime::block_on(multichat_core::start(opts.clone()));
            let builder = match started {
                Ok(server) => {
                    let url: tauri::Url = format!("{}/?app=1", server.url).parse()?;
                    app.manage(Mutex::new(server)); // keeps theme hot reload alive
                    WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                }
                Err(e) => {
                    let message = serde_json::to_string(&format!("{e:#}"))?;
                    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                        .initialization_script(format!("window.__STARTUP_ERROR__ = {message};"))
                }
            };
            let window = builder
                .title("Multi-Chat")
                .inner_size(1100.0, 750.0)
                .min_inner_size(360.0, 300.0)
                .on_navigation(|url| {
                    // Open external links (e.g. GitHub release downloads) in the system browser.
                    if matches!(url.scheme(), "http" | "https")
                        && !matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "::1"))
                    {
                        open_external_url(url.as_str());
                        return false;
                    }
                    true
                })
                .build()?;

            let app_handle = app.handle().clone();
            let win_for_events = window.clone();
            window.on_window_event(move |event| match event {
                WindowEvent::CloseRequested { api, .. } => {
                    if should_minimize_to_tray(&app_handle) {
                        api.prevent_close();
                        let _ = win_for_events.hide();
                    }
                }
                WindowEvent::Resized(_) => {
                    if should_minimize_to_tray(&app_handle) && win_for_events.is_minimized().unwrap_or(false) {
                        let _ = win_for_events.hide();
                    }
                }
                _ => {}
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Multi-Chat");
}
