//! nanobot - Lightweight autonomous AI agent in Rust

pub mod config;
pub mod providers;
pub mod tools;
pub mod agent;

pub use config::Config;
pub use agent::Agent;
pub use providers::{Provider, OpenAIProvider};
pub use tools::ToolRegistry;
