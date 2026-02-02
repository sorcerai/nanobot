use super::Tool;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use anyhow::Result;

/// Web search tool using Brave API
pub struct WebSearchTool {
    api_key: String,
    client: reqwest::Client,
}

impl WebSearchTool {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Deserialize)]
struct BraveSearchResponse {
    web: Option<BraveWebResults>,
}

#[derive(Deserialize)]
struct BraveWebResults {
    results: Vec<BraveResult>,
}

#[derive(Deserialize)]
struct BraveResult {
    title: String,
    url: String,
    description: Option<String>,
}

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }

    fn description(&self) -> &str {
        "Search the web and return results with titles, URLs, and snippets"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Search query"
                },
                "count": {
                    "type": "integer",
                    "description": "Number of results (1-10)",
                    "default": 5
                }
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let query = args["query"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing query parameter"))?;
        let count = args["count"].as_u64().unwrap_or(5);

        let response = self.client
            .get("https://api.search.brave.com/res/v1/web/search")
            .header("X-Subscription-Token", &self.api_key)
            .query(&[("q", query), ("count", &count.to_string())])
            .send()
            .await?;

        if !response.status().is_success() {
            anyhow::bail!("Brave search error: {}", response.status());
        }

        let data: BraveSearchResponse = response.json().await?;
        
        let results: Vec<String> = data.web
            .map(|w| w.results)
            .unwrap_or_default()
            .into_iter()
            .map(|r| format!("**{}**\n{}\n{}", r.title, r.url, r.description.unwrap_or_default()))
            .collect();

        Ok(results.join("\n\n"))
    }
}

/// Web fetch tool to extract content from URLs
pub struct WebFetchTool {
    client: reqwest::Client,
}

impl WebFetchTool {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .user_agent("Mozilla/5.0 (compatible; nanobot/1.0)")
                .build()
                .unwrap_or_default(),
        }
    }
}

impl Default for WebFetchTool {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Tool for WebFetchTool {
    fn name(&self) -> &str {
        "web_fetch"
    }

    fn description(&self) -> &str {
        "Fetch a URL and extract readable text content"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "URL to fetch"
                },
                "max_chars": {
                    "type": "integer",
                    "description": "Maximum characters to return",
                    "default": 10000
                }
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let url = args["url"].as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing url parameter"))?;
        let max_chars = args["max_chars"].as_u64().unwrap_or(10000) as usize;

        let response = self.client.get(url).send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Fetch error: {}", response.status());
        }

        let html = response.text().await?;
        
        // Simple text extraction (strip HTML tags)
        // In production, use readability crate
        let text = html
            .replace("<script", "\n<script")
            .replace("</script>", "</script>\n")
            .lines()
            .filter(|l| !l.trim().starts_with("<script"))
            .collect::<Vec<_>>()
            .join("\n");
        
        // Strip remaining HTML tags (simple regex-like approach)
        let mut result = String::new();
        let mut in_tag = false;
        for ch in text.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => result.push(ch),
                _ => {}
            }
        }

        // Clean up whitespace
        let cleaned: String = result
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        Ok(if cleaned.len() > max_chars {
            cleaned[..max_chars].to_string() + "\n[truncated]"
        } else {
            cleaned
        })
    }
}
