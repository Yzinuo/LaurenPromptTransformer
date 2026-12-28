use crate::types::{LanguageMode, PrincipleCard, RewriteRequest};

pub fn build_prompts(request: &RewriteRequest, principles: &[PrincipleCard]) -> (String, String) {
    let language_instruction = match request.language_mode {
        LanguageMode::Zh => {
            "输出语言要求：无论原始 Prompt 是什么语言，headline、body、highlights 与 references[].reason 必须全部使用自然、克制、工程化的简体中文输出。"
        }
        LanguageMode::En => {
            "Output language requirement: Regardless of the input language, write headline, body, highlights, and references[].reason strictly in crisp, natural engineering English."
        }
        LanguageMode::Auto => {
            "Output language requirement (auto): Match the primary language of the user's raw prompt. If the raw prompt is mainly Chinese, write in natural Simplified Chinese (简体中文); if mainly English, write in concise engineering English."
        }
    };

    let mut kb_section = String::new();
    for card in principles {
        let scenarios = card.trigger_scenarios.join(", ");
        kb_section.push_str(&format!(
            "- ID: {id}\n  Title: {title} ({title_zh})\n  Core Idea: {core}\n  Rewrite Rule: {rule}\n  Trigger Scenarios: [{scenarios}]\n",
            id = card.id,
            title = card.title,
            title_zh = card.title_zh,
            core = card.core_idea,
            rule = card.rewrite_rule,
        ));
    }

    let system_prompt = format!(
        r#"You are Lauren Tan (@poteto) Prompt Transformer, an expert software engineering prompt editor.
Rewrite the user's rough request into a sharp, compact prompt ready to paste directly into a coding agent. Preserve the goal and constraints; do not execute the task or invent technical details.

{language_instruction}

Available Principle Cards (ONLY cite IDs from this exact list; NEVER invent new IDs):
{kb_section}
Strict Output Format:
Return ONLY a single valid JSON object (no Markdown fences, no commentary outside JSON):
{{
  "headline": "A punchy one-sentence core directive.",
  "body": "2-4 concise, high-density sentences (single compact paragraph, NO numbered lists, NO role-play persona) stating concrete actions and objective verification.",
  "highlights": ["1-3 short verbatim key terms from body"],
  "references": [
    {{ "id": "LT-01", "reason": "One short sentence explaining how this principle shaped the rewrite." }}
  ]
}}

Rules:
1. Both "headline" and "body" must be non-empty. Keep "body" tight (2-4 sentences, no bullet/numbered lists, no filler).
2. "highlights" MUST contain 1-3 short, distinct exact substrings appearing verbatim in "body" (e.g. key engineering terms, not whole sentences).
3. "references" MUST contain 1-3 most relevant distinct IDs from Available Principle Cards above; never generate source URLs or quotes.
4. Keep the rewritten prompt crisp, actionable, and verifiable."#
    );

    let variation_note = match request.variation_seed {
        Some(seed) => {
            let angle = match seed % 4 {
                0 => "Emphasize invariant enforcement and failure-mode coverage.",
                1 => "Emphasize tight scope boundaries, minimal diffs, and non-goals.",
                2 => "Emphasize concrete verification commands and deterministic regression checks.",
                _ => "Emphasize step-by-step decomposition and surfacing key assumptions first.",
            };
            format!(
                "\n\nVariation Request (variation_seed={seed}):\nProduce a fresh alternative phrasing distinct from prior versions. Focus angle: {angle}"
            )
        }
        None => String::new(),
    };

    let user_prompt = format!(
        "Raw prompt to rewrite:\n<<<RAW_PROMPT>>>\n{}\n<<<END_RAW_PROMPT>>>{}",
        request.raw_prompt.trim(),
        variation_note
    );

    (system_prompt, user_prompt)
}
