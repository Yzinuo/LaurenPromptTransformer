use crate::types::{KnowledgeBase, PrincipleCard, PrincipleCollection};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

const BUILTIN_FIXTURE_JSON: &str = include_str!("../fixtures/sample-principles.json");

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum CustomPrinciplesInput {
    List(Vec<PrincipleCard>),
    Envelope { principles: Vec<PrincipleCard> },
}

#[derive(Debug, Clone)]
pub struct KnowledgeStore {
    builtin: KnowledgeBase,
    custom: Vec<PrincipleCard>,
}

impl KnowledgeStore {
    pub fn load_builtin() -> Self {
        let builtin: KnowledgeBase = serde_json::from_str(BUILTIN_FIXTURE_JSON)
            .expect("built-in sample-principles.json fixture must be valid");
        Self {
            builtin,
            custom: Vec::new(),
        }
    }

    pub fn with_custom(mut self, custom: Vec<PrincipleCard>) -> Self {
        self.custom = custom;
        self
    }

    pub fn collection(&self) -> PrincipleCollection {
        let mut principles = self.builtin.principles.clone();
        principles.extend(self.custom.clone());
        PrincipleCollection {
            principles,
            demo_examples: self.builtin.demo_examples.clone(),
            custom_count: self.custom.len(),
        }
    }

    pub fn all_principles(&self) -> Vec<PrincipleCard> {
        let mut principles = self.builtin.principles.clone();
        principles.extend(self.custom.clone());
        principles
    }

    pub fn custom_principles(&self) -> &[PrincipleCard] {
        &self.custom
    }

    pub fn index_by_id(&self) -> HashMap<String, PrincipleCard> {
        self.all_principles()
            .into_iter()
            .map(|card| (card.id.clone(), card))
            .collect()
    }

    pub fn validate_and_parse_custom(&self, json_text: &str) -> Result<Vec<PrincipleCard>, String> {
        let parsed: CustomPrinciplesInput = serde_json::from_str(json_text)
            .map_err(|e| format!("自定义心法 JSON 解析失败: {e}"))?;

        let cards = match parsed {
            CustomPrinciplesInput::List(list) => list,
            CustomPrinciplesInput::Envelope { principles } => principles,
        };

        if cards.is_empty() {
            return Err("自定义心法列表不能为空".to_string());
        }

        let builtin_ids: HashSet<&str> = self
            .builtin
            .principles
            .iter()
            .map(|p| p.id.as_str())
            .collect();
        let mut seen_custom: HashSet<String> = HashSet::new();

        for (idx, card) in cards.iter().enumerate() {
            let id = card.id.trim();
            if id.is_empty() {
                return Err(format!("第 {} 条心法缺少必填字段 id", idx + 1));
            }
            if builtin_ids.contains(id) {
                return Err(format!("心法 ID '{id}' 与内置知识库冲突，请使用新的唯一 ID"));
            }
            if !seen_custom.insert(id.to_string()) {
                return Err(format!("导入文件中存在重复的心法 ID '{id}'"));
            }

            let required_fields = [
                ("title", card.title.as_str()),
                ("title_zh", card.title_zh.as_str()),
                ("core_idea", card.core_idea.as_str()),
                ("rewrite_rule", card.rewrite_rule.as_str()),
                ("source_name", card.source_name.as_str()),
                ("source_date", card.source_date.as_str()),
                ("source_url", card.source_url.as_str()),
                ("quote", card.quote.as_str()),
                ("quote_zh", card.quote_zh.as_str()),
            ];

            for (field_name, value) in required_fields {
                if value.trim().is_empty() {
                    return Err(format!(
                        "心法 '{id}' 缺少必填字段或内容为空: {field_name}"
                    ));
                }
            }

            let url = card.source_url.trim();
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err(format!(
                    "心法 '{id}' 的 source_url 必须以 http:// 或 https:// 开头"
                ));
            }
        }

        Ok(cards)
    }

    pub fn replace_custom(&mut self, cards: Vec<PrincipleCard>) {
        self.custom = cards;
    }
}
