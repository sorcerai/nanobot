//! nanobot CLI - Lightweight autonomous AI agent

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::EnvFilter;

use nanobot::{Agent, Config, OpenAIProvider};
use nanobot::config::load_config;

#[derive(Parser)]
#[command(name = "nanobot")]
#[command(about = "Lightweight autonomous AI agent", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    
    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the agent with a single message
    Agent {
        /// Message to process
        #[arg(short, long)]
        message: Option<String>,
        
        /// Workspace directory
        #[arg(short, long)]
        workspace: Option<PathBuf>,
    },
    
    /// Start interactive REPL
    Repl {
        /// Workspace directory
        #[arg(short, long)]
        workspace: Option<PathBuf>,
    },
    
    /// Show configuration
    Config,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Setup logging
    let filter = if cli.verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };
    
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    match cli.command {
        Some(Commands::Agent { message, workspace }) => {
            run_agent(message, workspace).await
        }
        Some(Commands::Repl { workspace }) => {
            run_repl(workspace).await
        }
        Some(Commands::Config) => {
            show_config()
        }
        None => {
            // Default to REPL
            run_repl(None).await
        }
    }
}

async fn run_agent(message: Option<String>, workspace: Option<PathBuf>) -> Result<()> {
    let config = load_config()?;
    let mut agent = create_agent(&config, workspace)?;
    agent.init().await?;
    
    let message = match message {
        Some(m) => m,
        None => {
            // Read from stdin
            let stdin = io::stdin();
            let mut input = String::new();
            stdin.lock().read_line(&mut input)?;
            input.trim().to_string()
        }
    };

    if message.is_empty() {
        anyhow::bail!("No message provided");
    }

    let response = agent.process(&message).await?;
    println!("{}", response);
    
    Ok(())
}

async fn run_repl(workspace: Option<PathBuf>) -> Result<()> {
    let config = load_config()?;
    let mut agent = create_agent(&config, workspace)?;
    agent.init().await?;
    
    println!("🐈 nanobot v{}", env!("CARGO_PKG_VERSION"));
    println!("Type your message, or 'quit' to exit.\n");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        stdout.flush()?;
        
        let mut input = String::new();
        stdin.lock().read_line(&mut input)?;
        let input = input.trim();
        
        if input.is_empty() {
            continue;
        }
        
        if input == "quit" || input == "exit" {
            println!("Goodbye!");
            break;
        }

        match agent.process(input).await {
            Ok(response) => {
                println!("\n{}\n", response);
            }
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        }
    }

    Ok(())
}

fn show_config() -> Result<()> {
    let config = load_config()?;
    println!("{}", serde_json::to_string_pretty(&config)?);
    Ok(())
}

fn create_agent(config: &Config, workspace: Option<PathBuf>) -> Result<Agent> {
    let api_key = config.get_api_key()
        .context("No API key configured. Set NANOBOT_API_KEY or configure in ~/.nanobot/config.json")?;
    
    let api_base = config.get_api_base();
    let model = config.agents.defaults.model.clone();
    
    let provider = Arc::new(OpenAIProvider::new(api_key, api_base, model));
    
    let workspace = workspace.unwrap_or_else(|| config.agents.defaults.workspace.clone());
    let max_iterations = config.agents.defaults.max_tool_iterations;
    
    info!("Using workspace: {:?}", workspace);
    
    Ok(Agent::new(provider, workspace, max_iterations))
}
