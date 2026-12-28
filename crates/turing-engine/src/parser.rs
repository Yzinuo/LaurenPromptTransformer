use crate::types::{
    HydratedReference, PrincipleCard, RewriteError, RewriteErrorCode, RewriteResult,
};
use chrono::Utc;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct RawReference {
    id: String,
    #[serde(default)]
    reason: String,
}

#[derive(Debug, Deserialize)]
struct RawModelOutput {
    headline: String,
    body: String,
    #[serde(default)]
    highlights: Vec<String>,
    #[serde(default)]
    references: Vec<RawReference>,
}

pub fn parse_and_hydrate(
    raw_text: &str,
    raw_prompt: &str,
    provider_used: &str,
    knowledge_index: &HashMap<String, PrincipleCard>,
) -> Result<RewriteResult, RewriteError> {
    let parsed = extract_raw_output(raw_text).ok_or_else(|| {
        let preview = truncate_preview(raw_text, 240);
        RewriteError::new(
            RewriteErrorCode::ParseFailed,
            "无法从模型返回内容中解析有效的改写 JSON 结构",
            Some(preview),
        )
    })?;

    let headline = parsed.headline.trim().to_string();
    let body = parsed.body.trim().to_string();

    if headline.is_empty() || body.is_empty() {
        return Err(RewriteError::new(
            RewriteErrorCode::ParseFailed,
            "模型返回的改写结果缺少有效的 headline 或 body",
            Some(format!(
                "headline_empty={}, body_empty={}",
                headline.is_empty(),
                body.is_empty()
            )),
        ));
    }

    let mut seen_highlights = HashSet::new();
    let highlights: Vec<String> = parsed
        .highlights
        .into_iter()
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty() && body.contains(h.as_str()))
        .filter(|h| seen_highlights.insert(h.clone()))
        .collect();

    let mut seen_ref_ids = HashSet::new();
    let mut references = Vec::new();
    for raw_ref in parsed.references {
        let ref_id = raw_ref.id.trim();
        if ref_id.is_empty() || !seen_ref_ids.insert(ref_id.to_string()) {
            continue;
        }
        if let Some(card) = knowledge_index.get(ref_id) {
            references.push(HydratedReference {
                principle_id: card.id.clone(),
                title_zh: card.title_zh.clone(),
                source_type: card.source_type.clone(),
                source_name: card.source_name.clone(),
                source_date: card.source_date.clone(),
                source_url: card.source_url.clone(),
                quote: card.quote.clone(),
                quote_zh: card.quote_zh.clone(),
                reason: raw_ref.reason.trim().to_string(),
            });
        }
    }

    Ok(RewriteResult {
        id: Uuid::new_v4().to_string(),
        created_at: Utc::now().to_rfc3339(),
        raw_prompt: raw_prompt.to_string(),
        headline,
        body,
        highlights,
        references,
        provider_used: provider_used.to_string(),
        is_demo: false,
    })
}

fn extract_raw_output(raw_text: &str) -> Option<RawModelOutput> {
    let trimmed = raw_text.trim();
    if trimmed.is_empty() {
        return None;
    }

    // 1. Direct JSON parse
    if let Ok(parsed) = serde_json::from_str::<RawModelOutput>(trimmed) {
        return Some(parsed);
    }

    // 2. Markdown code fences (```json ... ``` or ``` ... ```)
    for block in extract_markdown_fenced_blocks(trimmed) {
        if let Ok(parsed) = serde_json::from_str::<RawModelOutput>(block.trim()) {
            return Some(parsed);
        }
    }

    // 3. Balanced top-level JSON objects anywhere in noisy output
    for candidate in extract_balanced_json_objects(trimmed) {
        if let Ok(parsed) = serde_json::from_str::<RawModelOutput>(candidate) {
            return Some(parsed);
        }
    }

    None
}

fn extract_markdown_fenced_blocks(text: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut rest = text;

    while let Some(start_fence) = rest.find("```") {
        let after_fence = &rest[start_fence + 3..];
        let body_start = match after_fence.find('\n') {
            Some(nl) => nl + 1,
            None => break,
        };
        let content_and_tail = &after_fence[body_start..];
        let Some(end_fence) = content_and_tail.find("```") else {
            break;
        };
        blocks.push(&content_and_tail[..end_fence]);
        rest = &content_and_tail[end_fence + 3..];
    }

    blocks
}

fn extract_balanced_json_objects(text: &str) -> Vec<&str> {
    let mut results = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i;
            let mut depth = 0usize;
            let mut in_string = false;
            let mut escaped = false;
            let mut j = i;
            let mut matched_end = None;

            while j < bytes.len() {
                let b = bytes[j];
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if b == b'\\' {
                        escaped = true;
                    } else if b == b'"' {
                        in_string = false;
                    }
                } else {
                    match b {
                        b'"' => in_string = true,
                        b'{' => depth += 1,
                        b'}' if depth > 0 => {
                            depth -= 1;
                            if depth == 0 {
                                matched_end = Some(j + 1);
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                j += 1;
            }

            if let Some(end) = matched_end {
                results.push(&text[start..end]);
                i = end;
                continue;
            }
        }
        i += 1;
    }

    results
}

fn truncate_preview(text: &str, max_chars: usize) -> String {
    let mut preview: String = text.trim().chars().take(max_chars).collect();
    if text.trim().chars().count() > max_chars {
        preview.push_str("...");
    }
    preview
}
