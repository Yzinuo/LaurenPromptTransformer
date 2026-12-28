use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Tweet,
    Podcast,
    Blog,
    Interview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrincipleCard {
    pub id: String,
    pub title: String,
    pub title_zh: String,
    pub core_idea: String,
    pub rewrite_rule: String,
    pub trigger_scenarios: Vec<String>,
    pub source_type: SourceType,
    pub source_name: String,
    pub source_date: String,
    pub source_url: String,
    pub quote: String,
    pub quote_zh: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoReference {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoExample {
    pub raw_prompt: String,
    pub headline: String,
    pub body: String,
    pub highlights: Vec<String>,
    pub references: Vec<DemoReference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnowledgeBase {
    pub schema_version: String,
    pub author: String,
    pub updated_at: String,
    pub principles: Vec<PrincipleCard>,
    pub demo_examples: Vec<DemoExample>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrincipleCollection {
    pub principles: Vec<PrincipleCard>,
    pub demo_examples: Vec<DemoExample>,
    pub custom_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LanguageMode {
    #[default]
    Auto,
    Zh,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ProviderId {
    #[default]
    #[serde(rename = "api")]
    Api,
    #[serde(rename = "codex-cli")]
    CodexCli,
    #[serde(rename = "agy-cli")]
    AgyCli,
    #[serde(rename = "claude-cli")]
    ClaudeCli,
}

impl ProviderId {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderId::Api => "api",
            ProviderId::CodexCli => "codex-cli",
            ProviderId::AgyCli => "agy-cli",
            ProviderId::ClaudeCli => "claude-cli",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ApiPreset {
    #[default]
    Deepseek,
    Siliconflow,
    Openai,
    Ollama,
    Custom,
}

impl ApiPreset {
    pub fn as_str(&self) -> &'static str {
        match self {
            ApiPreset::Deepseek => "deepseek",
            ApiPreset::Siliconflow => "siliconflow",
            ApiPreset::Openai => "openai",
            ApiPreset::Ollama => "ollama",
            ApiPreset::Custom => "custom",
        }
    }

    pub fn default_base_url(&self) -> &'static str {
        match self {
            ApiPreset::Deepseek => "https://api.deepseek.com/v1",
            ApiPreset::Siliconflow => "https://api.siliconflow.cn/v1",
            ApiPreset::Openai => "https://api.openai.com/v1",
            ApiPreset::Ollama => "http://localhost:11434/v1",
            ApiPreset::Custom => "",
        }
    }

    pub fn default_model(&self) -> &'static str {
        match self {
            ApiPreset::Deepseek => "deepseek-chat",
            ApiPreset::Siliconflow => "deepseek-ai/DeepSeek-V3",
            ApiPreset::Openai => "gpt-4o-mini",
            ApiPreset::Ollama => "qwen2.5:7b",
            ApiPreset::Custom => "",
        }
    }

    pub fn allows_empty_key(&self) -> bool {
        matches!(self, ApiPreset::Ollama)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewriteRequest {
    pub raw_prompt: String,
    #[serde(default)]
    pub language_mode: LanguageMode,
    #[serde(default)]
    pub provider_id: Option<ProviderId>,
    #[serde(default)]
    pub variation_seed: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HydratedReference {
    pub principle_id: String,
    pub title_zh: String,
    pub source_type: SourceType,
    pub source_name: String,
    pub source_date: String,
    pub source_url: String,
    pub quote: String,
    pub quote_zh: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewriteResult {
    pub id: String,
    pub created_at: String,
    pub raw_prompt: String,
    pub headline: String,
    pub body: String,
    pub highlights: Vec<String>,
    pub references: Vec<HydratedReference>,
    pub provider_used: String,
    pub is_demo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RewriteErrorCode {
    AuthFailed,
    RateLimited,
    NetworkError,
    CliNotFound,
    CliTimeout,
    CliFailed,
    ParseFailed,
    Unconfigured,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewriteError {
    pub code: RewriteErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl RewriteError {
    pub fn new(
        code: RewriteErrorCode,
        message: impl Into<String>,
        detail: Option<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            detail,
        }
    }
}

impl fmt::Display for RewriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.detail {
            Some(detail) if !detail.is_empty() => write!(f, "[{:?}] {}: {}", self.code, self.message, detail),
            _ => write!(f, "[{:?}] {}", self.code, self.message),
        }
    }
}

impl std::error::Error for RewriteError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderStatus {
    pub id: ProviderId,
    pub label: String,
    pub available: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub active_provider: ProviderId,
    #[serde(default)]
    pub api_preset: ApiPreset,
    #[serde(default = "default_api_base_url")]
    pub api_base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_api_model")]
    pub api_model: String,
    #[serde(default = "default_cli_timeout_sec")]
    pub cli_timeout_sec: u64,
    #[serde(default)]
    pub language_mode: LanguageMode,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default)]
    pub pinned: bool,
}

fn default_api_base_url() -> String {
    ApiPreset::Deepseek.default_base_url().to_string()
}

fn default_api_model() -> String {
    ApiPreset::Deepseek.default_model().to_string()
}

fn default_cli_timeout_sec() -> u64 {
    45
}

fn default_hotkey() -> String {
    "Alt+Space".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Deepseek,
            api_base_url: default_api_base_url(),
            api_key: String::new(),
            api_model: default_api_model(),
            cli_timeout_sec: default_cli_timeout_sec(),
            language_mode: LanguageMode::Auto,
            hotkey: default_hotkey(),
            pinned: false,
        }
    }
}
