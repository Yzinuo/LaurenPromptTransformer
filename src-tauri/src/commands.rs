use std::sync::Mutex;

use tauri::{AppHandle, Emitter, LogicalSize, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use tauri_plugin_opener::OpenerExt;

use crate::contracts::{
    AppSettings, PrincipleCollection, ProviderStatus, RewriteEngine, RewriteError, RewriteRequest,
    RewriteResult,
};

/// Production shell state backed directly by the real `turing_engine::RewriteEngine`.
pub struct ShellState {
    pub engine: RewriteEngine,
    pub active_hotkey: Mutex<String>,
}

impl Default for ShellState {
    fn default() -> Self {
        let engine = RewriteEngine::new();
        let initial_hotkey = engine.get_settings().hotkey;
        Self {
            engine,
            active_hotkey: Mutex::new(initial_hotkey),
        }
    }
}

impl ShellState {
    pub fn is_pinned(&self) -> bool {
        self.engine.get_settings().pinned
    }

    pub fn toggle_pinned(&self) -> bool {
        let mut settings = self.engine.get_settings();
        settings.pinned = !settings.pinned;
        let next = settings.pinned;
        let _ = self.engine.save_settings(settings);
        next
    }
}

#[tauri::command]
pub async fn rewrite_prompt(
    request: RewriteRequest,
    state: State<'_, ShellState>,
) -> Result<RewriteResult, RewriteError> {
    state.engine.rewrite_prompt(request).await
}

#[tauri::command]
pub async fn detect_providers(state: State<'_, ShellState>) -> Result<Vec<ProviderStatus>, String> {
    Ok(state.engine.detect_providers())
}

#[tauri::command]
pub async fn list_principles(
    state: State<'_, ShellState>,
) -> Result<PrincipleCollection, String> {
    Ok(state.engine.list_principles())
}

#[tauri::command]
pub async fn import_custom_principles(
    json_text: String,
    state: State<'_, ShellState>,
) -> Result<usize, String> {
    state.engine.import_custom_principles(&json_text)
}

#[tauri::command]
pub async fn get_settings(state: State<'_, ShellState>) -> Result<AppSettings, String> {
    Ok(state.engine.get_settings())
}

#[tauri::command]
pub async fn save_settings(
    app: AppHandle,
    settings: AppSettings,
    state: State<'_, ShellState>,
) -> Result<(), String> {
    let new_hotkey = settings.hotkey.trim().to_string();
    if new_hotkey.is_empty() {
        return Err("全局快捷键不能为空。".into());
    }

    let current_hotkey = state
        .active_hotkey
        .lock()
        .map(|h| h.clone())
        .map_err(|_| "读取快捷键状态失败".to_string())?;

    if new_hotkey != current_hotkey {
        let parsed_new: Shortcut = new_hotkey
            .parse()
            .map_err(|_| format!("快捷键格式无效：{}（示例：Alt+Space）", new_hotkey))?;

        if let Ok(parsed_old) = current_hotkey.parse::<Shortcut>() {
            let _ = app.global_shortcut().unregister(parsed_old);
        }

        if let Err(err) = app.global_shortcut().register(parsed_new) {
            if let Ok(parsed_old) = current_hotkey.parse::<Shortcut>() {
                let _ = app.global_shortcut().register(parsed_old);
            }
            return Err(format!("全局快捷键 {} 注册冲突：{}", new_hotkey, err));
        }

        if let Ok(mut guard) = state.active_hotkey.lock() {
            *guard = new_hotkey;
        }
    }

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(settings.pinned);
    }

    state.engine.save_settings(settings)?;
    Ok(())
}

#[tauri::command]
pub async fn list_history(state: State<'_, ShellState>) -> Result<Vec<RewriteResult>, String> {
    Ok(state.engine.list_history())
}

#[tauri::command]
pub async fn clear_history(state: State<'_, ShellState>) -> Result<(), String> {
    state.engine.clear_history()
}

#[tauri::command]
pub async fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("仅允许打开 http:// 或 https:// 外部链接。".into());
    }
    app.opener()
        .open_url(trimmed, None::<&str>)
        .map_err(|e| format!("无法打开外部浏览器链接：{}", e))
}

#[tauri::command]
pub async fn resize_window_height(app: AppHandle, height: u32) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };

    let max_height = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| {
            let scale = monitor.scale_factor();
            ((monitor.size().height as f64 / scale) * 0.82) as u32
        })
        .unwrap_or(680)
        .clamp(360, 760);

    let clamped = height.clamp(220, max_height);
    window
        .set_size(LogicalSize::new(540.0, clamped as f64))
        .map_err(|e| format!("调整窗口高度失败：{}", e))
}

#[tauri::command]
pub async fn set_window_pinned(
    app: AppHandle,
    pinned: bool,
    state: State<'_, ShellState>,
) -> Result<(), String> {
    let mut settings = state.engine.get_settings();
    settings.pinned = pinned;
    state.engine.save_settings(settings)?;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(pinned);
    }
    let _ = app.emit("pin-state-changed", pinned);
    Ok(())
}
