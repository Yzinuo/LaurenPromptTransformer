use std::env;
use turing_engine::{LanguageMode, ProviderId, RewriteEngine, RewriteRequest};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("detect");

    let engine = RewriteEngine::new();

    match command {
        "detect" => {
            let statuses = engine.detect_providers();
            let recommended = engine.recommended_provider();
            let summary = serde_json::json!({
                "recommended_provider": recommended,
                "providers": statuses,
            });
            println!("{}", serde_json::to_string_pretty(&summary).unwrap());
        }
        "principles" => {
            let collection = engine.list_principles();
            println!(
                "Loaded {} principles ({} custom), {} demo examples:",
                collection.principles.len(),
                collection.custom_count,
                collection.demo_examples.len()
            );
            for card in &collection.principles {
                println!("  - {} | {} ({})", card.id, card.title_zh, card.source_name);
            }
        }
        "rewrite" => {
            let mut prompt_parts = Vec::new();
            let mut provider_id: Option<ProviderId> = None;
            let mut language_mode = LanguageMode::Auto;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--provider" => {
                        if let Some(val) = args.get(i + 1) {
                            provider_id = match val.as_str() {
                                "api" => Some(ProviderId::Api),
                                "codex-cli" => Some(ProviderId::CodexCli),
                                "agy-cli" => Some(ProviderId::AgyCli),
                                "claude-cli" => Some(ProviderId::ClaudeCli),
                                other => {
                                    eprintln!("Unknown provider: {other}");
                                    std::process::exit(2);
                                }
                            };
                            i += 2;
                            continue;
                        }
                    }
                    "--lang" => {
                        if let Some(val) = args.get(i + 1) {
                            language_mode = match val.as_str() {
                                "auto" => LanguageMode::Auto,
                                "zh" => LanguageMode::Zh,
                                "en" => LanguageMode::En,
                                other => {
                                    eprintln!("Unknown language mode: {other}");
                                    std::process::exit(2);
                                }
                            };
                            i += 2;
                            continue;
                        }
                    }
                    other => prompt_parts.push(other.to_string()),
                }
                i += 1;
            }

            let raw_prompt = prompt_parts.join(" ");
            if raw_prompt.trim().is_empty() {
                eprintln!("Usage: smoke rewrite <raw prompt> [--provider api|codex-cli|agy-cli|claude-cli] [--lang auto|zh|en]");
                std::process::exit(2);
            }

            let req = RewriteRequest {
                raw_prompt,
                language_mode,
                provider_id,
                variation_seed: None,
            };

            match engine.rewrite_prompt(req).await {
                Ok(res) => println!("{}", serde_json::to_string_pretty(&res).unwrap()),
                Err(err) => {
                    eprintln!("{}", serde_json::to_string_pretty(&err).unwrap());
                    std::process::exit(1);
                }
            }
        }
        other => {
            eprintln!("Unknown subcommand: {other}");
            eprintln!("Usage: smoke [detect | principles | rewrite <prompt> [--provider ...] [--lang ...]]");
            std::process::exit(2);
        }
    }
}
