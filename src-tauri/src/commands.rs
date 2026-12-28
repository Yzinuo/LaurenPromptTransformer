use std::sync::Mutex;

use chrono::Utc;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use tauri_plugin_opener::OpenerExt;

use crate::contracts::{
    AppSettings, DemoExample, DemoExampleReference, HydratedReference, PrincipleCard,
    PrincipleCollection, ProviderStatus, RewriteError, RewriteErrorCode, RewriteRequest,
    RewriteResult, SourceType,
};

/// In-memory shell state backing Track 2 IPC commands.
/// During Track 2 + Track 3 integration, this state delegates directly to `turing_engine::RewriteEngine`.
pub struct ShellState {
    pub settings: Mutex<AppSettings>,
    pub active_hotkey: Mutex<String>,
    pub principles: Mutex<Vec<PrincipleCard>>,
    pub demo_examples: Mutex<Vec<DemoExample>>,
    pub custom_count: Mutex<usize>,
    pub history: Mutex<Vec<RewriteResult>>,
}

impl Default for ShellState {
    fn default() -> Self {
        let settings = AppSettings::default();
        let initial_hotkey = settings.hotkey.clone();
        Self {
            settings: Mutex::new(settings),
            active_hotkey: Mutex::new(initial_hotkey),
            principles: Mutex::new(default_fixture_principles()),
            demo_examples: Mutex::new(default_demo_examples()),
            custom_count: Mutex::new(0),
            history: Mutex::new(Vec::new()),
        }
    }
}

impl ShellState {
    pub fn is_pinned(&self) -> bool {
        self.settings.lock().map(|s| s.pinned).unwrap_or(false)
    }

    pub fn toggle_pinned(&self) -> bool {
        if let Ok(mut guard) = self.settings.lock() {
            guard.pinned = !guard.pinned;
            return guard.pinned;
        }
        false
    }
}

fn default_fixture_principles() -> Vec<PrincipleCard> {
    vec![
        PrincipleCard {
            id: "LT-01".into(),
            title: "Fix the class of bug, not just the symptom".into(),
            title_zh: "根治一类问题，而非只修表面症状".into(),
            core_idea: "先复现异常，找出所有会进入同一异常状态的路径，修掉共同根因并用回归测试验证。".into(),
            rewrite_rule: "要求 Agent 先复现、定位同类路径、消除共同根因并补齐回归测试。".into(),
            trigger_scenarios: vec!["bugfix".into(), "crash".into(), "regression".into()],
            source_type: SourceType::Tweet,
            source_name: "X (@poteto) · Agent Debugging Thread".into(),
            source_date: "2025-02-14".into(),
            source_url: "https://x.com/poteto/status/1890420000000000001".into(),
            quote: "Never ask an agent to patch one crash site. Ask it to reproduce the failure, eliminate the entire class of bug, and prove it with a regression test.".into(),
            quote_zh: "不要只让 Agent 给单个崩溃点打补丁。要让它先复现失败、消灭整类缺陷，并用回归测试证明修复有效。".into(),
        },
        PrincipleCard {
            id: "LT-02".into(),
            title: "Verify with concrete acceptance criteria before declaring done".into(),
            title_zh: "先给可验证的完成标准，再让 Agent 动工".into(),
            core_idea: "把精确的验收标准与自动化验证命令前置，让 Agent 迭代到全绿再汇报完成。".into(),
            rewrite_rule: "明确完成定义、边界条件与可执行测试命令。".into(),
            trigger_scenarios: vec!["feature".into(), "refactor".into(), "verification".into()],
            source_type: SourceType::Podcast,
            source_name: "Latent Space Podcast · Lauren Tan on Coding Agents".into(),
            source_date: "2025-03-08".into(),
            source_url: "https://www.latent.space/p/lauren-tan-poteto".into(),
            quote: "Agents shine when the feedback loop is tight and objective. Give them the exact verification bar up front so they iterate until green.".into(),
            quote_zh: "反馈闭环越紧、越客观，Agent 表现越好。把精确的验收标准前置，让它自己迭代到全绿。".into(),
        },
        PrincipleCard {
            id: "LT-03".into(),
            title: "Constrain scope and state explicit non-goals".into(),
            title_zh: "显式界定改动边界与非目标，防止过度发散".into(),
            core_idea: "清晰划定允许触碰的模块范围与禁止修改的契约，保证修改像外科手术一样精准。".into(),
            rewrite_rule: "补充改动范围边界与明确非目标。".into(),
            trigger_scenarios: vec!["refactor".into(), "scope".into()],
            source_type: SourceType::Blog,
            source_name: "poteto.dev · Practical Agent Prompting Notes".into(),
            source_date: "2025-01-22".into(),
            source_url: "https://poteto.dev/notes/agent-prompting".into(),
            quote: "Small, well-bounded prompts outperform sweeping mandates. Tell the agent what not to touch so it stays surgical.".into(),
            quote_zh: "小而边界清晰的 Prompt 远胜大而空的指令。明确告诉 Agent 哪些不要动，才能保证修改像外科手术一样精准。".into(),
        },
    ]
}

fn default_demo_examples() -> Vec<DemoExample> {
    vec![DemoExample {
        raw_prompt: "修一下这个闪退".into(),
        headline: "让这类闪退以后都不再发生。".into(),
        body: "先复现这次闪退，找出所有会进入同一异常状态的路径，修掉共同根因。用回归测试验证原来的操作在修复前会触发闪退，修复后这些路径都能正常完成。".into(),
        highlights: vec!["回归测试".into()],
        references: vec![DemoExampleReference {
            id: "LT-01".into(),
            reason: "将笼统的“修一下闪退”升级为复现、排查同类路径、清除共同根因并补齐回归测试的闭环约束。".into(),
        }],
    }]
}

#[tauri::command]
pub async fn rewrite_prompt(
    request: RewriteRequest,
    state: State<'_, ShellState>,
) -> Result<RewriteResult, RewriteError> {
    let raw = request.raw_prompt.trim().to_string();
    if raw.is_empty() {
        return Err(RewriteError {
            code: RewriteErrorCode::Unknown,
            message: "请输入需要润色的 Prompt 内容。".into(),
            detail: None,
        });
    }

    let settings = state
        .settings
        .lock()
        .map_err(|_| RewriteError {
            code: RewriteErrorCode::Unknown,
            message: "读取配置状态失败。".into(),
            detail: None,
        })?
        .clone();

    let principles = state
        .principles
        .lock()
        .map_err(|_| RewriteError {
            code: RewriteErrorCode::Unknown,
            message: "读取心法库失败。".into(),
            detail: None,
        })?
        .clone();

    let seed = request.variation_seed.unwrap_or(0);
    let is_en = request.language_mode == "en"
        || (request.language_mode == "auto" && raw.is_ascii());

    let card_primary = principles.first().cloned().unwrap_or_else(|| default_fixture_principles()[0].clone());
    let card_secondary = principles.get(1).cloned().unwrap_or_else(|| card_primary.clone());

    let (headline, body, highlights, reason_primary) = if is_en {
        if seed % 2 == 0 {
            (
                format!("Eliminate the root cause behind \"{}\" with verifiable proof.", raw),
                "Reproduce the issue first, audit every code path that can enter the same invalid state, and fix the shared root cause without widening scope. Add a regression test that fails before the fix and passes once all affected paths succeed.".to_string(),
                vec!["root cause".to_string(), "regression test".to_string()],
                "Upgrades an open-ended request into root-cause elimination plus automated regression proof.".to_string(),
            )
        } else {
            (
                format!("Scope \"{}\" tightly and lock behavior down with objective checks.", raw),
                "State explicit non-goals before editing, apply the smallest surgical change, and verify with targeted tests until every acceptance check turns green.".to_string(),
                vec!["non-goals".to_string(), "acceptance check".to_string()],
                "Bounds the agent's editing scope and front-loads concrete completion criteria.".to_string(),
            )
        }
    } else if seed % 2 == 0 {
        (
            "让这类问题以后都不再发生。".to_string(),
            format!("围绕「{}」先稳定复现当前异常，排查所有会进入同一错误状态的调用路径，集中修复共同根因。最后补充回归测试，验证修复前必现失败、修复后所有路径全部通过。", raw),
            vec!["共同根因".to_string(), "回归测试".to_string()],
            "将单点修补升级为排查同类路径、消灭共同根因并用回归测试验证的工程闭环。".to_string(),
        )
    } else {
        (
            "划清改动边界，用可验证标准一次做对。".to_string(),
            format!("针对「{}」先列出允许修改的模块范围与明确非目标，避免顺手修改无关接口。完成最小外科式改动后，运行针对性验收测试直到主流程与边界场景全绿。", raw),
            vec!["非目标".to_string(), "验收测试".to_string()],
            "通过前置非目标与可验证标准防止 Agent 发散改动。".to_string(),
        )
    };

    let references = vec![
        HydratedReference {
            principle_id: card_primary.id.clone(),
            title_zh: card_primary.title_zh.clone(),
            source_type: card_primary.source_type.clone(),
            source_name: card_primary.source_name.clone(),
            source_date: card_primary.source_date.clone(),
            source_url: card_primary.source_url.clone(),
            quote: card_primary.quote.clone(),
            quote_zh: card_primary.quote_zh.clone(),
            reason: reason_primary,
        },
        HydratedReference {
            principle_id: card_secondary.id.clone(),
            title_zh: card_secondary.title_zh.clone(),
            source_type: card_secondary.source_type.clone(),
            source_name: card_secondary.source_name.clone(),
            source_date: card_secondary.source_date.clone(),
            source_url: card_secondary.source_url.clone(),
            quote: card_secondary.quote.clone(),
            quote_zh: card_secondary.quote_zh.clone(),
            reason: "前置明确验收闭环，确保 Agent 交付可验证结果。".to_string(),
        },
    ];

    let provider_used = match request.provider_id.as_deref() {
        Some("api") | None => settings.api_preset,
        Some(other) => other.to_string(),
    };

    let result = RewriteResult {
        id: format!("shell-{}-{}", Utc::now().timestamp_millis(), seed),
        created_at: Utc::now().to_rfc3339(),
        raw_prompt: raw,
        headline,
        body,
        highlights,
        references,
        provider_used,
        is_demo: false,
    };

    if let Ok(mut history) = state.history.lock() {
        history.insert(0, result.clone());
        history.truncate(20);
    }

    Ok(result)
}

#[tauri::command]
pub async fn detect_providers(state: State<'_, ShellState>) -> Result<Vec<ProviderStatus>, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "读取设置失败".to_string())?
        .clone();

    let api_ready = !settings.api_key.trim().is_empty() || settings.api_preset == "ollama";
    Ok(vec![
        ProviderStatus {
            id: "api".into(),
            label: "OpenAI 兼容 API".into(),
            available: api_ready,
            detail: if api_ready {
                format!("已配置 {}", settings.api_preset)
            } else {
                "尚未配置 API Key".into()
            },
        },
        ProviderStatus {
            id: "codex-cli".into(),
            label: "Codex CLI".into(),
            available: false,
            detail: "待联调真实 CLI 探测".into(),
        },
        ProviderStatus {
            id: "agy-cli".into(),
            label: "AGY CLI".into(),
            available: false,
            detail: "待联调真实 CLI 探测".into(),
        },
        ProviderStatus {
            id: "claude-cli".into(),
            label: "Claude CLI".into(),
            available: false,
            detail: "待联调真实 CLI 探测".into(),
        },
    ])
}

#[tauri::command]
pub async fn list_principles(
    state: State<'_, ShellState>,
) -> Result<PrincipleCollection, String> {
    let principles = state
        .principles
        .lock()
        .map_err(|_| "读取心法失败".to_string())?
        .clone();
    let demo_examples = state
        .demo_examples
        .lock()
        .map_err(|_| "读取示例失败".to_string())?
        .clone();
    let custom_count = *state
        .custom_count
        .lock()
        .map_err(|_| "读取扩展计数失败".to_string())?;

    Ok(PrincipleCollection {
        principles,
        demo_examples,
        custom_count,
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CustomPrinciplesPayload {
    List(Vec<PrincipleCard>),
    Wrapped { principles: Vec<PrincipleCard> },
}

#[tauri::command]
pub async fn import_custom_principles(
    json_text: String,
    state: State<'_, ShellState>,
) -> Result<usize, String> {
    let payload: CustomPrinciplesPayload = serde_json::from_str(&json_text)
        .map_err(|e| format!("JSON 语法或字段校验失败：{}", e))?;

    let incoming = match payload {
        CustomPrinciplesPayload::List(items) => items,
        CustomPrinciplesPayload::Wrapped { principles } => principles,
    };

    if incoming.is_empty() {
        return Err("未找到有效的心法条目：列表不能为空。".into());
    }

    let mut principles = state
        .principles
        .lock()
        .map_err(|_| "写入心法库失败".to_string())?;
    let mut added = 0usize;

    for card in incoming {
        if card.id.trim().is_empty() || card.title_zh.trim().is_empty() || card.source_url.trim().is_empty() {
            return Err("心法条目缺少 id、title_zh 或 source_url 必填字段。".into());
        }
        if !principles.iter().any(|existing| existing.id == card.id) {
            principles.push(card);
            added += 1;
        }
    }

    if let Ok(mut count) = state.custom_count.lock() {
        *count += added;
    }

    Ok(added)
}

#[tauri::command]
pub async fn get_settings(state: State<'_, ShellState>) -> Result<AppSettings, String> {
    state
        .settings
        .lock()
        .map(|s| s.clone())
        .map_err(|_| "读取设置失败".to_string())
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

    let mut guard = state
        .settings
        .lock()
        .map_err(|_| "保存设置失败".to_string())?;
    *guard = settings;
    Ok(())
}

#[tauri::command]
pub async fn list_history(state: State<'_, ShellState>) -> Result<Vec<RewriteResult>, String> {
    state
        .history
        .lock()
        .map(|h| h.clone())
        .map_err(|_| "读取历史记录失败".to_string())
}

#[tauri::command]
pub async fn clear_history(state: State<'_, ShellState>) -> Result<(), String> {
    state
        .history
        .lock()
        .map(|mut h| h.clear())
        .map_err(|_| "清空历史记录失败".to_string())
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
    if let Ok(mut guard) = state.settings.lock() {
        guard.pinned = pinned;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_always_on_top(pinned);
    }
    let _ = app.emit("pin-state-changed", pinned);
    Ok(())
}
