pub mod api;
pub mod cli;

use crate::types::RewriteError;
use async_trait::async_trait;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ProviderPrompt {
    pub system_prompt: String,
    pub user_prompt: String,
    pub timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct ProviderOutput {
    pub raw_text: String,
    pub provider_used: String,
}

#[async_trait]
pub trait RewriteProvider: Send + Sync {
    async fn complete(&self, prompt: &ProviderPrompt) -> Result<ProviderOutput, RewriteError>;
}
