use async_trait::async_trait;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use turing_engine::{
    ApiPreset, AppSettings, LanguageMode, ProviderId, ProviderOutput, ProviderPrompt,
    RewriteEngine, RewriteError, RewriteProvider, RewriteRequest, SourceType,
};

struct NumberedStubProvider {
    counter: AtomicUsize,
}

impl NumberedStubProvider {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            counter: AtomicUsize::new(0),
        })
    }
}

#[async_trait]
impl RewriteProvider for NumberedStubProvider {
    async fn complete(&self, _prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError> {
        let n = self.counter.fetch_add(1, Ordering::SeqCst) + 1;
        let raw_text = format!(
            r#"{{"headline":"Prompt #{n}","body":"Detailed body #{n} with 回归测试.","highlights":["回归测试"],"references":[{{"id":"LT-01","reason":"reason #{n}"}}]}}"#
        );
        Ok(ProviderOutput {
            raw_text,
            provider_used: "deepseek".to_string(),
        })
    }
}

struct CustomRefStubProvider {
    recorded_system: Arc<Mutex<String>>,
}

#[async_trait]
impl RewriteProvider for CustomRefStubProvider {
    async fn complete(&self, prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError> {
        *self.recorded_system.lock().unwrap() = prompt.system_prompt.clone();
        Ok(ProviderOutput {
            raw_text: r#"{"headline":"按自定义心法改写。","body":"补充边界断言与错误码测试。","highlights":["边界断言"],"references":[{"id":"CUSTOM-99","reason":"命中自定义心法"}]}"#.to_string(),
            provider_used: "deepseek".to_string(),
        })
    }
}

#[test]
fn settings_round_trip_persists_across_engine_restarts_atomically() {
    let dir = tempdir().unwrap();
    let engine1 = RewriteEngine::with_storage_dir(dir.path().to_path_buf());

    let expected = AppSettings {
        active_provider: ProviderId::AgyCli,
        api_preset: ApiPreset::Siliconflow,
        api_base_url: "https://api.siliconflow.cn/v1".into(),
        api_key: "sk-persisted-key".into(),
        api_model: "deepseek-ai/DeepSeek-V3".into(),
        cli_timeout_sec: 60,
        language_mode: LanguageMode::En,
        hotkey: "Ctrl+Shift+P".into(),
        pinned: true,
    };

    engine1.save_settings(expected.clone()).unwrap();

    // Ensure no leftover .tmp files remain after atomic rename
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().to_string();
        assert!(
            !name.ends_with(".tmp"),
            "atomic write must not leave leftover temp file: {name}"
        );
    }

    let engine2 = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    assert_eq!(engine2.get_settings(), expected);
}

#[tokio::test]
async fn history_persists_newest_first_caps_at_20_and_clears_cleanly() {
    let dir = tempdir().unwrap();
    let provider = NumberedStubProvider::new();
    let engine = RewriteEngine::with_provider_override(dir.path().to_path_buf(), provider);

    for i in 1..=25 {
        engine
            .rewrite_prompt(RewriteRequest {
                raw_prompt: format!("raw #{i}"),
                language_mode: LanguageMode::Zh,
                provider_id: None,
                variation_seed: None,
            })
            .await
            .unwrap();
    }

    let history = engine.list_history();
    assert_eq!(history.len(), 20, "history must auto-truncate to 20 items");
    assert_eq!(history[0].headline, "Prompt #25", "newest must be first");
    assert_eq!(history[19].headline, "Prompt #6", "oldest 5 must be evicted");

    // Verify persistence across engine restart
    let restarted = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    let persisted = restarted.list_history();
    assert_eq!(persisted.len(), 20);
    assert_eq!(persisted[0].headline, "Prompt #25");
    assert_eq!(persisted[19].headline, "Prompt #6");

    // Clear history and verify persisted empty state
    restarted.clear_history().unwrap();
    assert!(restarted.list_history().is_empty());

    let restarted_again = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    assert!(restarted_again.list_history().is_empty());
}

#[tokio::test]
async fn imported_custom_principles_persist_and_participate_in_rewrite_hydration() {
    let dir = tempdir().unwrap();
    let engine1 = RewriteEngine::with_storage_dir(dir.path().to_path_buf());

    let custom_json = r#"[
      {
        "id": "CUSTOM-99",
        "title": "Assert every error contract explicitly",
        "title_zh": "显式断言每条错误契约",
        "core_idea": "Every error code path needs a negative test.",
        "rewrite_rule": "Include negative test cases and exact error codes.",
        "trigger_scenarios": ["testing", "errors"],
        "source_type": "blog",
        "source_name": "Custom Engineering Handbook",
        "source_date": "2026-03-15",
        "source_url": "https://example.com/custom-99",
        "quote": "Test the unhappy paths first.",
        "quote_zh": "先测异常路径。"
      }
    ]"#;
    assert_eq!(engine1.import_custom_principles(custom_json).unwrap(), 1);

    // Restart engine with a stub provider citing CUSTOM-99
    let recorded_system = Arc::new(Mutex::new(String::new()));
    let provider = Arc::new(CustomRefStubProvider {
        recorded_system: Arc::clone(&recorded_system),
    });
    let engine2 = RewriteEngine::with_provider_override(dir.path().to_path_buf(), provider);

    assert_eq!(engine2.list_principles().custom_count, 1);

    let result = engine2
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "帮我加错误处理".into(),
            language_mode: LanguageMode::Zh,
            provider_id: None,
            variation_seed: None,
        })
        .await
        .unwrap();

    assert!(recorded_system.lock().unwrap().contains("CUSTOM-99"));
    assert_eq!(result.references.len(), 1);
    assert_eq!(result.references[0].principle_id, "CUSTOM-99");
    assert_eq!(result.references[0].title_zh, "显式断言每条错误契约");
    assert_eq!(result.references[0].source_type, SourceType::Blog);
    assert_eq!(result.references[0].source_url, "https://example.com/custom-99");
}
