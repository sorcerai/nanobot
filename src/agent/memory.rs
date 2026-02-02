use anyhow::Result;
use chrono::Local;
use std::path::PathBuf;
use tokio::fs;

/// Session memory management
pub struct Memory {
    workspace: PathBuf,
}

impl Memory {
    pub fn new(workspace: PathBuf) -> Self {
        Self { workspace }
    }

    /// Get path to today's memory file
    pub fn today_path(&self) -> PathBuf {
        let date = Local::now().format("%Y-%m-%d").to_string();
        self.workspace.join("memory").join(format!("{}.md", date))
    }

    /// Append to today's memory log
    pub async fn log(&self, content: &str) -> Result<()> {
        let path = self.today_path();
        
        // Ensure memory directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Append with timestamp
        let timestamp = Local::now().format("%H:%M:%S").to_string();
        let entry = format!("\n## {}\n\n{}\n", timestamp, content);
        
        let existing = fs::read_to_string(&path).await.unwrap_or_default();
        fs::write(&path, format!("{}{}", existing, entry)).await?;
        
        Ok(())
    }

    /// Read today's memory
    pub async fn read_today(&self) -> Result<String> {
        let path = self.today_path();
        Ok(fs::read_to_string(path).await.unwrap_or_default())
    }

    /// Read MEMORY.md (long-term memory)
    pub async fn read_long_term(&self) -> Result<String> {
        let path = self.workspace.join("MEMORY.md");
        Ok(fs::read_to_string(path).await.unwrap_or_default())
    }

    /// Append to MEMORY.md
    pub async fn append_long_term(&self, content: &str) -> Result<()> {
        let path = self.workspace.join("MEMORY.md");
        let existing = fs::read_to_string(&path).await.unwrap_or_default();
        fs::write(&path, format!("{}\n{}", existing, content)).await?;
        Ok(())
    }
}
