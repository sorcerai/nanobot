use super::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::Result;
use tokio::process::Command;
use std::time::Duration;

/// Shell execution tool
pub struct ExecTool {
    timeout: Duration,
}

impl ExecTool {
    pub fn new(timeout_secs: u64) -> Self {
        Self {
            timeout: Duration::from_secs(timeout_secs),
        }
    }
}

impl Default for ExecTool {
    fn default() -> Self {
        Self::new(30)
    }
}

#[async_trait]
impl Tool for ExecTool {
    fn name(&self) -> &str {
        "exec"
    }

    fn description(&self) -> &str {
        "Execute a shell command and return output"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "Shell command to execute"
                },
                "workdir": {
                    "type": "string",
                    "description": "Working directory"
                },
                "timeout": {
                    "type": "integer",
                    "description": "Timeout in seconds"
                }
            },
            "required": ["command"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let command = args["command"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing command parameter"))?;
        
        let workdir = args["workdir"].as_str();
        let timeout = args["timeout"].as_u64()
            .map(Duration::from_secs)
            .unwrap_or(self.timeout);

        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(command);
        
        if let Some(dir) = workdir {
            cmd.current_dir(dir);
        }

        let output = tokio::time::timeout(timeout, cmd.output()).await
            .map_err(|_| anyhow::anyhow!("Command timed out after {:?}", timeout))??;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        let mut result = String::new();
        
        if !stdout.is_empty() {
            result.push_str(&stdout);
        }
        
        if !stderr.is_empty() {
            if !result.is_empty() {
                result.push_str("\n--- stderr ---\n");
            }
            result.push_str(&stderr);
        }

        if !output.status.success() {
            result.push_str(&format!("\n[exit code: {}]", output.status.code().unwrap_or(-1)));
        }

        Ok(result)
    }
}
