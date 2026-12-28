use async_trait::async_trait;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::tempdir;
use turing_engine::{
    resolve_executable_in_dirs, ApiPreset, AppSettings, CliCommandRunner, CommandOutput,
    CommandRunError, CommandSpec, LanguageMode, ProviderId, RewriteEngine, RewriteErrorCode,
    RewriteRequest,
};

type RunHandler = Box<dyn Fn(&CommandSpec) -> Result<CommandOutput, CommandRunError> + Send + Sync>;

struct MockCommandRunner {
    binaries: HashMap<String, PathBuf>,
    handlers: Mutex<VecDeque<RunHandler>>,
    recorded: Arc<Mutex<Vec<CommandSpec>>>,
}

impl MockCommandRunner {
    fn new(
        binaries: Vec<(&str, &str)>,
        handlers: Vec<RunHandler>,
    ) -> (Arc<Self>, Arc<Mutex<Vec<CommandSpec>>>) {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let runner = Arc::new(Self {
            binaries: binaries
                .into_iter()
                .map(|(k, v)| (k.to_string(), PathBuf::from(v)))
                .collect(),
            handlers: Mutex::new(VecDeque::from(handlers)),
            recorded: Arc::clone(&recorded),
        });
        (runner, recorded)
    }
}

#[async_trait]
impl CliCommandRunner for MockCommandRunner {
    fn find_executable(&self, name: &str) -> Option<PathBuf> {
        self.binaries.get(name).cloned()
    }

    async fn run(&self, spec: CommandSpec) -> Result<CommandOutput, CommandRunError> {
        self.recorded.lock().unwrap().push(spec.clone());
        let handler = self.handlers.lock().unwrap().pop_front().unwrap();
        handler(&spec)
    }
}

#[test]
fn detect_providers_and_recommended_provider_reflect_available_clis_and_api() {
    let (runner, _) = MockCommandRunner::new(
        vec![
            ("agy", r"C:\Users\Test\AppData\Local\agy\bin\agy.exe"),
            ("claude", r"D:\npm\claude.cmd"),
        ],
        vec![],
    );

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_runner(dir.path().to_path_buf(), runner);

    let statuses = engine.detect_providers();
    assert_eq!(statuses.len(), 4);
    assert_eq!(statuses[0].id, ProviderId::Api);
    assert!(!statuses[0].available);
    assert_eq!(statuses[1].id, ProviderId::CodexCli);
    assert!(!statuses[1].available);
    assert_eq!(statuses[2].id, ProviderId::AgyCli);
    assert!(statuses[2].available);
    assert!(statuses[2].detail.contains("agy.exe"));
    assert_eq!(statuses[3].id, ProviderId::ClaudeCli);
    assert!(statuses[3].available);

    assert_eq!(engine.recommended_provider(), ProviderId::AgyCli);

    // Once API key is configured, API becomes available & recommended
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Deepseek,
            api_key: "sk-configured".into(),
            ..AppSettings::default()
        })
        .unwrap();
    let statuses_after = engine.detect_providers();
    assert!(statuses_after[0].available);
    assert_eq!(engine.recommended_provider(), ProviderId::Api);
}

#[tokio::test]
async fn codex_agy_and_claude_providers_invoke_readonly_headless_flags_in_isolated_temp_cwd_and_hydrate()
{
    let codex_handler: RunHandler = Box::new(|spec| {
        // Locate -o <file> and write the last message there (just like real codex exec)
        let out_idx = spec
            .args
            .iter()
            .position(|a| a == "-o")
            .expect("codex must pass -o <file>");
        let out_path = PathBuf::from(&spec.args[out_idx + 1]);
        std::fs::write(
            &out_path,
            r#"{"headline":"彻底修好闪退根因。","body":"排查所有同类异常路径并添加回归测试。","highlights":["回归测试"],"references":[{"id":"LT-01","reason":"根因修复"}]}"#,
        )
        .unwrap();
        Ok(CommandOutput {
            exit_code: 0,
            stdout: "codex session banner log".into(),
            stderr: String::new(),
        })
    });

    let agy_handler: RunHandler = Box::new(|_spec| {
        Ok(CommandOutput {
            exit_code: 0,
            stdout: "AGY plan mode output:\n{\"headline\":\"明确验收闭环。\",\"body\":\"给出可执行验证命令再改代码。\",\"highlights\":[\"验证命令\"],\"references\":[{\"id\":\"LT-02\",\"reason\":\"验收先行\"}]}\n".into(),
            stderr: String::new(),
        })
    });

    let claude_handler: RunHandler = Box::new(|_spec| {
        Ok(CommandOutput {
            exit_code: 0,
            stdout: "```json\n{\"headline\":\"收紧修改范围。\",\"body\":\"仅修改目标模块并写明不做项。\",\"highlights\":[\"不做项\"],\"references\":[{\"id\":\"LT-03\",\"reason\":\"边界清晰\"}]}\n```".into(),
            stderr: String::new(),
        })
    });

    let (runner, recorded) = MockCommandRunner::new(
        vec![
            ("codex", r"D:\npm\codex.cmd"),
            ("agy", r"C:\agy\agy.exe"),
            ("claude", r"D:\npm\claude.cmd"),
        ],
        vec![codex_handler, agy_handler, claude_handler],
    );

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_runner(dir.path().to_path_buf(), runner);

    let res_codex = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "修闪退".into(),
            language_mode: LanguageMode::Zh,
            provider_id: Some(ProviderId::CodexCli),
            variation_seed: None,
        })
        .await
        .unwrap();
    assert_eq!(res_codex.provider_used, "codex-cli");
    assert_eq!(res_codex.references[0].principle_id, "LT-01");

    let res_agy = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "加验证".into(),
            language_mode: LanguageMode::Zh,
            provider_id: Some(ProviderId::AgyCli),
            variation_seed: None,
        })
        .await
        .unwrap();
    assert_eq!(res_agy.provider_used, "agy-cli");
    assert_eq!(res_agy.references[0].principle_id, "LT-02");

    let res_claude = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "重构一下".into(),
            language_mode: LanguageMode::Zh,
            provider_id: Some(ProviderId::ClaudeCli),
            variation_seed: None,
        })
        .await
        .unwrap();
    assert_eq!(res_claude.provider_used, "claude-cli");
    assert_eq!(res_claude.references[0].principle_id, "LT-03");

    let specs = recorded.lock().unwrap();
    assert_eq!(specs.len(), 3);

    // Verify codex flags & stdin & isolated cwd
    assert_eq!(specs[0].args[0], "exec");
    assert!(specs[0].args.windows(2).any(|w| w == ["--sandbox", "read-only"]));
    assert!(specs[0].args.iter().any(|a| a == "--skip-git-repo-check"));
    assert!(specs[0].args.iter().any(|a| a == "--ephemeral"));
    assert!(specs[0].args.iter().any(|a| a == "--no-subagents"));
    assert!(specs[0].args.windows(2).any(|w| w == ["--color", "never"]));
    assert!(specs[0].args.windows(2).any(|w| w == ["-c", "model_reasoning_effort=low"]));
    assert_eq!(specs[0].args.last().map(String::as_str), Some("-"));
    assert!(specs[0].stdin.contains("修闪退"));
    assert_ne!(specs[0].cwd, std::env::current_dir().unwrap());

    // Verify agy attaches prompt to --print=<prompt> (so --output-format is not swallowed)
    assert!(!specs[1].args.iter().any(|a| a == "--print"));
    assert!(specs[1]
        .args
        .iter()
        .any(|a| a.starts_with("--print=") && a.contains("加验证")));
    assert!(specs[1].args.windows(2).any(|w| w == ["--output-format", "text"]));
    assert!(specs[1].args.iter().any(|a| a == "--disable-slash-commands"));
    assert!(specs[1].args.windows(2).any(|w| w == ["--effort", "low"]));
    assert!(specs[1].args.iter().any(|a| a == "--no-server"));
    assert_ne!(specs[1].cwd, std::env::current_dir().unwrap());

    // Verify claude never passes empty "" args (dropped by Windows cmd.exe /C shims)
    assert!(specs[2].args.iter().any(|a| a == "--print"));
    assert!(specs[2].args.windows(2).any(|w| w == ["--output-format", "text"]));
    assert!(specs[2].args.iter().any(|a| a == "--disable-slash-commands"));
    assert!(specs[2].args.iter().all(|a| !a.is_empty()));
    assert!(specs[2].args.iter().any(|a| a == "--disallowedTools"));
    assert!(specs[2].stdin.contains("重构一下"));
    assert_ne!(specs[2].cwd, std::env::current_dir().unwrap());
}

#[tokio::test]
async fn cli_providers_map_missing_binary_timeout_and_nonzero_exit_errors() {
    let timeout_handler: RunHandler =
        Box::new(|spec| Err(CommandRunError::Timeout(spec.timeout)));
    let failed_handler: RunHandler = Box::new(|_spec| {
        Ok(CommandOutput {
            exit_code: 2,
            stdout: String::new(),
            stderr: "not logged in".into(),
        })
    });

    let (runner, recorded) = MockCommandRunner::new(
        vec![("agy", r"C:\agy\agy.exe")],
        vec![timeout_handler, failed_handler],
    );

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_runner(dir.path().to_path_buf(), runner);
    engine
        .save_settings(AppSettings {
            cli_timeout_sec: 12,
            ..AppSettings::default()
        })
        .unwrap();

    // 1. Missing codex binary -> CLI_NOT_FOUND
    let err_missing = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "hi".into(),
            language_mode: LanguageMode::Auto,
            provider_id: Some(ProviderId::CodexCli),
            variation_seed: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err_missing.code, RewriteErrorCode::CliNotFound);

    // 2. Timeout -> CLI_TIMEOUT with configured timeout
    let err_timeout = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "hi".into(),
            language_mode: LanguageMode::Auto,
            provider_id: Some(ProviderId::AgyCli),
            variation_seed: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err_timeout.code, RewriteErrorCode::CliTimeout);
    assert_eq!(recorded.lock().unwrap()[0].timeout, Duration::from_secs(12));

    // 3. Non-zero exit -> CLI_FAILED with stderr detail
    let err_failed = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "hi".into(),
            language_mode: LanguageMode::Auto,
            provider_id: Some(ProviderId::AgyCli),
            variation_seed: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err_failed.code, RewriteErrorCode::CliFailed);
    assert!(err_failed
        .detail
        .as_deref()
        .unwrap_or("")
        .contains("not logged in"));
}

#[test]
fn windows_executable_resolution_prefers_exe_and_cmd_over_ps1() {
    let dir = tempdir().unwrap();
    let d1 = dir.path().join("bin1");
    let d2 = dir.path().join("bin2");
    std::fs::create_dir_all(&d1).unwrap();
    std::fs::create_dir_all(&d2).unwrap();

    // codex has .ps1 and .cmd -> must prefer .cmd over .ps1
    std::fs::write(d1.join("codex.ps1"), "# ps1 shim").unwrap();
    std::fs::write(d1.join("codex.cmd"), "@echo off").unwrap();
    let resolved_codex = resolve_executable_in_dirs("codex", &[d1.clone(), d2.clone()])
        .expect("should resolve codex.cmd");
    assert_eq!(
        resolved_codex
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase),
        Some("cmd".to_string())
    );

    // agy has .ps1, .cmd, .exe -> must prefer .exe
    std::fs::write(d1.join("agy.ps1"), "# ps1").unwrap();
    std::fs::write(d1.join("agy.cmd"), "@echo off").unwrap();
    std::fs::write(d1.join("agy.exe"), "MZ").unwrap();
    let resolved_agy = resolve_executable_in_dirs("agy", std::slice::from_ref(&d1))
        .expect("should resolve agy.exe");
    assert_eq!(
        resolved_agy
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase),
        Some("exe".to_string())
    );

    // ps1-only shim must NOT be selected on Windows (blocked by ExecutionPolicy)
    std::fs::write(d2.join("onlyps1.ps1"), "# ps1 only").unwrap();
    assert!(resolve_executable_in_dirs("onlyps1", &[d1, d2]).is_none());
}
