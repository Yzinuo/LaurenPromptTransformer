mod commands;
mod contracts;

use commands::ShellState;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

fn show_and_focus_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let _ = app.emit("focus-prompt-input", ());
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            show_and_focus_main(app);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ShellState::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_main_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            // Apply Windows Acrylic frosted glass vibrancy and persisted pin state on main window
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    let _ = window_vibrancy::apply_acrylic(&window, Some((28, 24, 34, 175)));
                }

                let initial_pinned = app.state::<ShellState>().is_pinned();
                if initial_pinned {
                    let _ = window.set_always_on_top(true);
                }

                // Auto-hide when unfocused unless pinned
                let app_handle = app.handle().clone();
                let win_clone = window.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let pinned = app_handle.state::<ShellState>().is_pinned();
                        if !pinned {
                            let _ = win_clone.hide();
                        }
                    }
                });
            }

            // Register default global shortcut (Alt+Space)
            let initial_hotkey = app
                .state::<ShellState>()
                .active_hotkey
                .lock()
                .map(|s| s.clone())
                .unwrap_or_else(|_| "Alt+Space".to_string());
            if let Ok(shortcut) = initial_hotkey.parse::<Shortcut>() {
                let _ = app.global_shortcut().register(shortcut);
            }

            // Build system tray menu
            let toggle_item =
                MenuItem::with_id(app, "toggle", "显示 / 隐藏卡片", true, None::<&str>)?;
            let pin_item =
                MenuItem::with_id(app, "toggle_pin", "切换钉住悬浮", true, None::<&str>)?;
            let settings_item =
                MenuItem::with_id(app, "open_settings", "打开设置", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出程序", true, None::<&str>)?;

            let menu =
                Menu::with_items(app, &[&toggle_item, &pin_item, &settings_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .tooltip("九维图灵 · Prompt 润色器")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_main_window(app),
                    "toggle_pin" => {
                        let pinned = app.state::<ShellState>().toggle_pinned();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.set_always_on_top(pinned);
                        }
                        let _ = app.emit("pin-state-changed", pinned);
                    }
                    "open_settings" => {
                        show_and_focus_main(app);
                        let _ = app.emit("tray-open-settings", ());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::rewrite_prompt,
            commands::detect_providers,
            commands::list_principles,
            commands::import_custom_principles,
            commands::get_settings,
            commands::save_settings,
            commands::list_history,
            commands::clear_history,
            commands::open_external_url,
            commands::resize_window_height,
            commands::set_window_pinned,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 九维图灵 · Prompt 润色器");
}
