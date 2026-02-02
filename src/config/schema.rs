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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zai: Option<ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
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
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_workspace")]
    pub workspace: PathBuf,
    #[serde(default = "default_max_iterations")]
    pub max_tool_iterations: usize,
}

fn default_model() -> String {
    "gpt-4o".to_string()
}

fn default_workspace() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".nanobot")
        .join("workspace")
}

fn default_max_iterations() -> usize {
    20
}

impl Default for AgentDefaults {
    fn default() -> Self {
        Self {
            model: default_model(),
            workspace: default_workspace(),
            max_tool_iterations: default_max_iterations(),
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
        if let Some(ref p) = self.providers.zai {
            if let Some(ref key) = p.api_key {
                return Some(key.clone());
            }
        }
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
        if let Some(ref p) = self.providers.zai {
            if let Some(ref base) = p.api_base {
                return base.clone();
            }
        }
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
