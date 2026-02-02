pub mod registry;
pub mod web;
pub mod file;
pub mod exec;

pub use registry::ToolRegistry;

use async_trait::async_trait;
use serde_json::Value;

/// Trait that all tools must implement
#[async_trait]
pub trait Tool: Send + Sync {
    /// Tool name (used in function calling)
    fn name(&self) -> &str;
    
    /// Human-readable description
    fn description(&self) -> &str;
    
    /// JSON Schema for parameters
    fn parameters(&self) -> Value;
    
    /// Execute the tool with given arguments
    async fn execute(&self, args: Value) -> anyhow::Result<String>;
    
    /// Convert to OpenAI tool format
    fn to_openai_tool(&self) -> Value {
        serde_json::json!({
            "type": "function",
            "function": {
                "name": self.name(),
                "description": self.description(),
                "parameters": self.parameters()
            }
        })
    }
}
