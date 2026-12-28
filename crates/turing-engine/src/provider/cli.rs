use crate::provider::{ProviderOutput, ProviderPrompt, RewriteProvider};
use crate::types::{ProviderId, RewriteError, RewriteErrorCode};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use uuid::Uuid;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub stdin: String,
    pub timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone)]
pub enum CommandRunError {
    NotFound(String),
    Timeout(Duration),
    SpawnFailed(String),
}

#[async_trait]
pub trait CommandRunner: Send + Sync {
    fn find_executable(&self, name: &str) -> Option<PathBuf>;
    async fn run(&self, spec: CommandSpec) -> Result<CommandOutput, CommandRunError>;
}

#[derive(Debug, Default)]
pub struct SystemCommandRunner;

#[async_trait]
impl CommandRunner for SystemCommandRunner {
    fn find_executable(&self, name: &str) -> Option<PathBuf> {
        let path_var = std::env::var_os("PATH")?;
        let dirs: Vec<PathBuf> = std::env::split_paths(&path_var).collect();
        resolve_executable_in_dirs(name, &dirs)
    }

    async fn run(&self, spec: CommandSpec) -> Result<CommandOutput, CommandRunError> {
        let mut cmd = build_os_command(&spec.program, &spec.args);
        cmd.current_dir(&spec.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                CommandRunError::NotFound(format!(
                    "找不到可执行文件: {}",
                    spec.program.display()
                ))
            } else {
                CommandRunError::SpawnFailed(err.to_string())
            }
        })?;

        let pid = child.id();

        if let Some(mut child_stdin) = child.stdin.take() {
            let input_bytes = spec.stdin.into_bytes();
            let _ = child_stdin.write_all(&input_bytes).await;
            let _ = child_stdin.shutdown().await;
        }

        let stdout_handle = child.stdout.take().map(|mut out| {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let _ = out.read_to_end(&mut buf).await;
                buf
            })
        });

        let stderr_handle = child.stderr.take().map(|mut err| {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let _ = err.read_to_end(&mut buf).await;
                buf
            })
        });

        let status = match tokio::time::timeout(spec.timeout, child.wait()).await {
            Ok(Ok(status)) => status,
            Ok(Err(err)) => {
                kill_process_tree(pid, &mut child).await;
                return Err(CommandRunError::SpawnFailed(err.to_string()));
            }
            Err(_) => {
                kill_process_tree(pid, &mut child).await;
                return Err(CommandRunError::Timeout(spec.timeout));
            }
        };

        let stdout_bytes = match stdout_handle {
            Some(handle) => handle.await.unwrap_or_default(),
            None => Vec::new(),
        };
        let stderr_bytes = match stderr_handle {
            Some(handle) => handle.await.unwrap_or_default(),
            None => Vec::new(),
        };

        Ok(CommandOutput {
            exit_code: status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&stdout_bytes).to_string(),
            stderr: String::from_utf8_lossy(&stderr_bytes).to_string(),
        })
    }
}

fn build_os_command(program: &Path, args: &[String]) -> Command {
    #[cfg(windows)]
    {
        let ext = program
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        if matches!(ext.as_deref(), Some("cmd") | Some("bat")) {
            let mut cmd = Command::new("cmd.exe");
            cmd.arg("/C").arg(program).args(args);
            return cmd;
        }
    }

    let mut cmd = Command::new(program);
    cmd.args(args);
    cmd
}

async fn kill_process_tree(pid: Option<u32>, child: &mut tokio::process::Child) {
    #[cfg(windows)]
    {
        if let Some(pid) = pid {
            let mut killer = Command::new("taskkill.exe");
            killer
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW);
            let _ = killer.status().await;
        }
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
    }

    let _ = child.kill().await;
    let _ = child.wait().await;
}

/// Resolves a CLI executable across the provided directories.
///
/// On Windows, strictly prefers `.exe`, then `.cmd`, then `.bat`, then `.com`,
/// and deliberately skips `.ps1` shims so PowerShell ExecutionPolicy never blocks execution.
pub fn resolve_executable_in_dirs(name: &str, search_dirs: &[PathBuf]) -> Option<PathBuf> {
    let candidate_path = Path::new(name);
    if candidate_path.is_absolute() && candidate_path.is_file() {
        return Some(candidate_path.to_path_buf());
    }

    if cfg!(windows) {
        let has_ext = candidate_path.extension().is_some();
        for dir in search_dirs {
            if has_ext {
                let ext = candidate_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase());
                if ext.as_deref() == Some("ps1") {
                    continue;
                }
                let full = dir.join(name);
                if full.is_file() {
                    return Some(full);
                }
            } else {
                for ext in ["exe", "cmd", "bat", "com"] {
                    let full = dir.join(format!("{name}.{ext}"));
                    if full.is_file() {
                        return Some(full);
                    }
                }
            }
        }
        None
    } else {
        for dir in search_dirs {
            let full = dir.join(name);
            if full.is_file() {
                return Some(full);
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliKind {
    Codex,
    Agy,
    Claude,
}

impl CliKind {
    pub fn binary_name(&self) -> &'static str {
        match self {
            CliKind::Codex => "codex",
            CliKind::Agy => "agy",
            CliKind::Claude => "claude",
        }
    }

    pub fn provider_id(&self) -> ProviderId {
        match self {
            CliKind::Codex => ProviderId::CodexCli,
            CliKind::Agy => ProviderId::AgyCli,
            CliKind::Claude => ProviderId::ClaudeCli,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            CliKind::Codex => "Codex CLI",
            CliKind::Agy => "AGY CLI",
            CliKind::Claude => "Claude Code CLI",
        }
    }
}

struct IsolatedTempDir {
    path: PathBuf,
}

impl IsolatedTempDir {
    fn create() -> Result<Self, RewriteError> {
        let path = std::env::temp_dir().join(format!("turing-engine-cli-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&path).map_err(|err| {
            RewriteError::new(
                RewriteErrorCode::CliFailed,
                "无法创建本地 CLI 隔离临时目录",
                Some(err.to_string()),
            )
        })?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for IsolatedTempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub struct LocalCliProvider {
    kind: CliKind,
    runner: Arc<dyn CommandRunner>,
}

impl LocalCliProvider {
    pub fn new(kind: CliKind, runner: Arc<dyn CommandRunner>) -> Self {
        Self { kind, runner }
    }
}

#[async_trait]
impl RewriteProvider for LocalCliProvider {
    async fn complete(&self, prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError> {
        let bin_name = self.kind.binary_name();
        let program = self.runner.find_executable(bin_name).ok_or_else(|| {
            RewriteError::new(
                RewriteErrorCode::CliNotFound,
                format!(
                    "未在本机 PATH 中找到 {} ({})，请确认已安装或切换其他后端",
                    self.kind.label(),
                    bin_name
                ),
                None,
            )
        })?;

        let temp_dir = IsolatedTempDir::create()?;
        let combined_prompt = format!(
            "{}\n\n---\n\n{}",
            prompt.system_prompt.trim(),
            prompt.user_prompt.trim()
        );

        let (args, codex_output_file) = match self.kind {
            CliKind::Codex => {
                let out_file = temp_dir.path().join("codex-last-message.txt");
                let out_str = out_file.to_string_lossy().to_string();
                (
                    vec![
                        "exec".to_string(),
                        "--sandbox".to_string(),
                        "read-only".to_string(),
                        "--skip-git-repo-check".to_string(),
                        "--ephemeral".to_string(),
                        "--no-subagents".to_string(),
                        "--color".to_string(),
                        "never".to_string(),
                        "-o".to_string(),
                        out_str,
                        "-".to_string(),
                    ],
                    Some(out_file),
                )
            }
            CliKind::Agy => (
                vec![
                    "--print".to_string(),
                    "--output-format".to_string(),
                    "text".to_string(),
                    "--disable-slash-commands".to_string(),
                    "--mode".to_string(),
                    "plan".to_string(),
                    "--no-server".to_string(),
                ],
                None,
            ),
            CliKind::Claude => (
                vec![
                    "--print".to_string(),
                    "--output-format".to_string(),
                    "text".to_string(),
                    "--disable-slash-commands".to_string(),
                    "--tools".to_string(),
                    String::new(),
                ],
                None,
            ),
        };

        let spec = CommandSpec {
            program,
            args,
            cwd: temp_dir.path().to_path_buf(),
            stdin: combined_prompt,
            timeout: prompt.timeout,
        };

        let output = self.runner.run(spec).await.map_err(|err| match err {
            CommandRunError::NotFound(detail) => RewriteError::new(
                RewriteErrorCode::CliNotFound,
                format!("无法启动 {}，可执行文件不存在", self.kind.label()),
                Some(detail),
            ),
            CommandRunError::Timeout(dur) => RewriteError::new(
                RewriteErrorCode::CliTimeout,
                format!(
                    "{} 执行超过 {} 秒已自动终止，请重试或切换 API 后端",
                    self.kind.label(),
                    dur.as_secs()
                ),
                None,
            ),
            CommandRunError::SpawnFailed(detail) => RewriteError::new(
                RewriteErrorCode::CliFailed,
                format!("启动 {} 进程失败", self.kind.label()),
                Some(detail),
            ),
        })?;

        if output.exit_code != 0 {
            let diagnostic = if !output.stderr.trim().is_empty() {
                output.stderr.trim().to_string()
            } else {
                output.stdout.trim().to_string()
            };
            return Err(RewriteError::new(
                RewriteErrorCode::CliFailed,
                format!(
                    "{} 执行失败 (退出码 {})",
                    self.kind.label(),
                    output.exit_code
                ),
                if diagnostic.is_empty() {
                    None
                } else {
                    Some(truncate_cli_detail(&diagnostic, 400))
                },
            ));
        }

        let raw_text = if let Some(out_file) = codex_output_file {
            match std::fs::read_to_string(&out_file) {
                Ok(content) if !content.trim().is_empty() => content,
                _ => output.stdout,
            }
        } else {
            output.stdout
        };

        Ok(ProviderOutput {
            raw_text,
            provider_used: self.kind.provider_id().as_str().to_string(),
        })
    }
}

fn truncate_cli_detail(text: &str, max_chars: usize) -> String {
    let mut out: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}
