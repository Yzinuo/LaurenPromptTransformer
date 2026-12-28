use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use turing_engine::{
    LanguageMode, ProviderOutput, ProviderPrompt, RewriteEngine, RewriteError, RewriteErrorCode,
    RewriteProvider, RewriteRequest, SourceType,
};

struct StubProvider {
    responses: Mutex<Vec<String>>,
    recorded_prompts: Arc<Mutex<Vec<ProviderPrompt>>>,
}

impl StubProvider {
    fn new(responses: Vec<&str>) -> (Arc<Self>, Arc<Mutex<Vec<ProviderPrompt>>>) {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let provider = Arc::new(Self {
            responses: Mutex::new(responses.into_iter().rev().map(String::from).collect()),
            recorded_prompts: Arc::clone(&recorded),
        });
        (provider, recorded)
    }
}

#[async_trait]
impl RewriteProvider for StubProvider {
    async fn complete(&self, prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError> {
        self.recorded_prompts.lock().unwrap().push(prompt.clone());
        let raw_text = self
            .responses
            .lock()
            .unwrap()
            .pop()
            .unwrap_or_else(|| "{}".to_string());
        Ok(ProviderOutput {
            raw_text,
            provider_used: "deepseek".to_string(),
        })
    }
}

#[test]
fn loads_builtin_knowledge_base_and_validates_all_demo_examples() {
    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());

    let collection = engine.list_principles();
    assert!(
        collection.principles.len() >= 30,
        "expected full Track 1 knowledge base (>=30 principles), got {}",
        collection.principles.len()
    );
    assert_eq!(collection.custom_count, 0);
    assert!(collection.principles.iter().any(|p| p.id == "LT-01"));
    assert!(
        collection.demo_examples.len() >= 5,
        "expected Track 1 demo examples (>=5), got {}",
        collection.demo_examples.len()
    );

    for demo in &collection.demo_examples {
        for hl in &demo.highlights {
            assert!(
                demo.body.contains(hl.as_str()),
                "demo highlight '{}' missing from body '{}'",
                hl,
                demo.body
            );
        }
        for r in &demo.references {
            assert!(
                collection.principles.iter().any(|p| p.id == r.id),
                "demo reference '{}' not found in principles",
                r.id
            );
        }
    }
}

#[test]
fn imports_valid_custom_principles_and_rejects_invalid_without_corrupting_builtin() {
    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    let initial_count = engine.list_principles().principles.len();

    // 1. Duplicate built-in ID must fail without corrupting state
    let dup_json = r#"[
      {
        "id": "LT-01",
        "title": "Duplicate",
        "title_zh": "重复卡片",
        "core_idea": "dup",
        "rewrite_rule": "dup",
        "trigger_scenarios": ["bugfix"],
        "source_type": "tweet",
        "source_name": "X",
        "source_date": "2026-01-01",
        "source_url": "https://x.com/poteto/dup",
        "quote": "dup",
        "quote_zh": "重复"
      }
    ]"#;
    assert!(engine.import_custom_principles(dup_json).is_err());
    assert_eq!(engine.list_principles().principles.len(), initial_count);
    assert_eq!(engine.list_principles().custom_count, 0);

    // 2. Missing required non-empty fields must fail
    let missing_field_json = r#"{
      "principles": [
        {
          "id": "CUSTOM-01",
          "title": "",
          "title_zh": "空标题",
          "core_idea": "idea",
          "rewrite_rule": "rule",
          "trigger_scenarios": [],
          "source_type": "blog",
          "source_name": "Blog",
          "source_date": "2026-01-01",
          "source_url": "https://example.com/blog",
          "quote": "q",
          "quote_zh": "引文"
        }
      ]
    }"#;
    assert!(engine.import_custom_principles(missing_field_json).is_err());
    assert_eq!(engine.list_principles().custom_count, 0);

    // 3. Valid custom card merges cleanly
    let valid_json = r#"{
      "principles": [
        {
          "id": "CUSTOM-01",
          "title": "Demand observable error contracts",
          "title_zh": "明确错误契约，避免静默吞错",
          "core_idea": "Specify exact structured error codes for every failure branch.",
          "rewrite_rule": "Require structured error enums and negative test cases.",
          "trigger_scenarios": ["api", "error-handling"],
          "source_type": "blog",
          "source_name": "Team Playbook",
          "source_date": "2026-03-10",
          "source_url": "https://example.com/error-contracts",
          "quote": "Never swallow failures silently.",
          "quote_zh": "绝不静默吞掉失败。"
        }
      ]
    }"#;
    let imported = engine.import_custom_principles(valid_json).unwrap();
    assert_eq!(imported, 1);

    let after = engine.list_principles();
    assert_eq!(after.custom_count, 1);
    assert_eq!(after.principles.len(), initial_count + 1);
    assert!(after.principles.iter().any(|p| p.id == "CUSTOM-01"));
}

#[tokio::test]
async fn builds_prompts_respecting_language_mode_and_variation_seed() {
    let dir = tempdir().unwrap();
    let valid_resp = r#"{"headline":"Fix root cause","body":"Reproduce and add a regression test.","highlights":["regression test"],"references":[{"id":"LT-01","reason":"Root cause fix"}]}"#;
    let (provider, recorded) = StubProvider::new(vec![valid_resp, valid_resp, valid_resp]);
    let engine = RewriteEngine::with_provider_override(dir.path().to_path_buf(), provider);

    engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "fix crash".into(),
            language_mode: LanguageMode::En,
            provider_id: None,
            variation_seed: None,
        })
        .await
        .unwrap();

    engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "修一下闪退".into(),
            language_mode: LanguageMode::Zh,
            provider_id: None,
            variation_seed: Some(1),
        })
        .await
        .unwrap();

    engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "修一下闪退".into(),
            language_mode: LanguageMode::Auto,
            provider_id: None,
            variation_seed: Some(2),
        })
        .await
        .unwrap();

    let prompts = recorded.lock().unwrap();
    assert_eq!(prompts.len(), 3);
    assert!(prompts[0].system_prompt.contains("LT-01"));
    assert!(prompts[0].system_prompt.to_lowercase().contains("english"));
    assert!(prompts[1].system_prompt.contains("中文"));
    assert!(prompts[1].user_prompt.contains("variation_seed") || prompts[1].user_prompt.contains("1"));
    assert_ne!(
        prompts[1].user_prompt, prompts[2].user_prompt,
        "different variation_seed values must produce distinct user prompts"
    );
}

#[tokio::test]
async fn parses_plain_fenced_and_noisy_outputs_and_filters_hallucinations() {
    let dir = tempdir().unwrap();
    let noisy_fenced = r#"
[cli-info] Initializing headless session {ignored: not json}
Here is your rewritten prompt:
```json
{
  "headline": "彻底根治同类闪退。",
  "body": "先稳定复现问题，排查所有进入异常状态的入口，统一修复根因，并补充回归测试确保修复前必失败、修复后全部通过。",
  "highlights": ["回归测试", "不存在的高亮词", "修复根因"],
  "references": [
    { "id": "LT-01", "reason": "强调从单点修补升级为根治整类问题。" },
    { "id": "LT-999", "reason": "幻觉 ID，必须被引擎自动剔除。" }
  ]
}
```
[cli-info] Done in 1.2s
"#;

    let noisy_unfenced = r#"
Warning: telemetry disabled
{"headline":"先定验收标准再动手。","body":"明确输入输出边界和验证命令，再执行最小变更。","highlights":["验证命令","ghost"],"references":[{"id":"LT-02","reason":"先定义可执行验收闭环"},{"id":"FAKE-01","reason":"hallucinated"}]}
Completed.
"#;

    let empty_headline = r#"{"headline":"   ","body":"Some body","highlights":[],"references":[]}"#;

    let (provider, _) = StubProvider::new(vec![noisy_fenced, noisy_unfenced, empty_headline]);
    let engine = RewriteEngine::with_provider_override(dir.path().to_path_buf(), provider);

    // 1. Fenced + noisy + hallucinated ref + invalid highlight
    let res1 = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "修一下闪退".into(),
            language_mode: LanguageMode::Zh,
            provider_id: None,
            variation_seed: None,
        })
        .await
        .unwrap();

    assert_eq!(res1.headline, "彻底根治同类闪退。");
    assert_eq!(res1.highlights, vec!["回归测试", "修复根因"]);
    assert_eq!(res1.references.len(), 1);
    assert_eq!(res1.references[0].principle_id, "LT-01");
    assert_eq!(res1.references[0].title_zh, "找到最早出错的地方");
    assert_eq!(res1.references[0].source_type, SourceType::Blog);
    assert!(res1.references[0].source_name.contains("Fix Root Causes"));
    assert!(res1.references[0].source_url.starts_with("https://"));
    assert_eq!(res1.provider_used, "deepseek");
    assert!(!res1.is_demo);
    assert!(!res1.id.is_empty());
    assert!(!res1.created_at.is_empty());

    // 2. Unfenced balanced JSON surrounded by noisy CLI stdout
    let res2 = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "帮我加个功能".into(),
            language_mode: LanguageMode::Zh,
            provider_id: None,
            variation_seed: None,
        })
        .await
        .unwrap();

    assert_eq!(res2.headline, "先定验收标准再动手。");
    assert_eq!(res2.highlights, vec!["验证命令"]);
    assert_eq!(res2.references.len(), 1);
    assert_eq!(res2.references[0].principle_id, "LT-02");

    // 3. Empty headline must return PARSE_FAILED
    let err = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "bad output".into(),
            language_mode: LanguageMode::Auto,
            provider_id: None,
            variation_seed: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err.code, RewriteErrorCode::ParseFailed);
}
