use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Tweet,
    Podcast,
    Blog,
    Interview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrincipleCard {
    pub id: String,
    pub title: String,
    pub title_zh: String,
    pub core_idea: String,
    pub rewrite_rule: String,
    #[serde(default)]
    pub trigger_scenarios: Vec<String>,
    pub source_type: SourceType,
    pub source_name: String,
    #[serde(default)]
    pub source_date: String,
    pub source_url: String,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub quote_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoExampleReference {
    pub id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemoExample {
    pub raw_prompt: String,
    pub headline: String,
    pub body: String,
    pub highlights: Vec<String>,
    pub references: Vec<DemoExampleReference>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrincipleCollection {
    pub principles: Vec<PrincipleCard>,
    pub demo_examples: Vec<DemoExample>,
    pub custom_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteRequest {
    pub raw_prompt: String,
    pub language_mode: String,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub variation_seed: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteError {
    pub code: RewriteErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderStatus {
    pub id: String,
    pub label: String,
    pub available: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub active_provider: String,
    pub api_preset: String,
    pub api_base_url: String,
    pub api_key: String,
    pub api_model: String,
    pub cli_timeout_sec: u64,
    pub language_mode: String,
    pub hotkey: String,
    pub pinned: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_provider: "api".to_string(),
            api_preset: "deepseek".to_string(),
            api_base_url: "https://api.deepseek.com/v1".to_string(),
            api_key: String::new(),
            api_model: "deepseek-chat".to_string(),
            cli_timeout_sec: 45,
            language_mode: "auto".to_string(),
            hotkey: "Alt+Space".to_string(),
            pinned: false,
        }
    }
}
