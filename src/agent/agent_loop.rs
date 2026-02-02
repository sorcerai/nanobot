use crate::providers::{Message, Provider};
use crate::tools::{Tool, ToolRegistry};
use crate::tools::{file::*, web::*, exec::*};
use anyhow::Result;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{debug, info};

/// Main agent loop
pub struct Agent {
    provider: Arc<dyn Provider>,
    tools: ToolRegistry,
    workspace: PathBuf,
    max_iterations: usize,
    messages: Vec<Message>,
}

impl Agent {
    pub fn new(
        provider: Arc<dyn Provider>,
        workspace: PathBuf,
        max_iterations: usize,
    ) -> Self {
        Self {
            provider,
            tools: ToolRegistry::new(),
            workspace,
            max_iterations,
            messages: Vec::new(),
        }
    }

    /// Initialize the agent with default tools
    pub async fn init(&mut self) -> Result<()> {
        // Register default tools
        self.tools.register(Arc::new(ReadFileTool));
        self.tools.register(Arc::new(WriteFileTool));
        self.tools.register(Arc::new(EditFileTool));
        self.tools.register(Arc::new(ListDirTool));
        self.tools.register(Arc::new(ExecTool::default()));
        self.tools.register(Arc::new(WebFetchTool::default()));
        
        // Add web_search if BRAVE_API_KEY is set
        if let Ok(api_key) = std::env::var("BRAVE_API_KEY") {
            self.tools.register(Arc::new(WebSearchTool::new(api_key)));
        }
        
        // Load workspace context
        self.load_workspace_context().await?;
        
        Ok(())
    }

    async fn load_workspace_context(&mut self) -> Result<()> {
        // Load AGENTS.md if exists
        let agents_path = self.workspace.join("AGENTS.md");
        if agents_path.exists() {
            let content = tokio::fs::read_to_string(&agents_path).await?;
            self.messages.push(Message::system(format!(
                "# Workspace Context (AGENTS.md)\n\n{}",
                content
            )));
        }
        
        // Load SOUL.md if exists
        let soul_path = self.workspace.join("SOUL.md");
        if soul_path.exists() {
            let content = tokio::fs::read_to_string(&soul_path).await?;
            self.messages.push(Message::system(format!(
                "# Persona (SOUL.md)\n\n{}",
                content
            )));
        }
        
        Ok(())
    }

    /// Process a user message
    pub async fn process(&mut self, input: &str) -> Result<String> {
        self.messages.push(Message::user(input));
        
        let tools = self.tools.to_openai_tools();
        let tools_opt = if tools.is_empty() { None } else { Some(tools) };
        
        for iteration in 0..self.max_iterations {
            debug!("Iteration {}/{}", iteration + 1, self.max_iterations);
            
            let response = self.provider.chat(
                self.messages.clone(),
                tools_opt.clone(),
            ).await?;
            
            // Check for tool calls
            if !response.tool_calls.is_empty() {
                // Add assistant message with tool calls
                self.messages.push(Message {
                    role: "assistant".to_string(),
                    content: response.content.clone(),
                    tool_calls: Some(response.tool_calls.clone().into_iter().map(|tc| {
                        crate::providers::ToolCall {
                            id: tc.id.clone(),
                            name: tc.name.clone(),
                            arguments: tc.arguments.clone(),
                        }
                    }).collect()),
                    tool_call_id: None,
                });
                
                // Execute each tool call
                for tool_call in &response.tool_calls {
                    info!("Executing tool: {}", tool_call.name);
                    
                    let result = match self.tools.execute(&tool_call.name, tool_call.arguments.clone()).await {
                        Ok(output) => output,
                        Err(e) => format!("Error: {}", e),
                    };
                    
                    self.messages.push(Message::tool_result(&tool_call.id, result));
                }
                
                continue;
            }
            
            // No tool calls - return the response
            if let Some(content) = response.content {
                self.messages.push(Message::assistant(&content));
                return Ok(content);
            } else {
                return Ok("(no response)".to_string());
            }
        }
        
        anyhow::bail!("Max iterations ({}) reached", self.max_iterations)
    }
}
