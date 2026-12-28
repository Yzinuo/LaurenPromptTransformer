use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use turing_engine::{
    ApiPreset, AppSettings, LanguageMode, ProviderId, RewriteEngine, RewriteErrorCode,
    RewriteRequest,
};

#[derive(Debug, Clone)]
struct RecordedHttpRequest {
    path: String,
    headers: String,
    body: Value,
}

struct MockHttpResponse {
    status: u16,
    body: String,
    delay_ms: u64,
}

async fn start_mock_server(
    responses: Vec<MockHttpResponse>,
) -> (String, Arc<Mutex<Vec<RecordedHttpRequest>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
    let recorded = Arc::new(Mutex::new(Vec::new()));

    let q = Arc::clone(&queue);
    let rec = Arc::clone(&recorded);
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let q = Arc::clone(&q);
            let rec = Arc::clone(&rec);
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let mut header_end = None;
                let mut content_length = 0usize;

                loop {
                    let Ok(n) = stream.read(&mut tmp).await else {
                        return;
                    };
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let header_str = String::from_utf8_lossy(&buf[..pos]);
                            for line in header_str.lines() {
                                if let Some((k, v)) = line.split_once(':') {
                                    if k.eq_ignore_ascii_case("content-length") {
                                        content_length = v.trim().parse().unwrap_or(0);
                                    }
                                }
                            }
                        }
                    }
                    if let Some(end) = header_end {
                        if buf.len() >= end + content_length {
                            break;
                        }
                    }
                }

                let end = header_end.unwrap_or(buf.len());
                let header_text = String::from_utf8_lossy(&buf[..end]).to_string();
                let first_line = header_text.lines().next().unwrap_or_default();
                let path = first_line
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_string();
                let body_bytes = &buf[end..buf.len().min(end + content_length)];
                let body_json: Value = serde_json::from_slice(body_bytes).unwrap_or(Value::Null);

                rec.lock().unwrap().push(RecordedHttpRequest {
                    path,
                    headers: header_text,
                    body: body_json,
                });

                let next = q.lock().unwrap().pop_front().unwrap_or(MockHttpResponse {
                    status: 500,
                    body: r#"{"error":{"message":"no mock response queued"}}"#.to_string(),
                    delay_ms: 0,
                });

                if next.delay_ms > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(next.delay_ms)).await;
                }

                let reason = match next.status {
                    200 => "OK",
                    400 => "Bad Request",
                    401 => "Unauthorized",
                    403 => "Forbidden",
                    429 => "Too Many Requests",
                    _ => "Internal Server Error",
                };
                let resp = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    next.status,
                    reason,
                    next.body.len(),
                    next.body
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            });
        }
    });

    (format!("http://{addr}/v1"), recorded)
}

fn chat_completion_body(content: &str) -> String {
    json!({
        "id": "chatcmpl-test",
        "object": "chat.completion",
        "choices": [
            {
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": content
                },
                "finish_reason": "stop"
            }
        ]
    })
    .to_string()
}

#[tokio::test]
async fn api_provider_calls_openai_compatible_endpoint_and_hydrates_response() {
    let model_json = json!({
        "headline": "从根因彻底修复闪退。",
        "body": "复现闪退后排查所有进入同一异常状态的路径并补充回归测试。",
        "highlights": ["回归测试", "不存在的词"],
        "references": [
            { "id": "LT-01", "reason": "要求定位根因并加回归测试" },
            { "id": "LT-FAKE", "reason": "hallucinated" }
        ]
    })
    .to_string();

    let (base_url, recorded) = start_mock_server(vec![MockHttpResponse {
        status: 200,
        body: chat_completion_body(&model_json),
        delay_ms: 0,
    }])
    .await;

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Deepseek,
            api_base_url: base_url,
            api_key: "sk-secret-live-token-999".into(),
            api_model: "deepseek-chat".into(),
            ..AppSettings::default()
        })
        .unwrap();

    let result = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "修一下闪退".into(),
            language_mode: LanguageMode::Zh,
            provider_id: Some(ProviderId::Api),
            variation_seed: None,
        })
        .await
        .unwrap();

    assert_eq!(result.provider_used, "deepseek");
    assert_eq!(result.headline, "从根因彻底修复闪退。");
    assert_eq!(result.highlights, vec!["回归测试"]);
    assert_eq!(result.references.len(), 1);
    assert_eq!(result.references[0].principle_id, "LT-01");

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].path, "/v1/chat/completions");
    assert!(reqs[0]
        .headers
        .contains("Bearer sk-secret-live-token-999"));
    assert_eq!(reqs[0].body["model"], "deepseek-chat");
    assert_eq!(reqs[0].body["response_format"]["type"], "json_object");
}

#[tokio::test]
async fn api_provider_retries_once_without_response_format_on_http_400() {
    let model_json = json!({
        "headline": "明确验收标准。",
        "body": "列出输入输出契约和验证命令后再修改代码。",
        "highlights": ["验证命令"],
        "references": [{ "id": "LT-02", "reason": "验收标准先行" }]
    })
    .to_string();

    let (base_url, recorded) = start_mock_server(vec![
        MockHttpResponse {
            status: 400,
            body: r#"{"error":{"message":"response_format json_object is not supported by this model"}}"#.into(),
            delay_ms: 0,
        },
        MockHttpResponse {
            status: 200,
            body: chat_completion_body(&model_json),
            delay_ms: 0,
        },
    ])
    .await;

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Custom,
            api_base_url: base_url,
            api_key: "sk-custom-key".into(),
            api_model: "my-local-model".into(),
            ..AppSettings::default()
        })
        .unwrap();

    let result = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "帮我重构".into(),
            language_mode: LanguageMode::Zh,
            provider_id: Some(ProviderId::Api),
            variation_seed: None,
        })
        .await
        .unwrap();

    assert_eq!(result.provider_used, "custom");
    assert_eq!(result.headline, "明确验收标准。");

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs.len(), 2, "must retry exactly once without response_format");
    assert!(reqs[0].body.get("response_format").is_some());
    assert!(reqs[1].body.get("response_format").is_none());
}

#[tokio::test]
async fn api_provider_allows_empty_key_for_ollama_and_rejects_empty_key_for_non_ollama() {
    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());

    // Non-ollama preset with empty key -> UNCONFIGURED
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Siliconflow,
            api_key: "   ".into(),
            ..AppSettings::default()
        })
        .unwrap();

    let err = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "fix bug".into(),
            language_mode: LanguageMode::Auto,
            provider_id: Some(ProviderId::Api),
            variation_seed: None,
        })
        .await
        .unwrap_err();
    assert_eq!(err.code, RewriteErrorCode::Unconfigured);

    // Ollama preset with empty key -> succeeds
    let model_json = json!({
        "headline": "Keep scope tight.",
        "body": "Only touch parser.rs and leave storage untouched.",
        "highlights": ["parser.rs"],
        "references": [{ "id": "LT-03", "reason": "Scoped edits" }]
    })
    .to_string();
    let (base_url, recorded) = start_mock_server(vec![MockHttpResponse {
        status: 200,
        body: chat_completion_body(&model_json),
        delay_ms: 0,
    }])
    .await;

    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Ollama,
            api_base_url: base_url,
            api_key: String::new(),
            api_model: "qwen2.5:7b".into(),
            ..AppSettings::default()
        })
        .unwrap();

    let res = engine
        .rewrite_prompt(RewriteRequest {
            raw_prompt: "refactor parser".into(),
            language_mode: LanguageMode::En,
            provider_id: Some(ProviderId::Api),
            variation_seed: None,
        })
        .await
        .unwrap();
    assert_eq!(res.provider_used, "ollama");
    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs.len(), 1);
    assert!(
        !reqs[0].headers.to_lowercase().contains("authorization:"),
        "ollama with empty key should not send empty Authorization header"
    );
}

#[tokio::test]
async fn api_provider_maps_http_and_network_errors_without_leaking_api_key() {
    let secret_key = "sk-SUPER-SECRET-NEVER-LEAK-777";
    let (base_url, _) = start_mock_server(vec![
        MockHttpResponse {
            status: 401,
            body: format!(r#"{{"error":{{"message":"Invalid token {secret_key}"}}}}"#),
            delay_ms: 0,
        },
        MockHttpResponse {
            status: 403,
            body: r#"{"error":{"message":"Forbidden"}}"#.into(),
            delay_ms: 0,
        },
        MockHttpResponse {
            status: 429,
            body: r#"{"error":{"message":"Rate limit exceeded"}}"#.into(),
            delay_ms: 0,
        },
        MockHttpResponse {
            status: 200,
            body: chat_completion_body("plain prose without any json object"),
            delay_ms: 0,
        },
    ])
    .await;

    let dir = tempdir().unwrap();
    let engine = RewriteEngine::with_storage_dir(dir.path().to_path_buf());
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Openai,
            api_base_url: base_url,
            api_key: secret_key.into(),
            api_model: "gpt-4o-mini".into(),
            ..AppSettings::default()
        })
        .unwrap();

    let req = || RewriteRequest {
        raw_prompt: "test".into(),
        language_mode: LanguageMode::Auto,
        provider_id: Some(ProviderId::Api),
        variation_seed: None,
    };

    // 401 -> AUTH_FAILED + redacted API key
    let err401 = engine.rewrite_prompt(req()).await.unwrap_err();
    assert_eq!(err401.code, RewriteErrorCode::AuthFailed);
    assert!(!err401.message.contains(secret_key));
    assert!(
        !err401.detail.as_deref().unwrap_or("").contains(secret_key),
        "API key must NEVER leak in error detail: {:?}",
        err401.detail
    );

    // 403 -> AUTH_FAILED
    let err403 = engine.rewrite_prompt(req()).await.unwrap_err();
    assert_eq!(err403.code, RewriteErrorCode::AuthFailed);

    // 429 -> RATE_LIMITED
    let err429 = engine.rewrite_prompt(req()).await.unwrap_err();
    assert_eq!(err429.code, RewriteErrorCode::RateLimited);

    // 200 with non-JSON prose -> PARSE_FAILED
    let err_parse = engine.rewrite_prompt(req()).await.unwrap_err();
    assert_eq!(err_parse.code, RewriteErrorCode::ParseFailed);

    // Unreachable port -> NETWORK_ERROR + no key leak
    engine
        .save_settings(AppSettings {
            active_provider: ProviderId::Api,
            api_preset: ApiPreset::Custom,
            api_base_url: "http://127.0.0.1:1/v1".into(),
            api_key: secret_key.into(),
            api_model: "test-model".into(),
            cli_timeout_sec: 2,
            ..AppSettings::default()
        })
        .unwrap();

    let err_net = engine.rewrite_prompt(req()).await.unwrap_err();
    assert_eq!(err_net.code, RewriteErrorCode::NetworkError);
    assert!(!err_net.message.contains(secret_key));
    assert!(!err_net.detail.as_deref().unwrap_or("").contains(secret_key));
}
