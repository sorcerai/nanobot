use anyhow::{Context, Result};
use std::env;
use std::path::PathBuf;
use crate::config::schema::{Config, ProviderConfig};

pub fn load_config() -> Result<Config> {
    // Load .env file if it exists
    dotenvy::dotenv().ok();

    let home = dirs::home_dir().context("Could not determine home directory")?;
    let config_path = home.join(".nanobot/config.json");

    let mut config = if config_path.exists() {
        let content = std::fs::read_to_string(&config_path)
            .context(format!("Failed to read config file at {:?}", config_path))?;
        serde_json::from_str(&content)
            .context("Failed to parse config file")?
    } else {
        Config::default()
    };

    // Override with environment variables
    
    // Agent Defaults
    if let Ok(model) = env::var("NANOBOT_MODEL") {
        config.agents.defaults.model = model;
    }
    if let Ok(workspace) = env::var("NANOBOT_WORKSPACE") {
        config.agents.defaults.workspace = PathBuf::from(workspace);
    }
    if let Ok(iterations) = env::var("NANOBOT_MAX_ITERATIONS") {
        if let Ok(parsed) = iterations.parse() {
            config.agents.defaults.max_tool_iterations = parsed;
        }
    }

    // Providers
    
    // Helper to update provider config
    let update_provider = |provider_config: &mut Option<ProviderConfig>, api_key_var: &str, api_base_var: &str| {
        if let Ok(key) = env::var(api_key_var) {
            let entry = provider_config.get_or_insert(ProviderConfig::default());
            if entry.api_key.is_none() {
                entry.api_key = Some(key);
            }
        }
        if let Ok(base) = env::var(api_base_var) {
            let entry = provider_config.get_or_insert(ProviderConfig::default());
            if entry.api_base.is_none() {
                entry.api_base = Some(base);
            }
        }
    };

    update_provider(&mut config.providers.openai, "OPENAI_API_KEY", "OPENAI_API_BASE");
    update_provider(&mut config.providers.anthropic, "ANTHROPIC_API_KEY", "ANTHROPIC_API_BASE");
    update_provider(&mut config.providers.openrouter, "OPENROUTER_API_KEY", "OPENROUTER_API_BASE");

    // Generic fallback for API key if not set elsewhere, assuming it might belong to the default provider
    // Ideally we'd know which provider is default, but for now we'll just check if NANOBOT_API_KEY is present
    // and if we can infer where it goes. 
    // Given the prompt explicitly mentioned NANOBOT_API_KEY, we'll map it to OpenAI if no other key is set?
    // Or maybe it's just a generic override.
    // Let's implement a simple check: if NANOBOT_API_KEY exists, and we don't have an OpenAI key, set it there.
    if let Ok(nanobot_key) = env::var("NANOBOT_API_KEY") {
         let entry = config.providers.openai.get_or_insert(ProviderConfig::default());
         if entry.api_key.is_none() {
             entry.api_key = Some(nanobot_key);
         }
    }

    Ok(config)
}
