use super::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::Result;
use std::path::Path;
use tokio::fs;

/// Read file tool
pub struct ReadFileTool;

#[async_trait]
impl Tool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "Read the contents of a file"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the file"
                },
                "offset": {
                    "type": "integer",
                    "description": "Line number to start from (1-indexed)"
                },
                "limit": {
                    "type": "integer", 
                    "description": "Maximum number of lines to read"
                }
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
        
        let content = fs::read_to_string(path).await?;
        
        let offset = args["offset"].as_u64().unwrap_or(1) as usize;
        let limit = args["limit"].as_u64();
        
        let lines: Vec<&str> = content.lines().collect();
        let start = offset.saturating_sub(1);
        
        let selected: Vec<&str> = if let Some(limit) = limit {
            lines.into_iter().skip(start).take(limit as usize).collect()
        } else {
            lines.into_iter().skip(start).collect()
        };
        
        Ok(selected.join("\n"))
    }
}

/// Write file tool
pub struct WriteFileTool;

#[async_trait]
impl Tool for WriteFileTool {
    fn name(&self) -> &str {
        "write_file"
    }

    fn description(&self) -> &str {
        "Write content to a file, creating parent directories if needed"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the file"
                },
                "content": {
                    "type": "string",
                    "description": "Content to write"
                }
            },
            "required": ["path", "content"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
        let content = args["content"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing content parameter"))?;
        
        let path = Path::new(path);
        
        // Create parent directories if needed
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }
        
        fs::write(path, content).await?;
        
        Ok(format!("Successfully wrote {} bytes to {}", content.len(), path.display()))
    }
}

/// Edit file tool
pub struct EditFileTool;

#[async_trait]
impl Tool for EditFileTool {
    fn name(&self) -> &str {
        "edit_file"
    }

    fn description(&self) -> &str {
        "Edit a file by replacing exact text"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the file"
                },
                "old_text": {
                    "type": "string",
                    "description": "Exact text to find"
                },
                "new_text": {
                    "type": "string",
                    "description": "Text to replace with"
                }
            },
            "required": ["path", "old_text", "new_text"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
        let old_text = args["old_text"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing old_text parameter"))?;
        let new_text = args["new_text"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing new_text parameter"))?;
        
        let content = fs::read_to_string(path).await?;
        
        if !content.contains(old_text) {
            anyhow::bail!("old_text not found in file");
        }
        
        let new_content = content.replace(old_text, new_text);
        fs::write(path, &new_content).await?;
        
        Ok(format!("Successfully edited {}", path))
    }
}

/// List directory tool
pub struct ListDirTool;

#[async_trait]
impl Tool for ListDirTool {
    fn name(&self) -> &str {
        "list_dir"
    }

    fn description(&self) -> &str {
        "List the contents of a directory"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Path to the directory"
                }
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let path = args["path"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing path parameter"))?;
        
        let mut entries = fs::read_dir(path).await?;
        let mut results = Vec::new();
        
        while let Some(entry) = entries.next_entry().await? {
            let file_type = entry.file_type().await?;
            let prefix = if file_type.is_dir() { "d " } else { "f " };
            results.push(format!("{}{}", prefix, entry.file_name().to_string_lossy()));
        }
        
        results.sort();
        Ok(results.join("\n"))
    }
}
