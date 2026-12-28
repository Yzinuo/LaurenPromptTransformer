use crate::provider::{ProviderOutput, ProviderPrompt, RewriteProvider};
use crate::types::{ApiPreset, AppSettings, RewriteError, RewriteErrorCode};
use async_trait::async_trait;
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct OpenAiCompatibleProvider {
    preset: ApiPreset,
    base_url: String,
    api_key: String,
    model: String,
}

impl OpenAiCompatibleProvider {
    pub fn from_settings(settings: &AppSettings) -> Self {
        let base_url = if settings.api_base_url.trim().is_empty() {
            settings.api_preset.default_base_url().to_string()
        } else {
            settings.api_base_url.trim().to_string()
        };

        let model = if settings.api_model.trim().is_empty() {
            settings.api_preset.default_model().to_string()
        } else {
            settings.api_model.trim().to_string()
        };

        Self {
            preset: settings.api_preset,
            base_url,
            api_key: settings.api_key.trim().to_string(),
            model,
        }
    }

    pub fn is_configured(&self) -> bool {
        if self.base_url.is_empty() || self.model.is_empty() {
            return false;
        }
        if !self.preset.allows_empty_key() && self.api_key.is_empty() {
            return false;
        }
        true
    }

    fn endpoint_url(&self) -> String {
        let trimmed = self.base_url.trim_end_matches('/');
        if trimmed.ends_with("/chat/completions") {
            trimmed.to_string()
        } else {
            format!("{trimmed}/chat/completions")
        }
    }

    fn is_loopback_url(url: &str) -> bool {
        let lower = url.to_ascii_lowercase();
        lower.starts_with("http://127.0.0.1")
            || lower.starts_with("http://localhost")
            || lower.starts_with("http://[::1]")
            || lower.starts_with("https://127.0.0.1")
            || lower.starts_with("https://localhost")
    }

    fn build_payload(&self, prompt: &ProviderPrompt, include_response_format: bool) -> Value {
        let mut payload = json!({
            "model": self.model,
            "temperature": 0.4,
            "messages": [
                { "role": "system", "content": prompt.system_prompt },
                { "role": "user", "content": prompt.user_prompt }
            ]
        });
        if include_response_format {
            payload["response_format"] = json!({ "type": "json_object" });
        }
        payload
    }

    async fn send_once(
        &self,
        client: &reqwest::Client,
        endpoint: &str,
        payload: &Value,
    ) -> Result<(StatusCode, String), RewriteError> {
        let mut req = client.post(endpoint).json(payload);
        if !self.api_key.is_empty() {
            req = req.bearer_auth(&self.api_key);
        }

        let response = req.send().await.map_err(|err| {
            let safe_detail = redact_secret(&err.to_string(), &self.api_key);
            RewriteError::new(
                RewriteErrorCode::NetworkError,
                "无法连接到 API 服务或请求超时，请检查网络配置与 Base URL",
                Some(safe_detail),
            )
        })?;

        let status = response.status();
        let body = response.text().await.map_err(|err| {
            let safe_detail = redact_secret(&err.to_string(), &self.api_key);
            RewriteError::new(
                RewriteErrorCode::NetworkError,
                "读取 API 响应体失败",
                Some(safe_detail),
            )
        })?;

        Ok((status, body))
    }

    fn map_error_status(&self, status: StatusCode, body: &str) -> RewriteError {
        let safe_detail = redact_secret(&truncate_text(body, 300), &self.api_key);
        let detail = if safe_detail.is_empty() {
            Some(format!("HTTP {}", status.as_u16()))
        } else {
            Some(format!("HTTP {}: {}", status.as_u16(), safe_detail))
        };

        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => RewriteError::new(
                RewriteErrorCode::AuthFailed,
                "API 鉴权失败，请检查 API Key 是否有效或具备模型访问权限",
                detail,
            ),
            StatusCode::TOO_MANY_REQUESTS => RewriteError::new(
                RewriteErrorCode::RateLimited,
                "API 触发频率限制或额度不足，请稍后重试或切换其他引擎",
                detail,
            ),
            _ => RewriteError::new(
                RewriteErrorCode::Unknown,
                format!("API 请求失败 (HTTP {})", status.as_u16()),
                detail,
            ),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: Value,
}

fn extract_message_content(content: &Value) -> Option<String> {
    match content {
        Value::String(s) => Some(s.clone()),
        Value::Array(parts) => {
            let combined: String = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n");
            if combined.is_empty() {
                None
            } else {
                Some(combined)
            }
        }
        _ => None,
    }
}

#[async_trait]
impl RewriteProvider for OpenAiCompatibleProvider {
    async fn complete(&self, prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError> {
        if self.base_url.is_empty() {
            return Err(RewriteError::new(
                RewriteErrorCode::Unconfigured,
                "请先在设置中填写 API Base URL",
                None,
            ));
        }
        if self.model.is_empty() {
            return Err(RewriteError::new(
                RewriteErrorCode::Unconfigured,
                "请先在设置中填写模型名称 (api_model)",
                None,
            ));
        }
        if !self.preset.allows_empty_key() && self.api_key.is_empty() {
            return Err(RewriteError::new(
                RewriteErrorCode::Unconfigured,
                format!(
                    "当前预设 ({}) 需要配置 API Key 才能调用",
                    self.preset.as_str()
                ),
                None,
            ));
        }

        let endpoint = self.endpoint_url();
        let mut builder = reqwest::Client::builder().timeout(prompt.timeout);
        if Self::is_loopback_url(&endpoint) {
            builder = builder.no_proxy();
        }
        let client = builder.build().map_err(|err| {
            RewriteError::new(
                RewriteErrorCode::NetworkError,
                "初始化 HTTP 客户端失败",
                Some(redact_secret(&err.to_string(), &self.api_key)),
            )
        })?;

        let payload_with_format = self.build_payload(prompt, true);
        let (mut status, mut body) = self
            .send_once(&client, &endpoint, &payload_with_format)
            .await?;

        // Fallback retry once without response_format if endpoint rejects it with HTTP 400
        if status == StatusCode::BAD_REQUEST {
            let payload_plain = self.build_payload(prompt, false);
            let retry = self.send_once(&client, &endpoint, &payload_plain).await?;
            status = retry.0;
            body = retry.1;
        }

        if !status.is_success() {
            return Err(self.map_error_status(status, &body));
        }

        let parsed: ChatCompletionResponse = serde_json::from_str(&body).map_err(|err| {
            RewriteError::new(
                RewriteErrorCode::ParseFailed,
                "API 返回了非标准 OpenAI Chat Completions JSON 结构",
                Some(redact_secret(&err.to_string(), &self.api_key)),
            )
        })?;

        let raw_text = parsed
            .choices
            .first()
            .and_then(|c| extract_message_content(&c.message.content))
            .ok_or_else(|| {
                RewriteError::new(
                    RewriteErrorCode::ParseFailed,
                    "API 返回的 choices 中未包含有效的文本内容",
                    None,
                )
            })?;

        Ok(ProviderOutput {
            raw_text,
            provider_used: self.preset.as_str().to_string(),
        })
    }
}

pub fn redact_secret(text: &str, secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return text.to_string();
    }
    text.replace(trimmed, "[REDACTED]")
}

fn truncate_text(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    let mut out: String = trimmed.chars().take(max_chars).collect();
    if trimmed.chars().count() > max_chars {
        out.push_str("...");
    }
    out
}
