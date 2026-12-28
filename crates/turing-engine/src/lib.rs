pub mod knowledge;
pub mod parser;
pub mod prompt;
pub mod provider;
pub mod storage;
pub mod types;

use knowledge::KnowledgeStore;
use provider::api::OpenAiCompatibleProvider;
use provider::cli::{CliKind, CommandRunner, LocalCliProvider, SystemCommandRunner};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use storage::{LocalStorage, MAX_HISTORY_ITEMS};

pub use provider::cli::{
    resolve_executable_in_dirs, CommandOutput, CommandRunError, CommandRunner as CliCommandRunner,
    CommandSpec,
};
pub use provider::{ProviderOutput, ProviderPrompt, RewriteProvider};
pub use types::*;

pub struct RewriteEngine {
    storage: LocalStorage,
    knowledge: RwLock<KnowledgeStore>,
    settings: RwLock<AppSettings>,
    history: RwLock<Vec<RewriteResult>>,
    runner: Arc<dyn CommandRunner>,
    provider_override: Option<Arc<dyn RewriteProvider>>,
}

impl Default for RewriteEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl RewriteEngine {
    pub fn new() -> Self {
        Self::with_storage_dir(storage::default_storage_dir())
    }

    pub fn with_storage_dir(storage_dir: PathBuf) -> Self {
        Self::with_runner(storage_dir, Arc::new(SystemCommandRunner))
    }

    pub fn with_runner(storage_dir: PathBuf, runner: Arc<dyn CommandRunner>) -> Self {
        Self::build(storage_dir, runner, None)
    }

    pub fn with_provider_override(
        storage_dir: PathBuf,
        provider: Arc<dyn RewriteProvider>,
    ) -> Self {
        Self::build(storage_dir, Arc::new(SystemCommandRunner), Some(provider))
    }

    fn build(
        storage_dir: PathBuf,
        runner: Arc<dyn CommandRunner>,
        provider_override: Option<Arc<dyn RewriteProvider>>,
    ) -> Self {
        let storage = LocalStorage::new(storage_dir);
        let settings = storage.load_settings();
        let custom_principles = storage.load_custom_principles();
        let history = storage.load_history();
        let knowledge = KnowledgeStore::load_builtin().with_custom(custom_principles);

        Self {
            storage,
            knowledge: RwLock::new(knowledge),
            settings: RwLock::new(settings),
            history: RwLock::new(history),
            runner,
            provider_override,
        }
    }

    pub fn detect_providers(&self) -> Vec<ProviderStatus> {
        let settings = self.get_settings();
        let api_provider = OpenAiCompatibleProvider::from_settings(&settings);
        let api_available = api_provider.is_configured();
        let api_detail = if api_available {
            let model = if settings.api_model.trim().is_empty() {
                settings.api_preset.default_model()
            } else {
                settings.api_model.trim()
            };
            format!("已配置 {} ({})", settings.api_preset.as_str(), model)
        } else {
            format!(
                "未配置 {} API Key 或模型参数",
                settings.api_preset.as_str()
            )
        };

        let mut statuses = vec![ProviderStatus {
            id: ProviderId::Api,
            label: "API (OpenAI 兼容)".to_string(),
            available: api_available,
            detail: api_detail,
        }];

        for kind in [CliKind::Codex, CliKind::Agy, CliKind::Claude] {
            match self.runner.find_executable(kind.binary_name()) {
                Some(path) => statuses.push(ProviderStatus {
                    id: kind.provider_id(),
                    label: kind.label().to_string(),
                    available: true,
                    detail: path.to_string_lossy().to_string(),
                }),
                None => statuses.push(ProviderStatus {
                    id: kind.provider_id(),
                    label: kind.label().to_string(),
                    available: false,
                    detail: format!("未在 PATH 中检测到 {}", kind.binary_name()),
                }),
            }
        }

        statuses
    }

    pub fn recommended_provider(&self) -> ProviderId {
        let settings = self.get_settings();
        let statuses = self.detect_providers();

        if statuses
            .iter()
            .any(|s| s.id == settings.active_provider && s.available)
        {
            return settings.active_provider;
        }

        for preferred in [
            ProviderId::Api,
            ProviderId::CodexCli,
            ProviderId::AgyCli,
            ProviderId::ClaudeCli,
        ] {
            if statuses.iter().any(|s| s.id == preferred && s.available) {
                return preferred;
            }
        }

        ProviderId::Api
    }

    pub fn get_settings(&self) -> AppSettings {
        self.settings.read().unwrap().clone()
    }

    pub fn save_settings(&self, settings: AppSettings) -> Result<(), String> {
        self.storage.save_settings(&settings)?;
        *self.settings.write().unwrap() = settings;
        Ok(())
    }

    pub fn list_history(&self) -> Vec<RewriteResult> {
        self.history.read().unwrap().clone()
    }

    pub fn clear_history(&self) -> Result<(), String> {
        let mut guard = self.history.write().unwrap();
        self.storage.save_history(&[])?;
        guard.clear();
        Ok(())
    }

    pub fn list_principles(&self) -> PrincipleCollection {
        self.knowledge.read().unwrap().collection()
    }

    pub fn import_custom_principles(&self, json_text: &str) -> Result<usize, String> {
        let mut store = self.knowledge.write().unwrap();
        let cards = store.validate_and_parse_custom(json_text)?;
        self.storage.save_custom_principles(&cards)?;
        let count = cards.len();
        store.replace_custom(cards);
        Ok(count)
    }

    pub async fn rewrite_prompt(
        &self,
        request: RewriteRequest,
    ) -> Result<RewriteResult, RewriteError> {
        if request.raw_prompt.trim().is_empty() {
            return Err(RewriteError::new(
                RewriteErrorCode::Unknown,
                "请输入需要润色的原始 Prompt",
                None,
            ));
        }

        let (principles, index) = {
            let store = self.knowledge.read().unwrap();
            (store.all_principles(), store.index_by_id())
        };

        let settings = self.get_settings();
        let (system_prompt, user_prompt) = prompt::build_prompts(&request, &principles);
        let timeout_secs = settings.cli_timeout_sec.max(1);
        let provider_prompt = ProviderPrompt {
            system_prompt,
            user_prompt,
            timeout: Duration::from_secs(timeout_secs),
        };

        let output = if let Some(provider) = &self.provider_override {
            provider.complete(&provider_prompt).await?
        } else {
            let target_provider = request.provider_id.unwrap_or(settings.active_provider);
            match target_provider {
                ProviderId::Api => {
                    let api_provider = OpenAiCompatibleProvider::from_settings(&settings);
                    api_provider.complete(&provider_prompt).await?
                }
                ProviderId::CodexCli => {
                    let cli = LocalCliProvider::new(CliKind::Codex, Arc::clone(&self.runner));
                    cli.complete(&provider_prompt).await?
                }
                ProviderId::AgyCli => {
                    let cli = LocalCliProvider::new(CliKind::Agy, Arc::clone(&self.runner));
                    cli.complete(&provider_prompt).await?
                }
                ProviderId::ClaudeCli => {
                    let cli = LocalCliProvider::new(CliKind::Claude, Arc::clone(&self.runner));
                    cli.complete(&provider_prompt).await?
                }
            }
        };

        let result = parser::parse_and_hydrate(
            &output.raw_text,
            &request.raw_prompt,
            &output.provider_used,
            &index,
        )?;

        self.append_history(result.clone());

        Ok(result)
    }

    fn append_history(&self, item: RewriteResult) {
        let mut guard = self.history.write().unwrap();
        guard.insert(0, item);
        guard.truncate(MAX_HISTORY_ITEMS);
        let _ = self.storage.save_history(&guard);
    }
}
