pub mod types;
pub mod openai;

use async_trait::async_trait;
pub use types::*;

#[async_trait]
pub trait Provider: Send + Sync {
    async fn chat(&self, messages: Vec<Message>, tools: Option<Vec<Tool>>) -> anyhow::Result<LLMResponse>;
}
