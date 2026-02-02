use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub providers: ProvidersConfig,
    #[serde(default)]
    pub agents: AgentsConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProvidersConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai: Option<ProviderConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anthropic: Option<ProviderConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openrouter: Option<ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_base: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentsConfig {
    #[serde(default)]
    pub defaults: AgentDefaults,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDefaults {
    pub model: String,
    pub workspace: PathBuf,
    pub max_tool_iterations: usize,
}

impl Default for AgentDefaults {
    fn default() -> Self {
        Self {
            model: "gpt-4o".to_string(),
            workspace: PathBuf::from("workspace"),
            max_tool_iterations: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToolsConfig {
    #[serde(flatten)]
    pub config: HashMap<String, serde_json::Value>,
}

impl Config {
    /// Get API key from providers or environment
    pub fn get_api_key(&self) -> Option<String> {
        // Check providers in priority order
        if let Some(ref p) = self.providers.openai {
            if let Some(ref key) = p.api_key {
                return Some(key.clone());
            }
        }
        if let Some(ref p) = self.providers.openrouter {
            if let Some(ref key) = p.api_key {
                return Some(key.clone());
            }
        }
        if let Some(ref p) = self.providers.anthropic {
            if let Some(ref key) = p.api_key {
                return Some(key.clone());
            }
        }
        
        // Fall back to environment
        std::env::var("NANOBOT_API_KEY").ok()
            .or_else(|| std::env::var("OPENAI_API_KEY").ok())
    }

    /// Get API base URL
    pub fn get_api_base(&self) -> String {
        if let Some(ref p) = self.providers.openai {
            if let Some(ref base) = p.api_base {
                return base.clone();
            }
        }
        if let Some(ref p) = self.providers.openrouter {
            if let Some(ref base) = p.api_base {
                return base.clone();
            }
        }
        
        std::env::var("NANOBOT_API_BASE")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string())
    }
}
