use super::{Provider, Message, LLMResponse, ToolCall, Usage};
use async_trait::async_trait;
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use serde_json::json;

pub struct OpenAIProvider {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub client: reqwest::Client,
}

impl OpenAIProvider {
    pub fn new(api_key: String, base_url: String, model: String) -> Self {
        Self {
            api_key,
            base_url,
            model,
            client: reqwest::Client::new(),
        }
    }
}

// OpenAI API specific types
#[derive(Serialize)]
struct OpenAIChatRequest<'a> {
    model: &'a str,
    messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<serde_json::Value>>,
}

#[derive(Serialize)]
struct OpenAIMessage {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<OpenAIToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct OpenAIToolCall {
    id: String,
    #[serde(rename = "type")]
    r#type: String,
    function: OpenAIFunctionCall,
}

#[derive(Serialize, Deserialize)]
struct OpenAIFunctionCall {
    name: String,
    arguments: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessageResponse,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct OpenAIMessageResponse {
    content: Option<String>,
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[async_trait]
impl Provider for OpenAIProvider {
    async fn chat(&self, messages: Vec<Message>, tools: Option<Vec<serde_json::Value>>) -> Result<LLMResponse> {
        let url = format!("{}/chat/completions", self.base_url.trim_end_matches('/'));

        // Convert messages
        let openai_messages: Vec<OpenAIMessage> = messages.into_iter().map(|m| {
            OpenAIMessage {
                role: m.role,
                content: m.content,
                tool_call_id: m.tool_call_id,
                tool_calls: m.tool_calls.map(|tcs| {
                    tcs.into_iter().map(|tc| {
                        OpenAIToolCall {
                            id: tc.id,
                            r#type: "function".to_string(),
                            function: OpenAIFunctionCall {
                                name: tc.name,
                                arguments: tc.arguments.to_string(),
                            },
                        }
                    }).collect()
                }),
            }
        }).collect();

        let request = OpenAIChatRequest {
            model: &self.model,
            messages: openai_messages,
            tools,
        };

        let res = self.client.post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            anyhow::bail!("OpenAI API error: {} - {}", status, text);
        }

        let response: OpenAIResponse = res.json().await?;
        
        let choice = response.choices.first().context("No choices in response")?;
        
        let tool_calls = if let Some(tcs) = &choice.message.tool_calls {
            let mut converted_tcs = Vec::new();
            for tc in tcs {
                let args_json: serde_json::Value = serde_json::from_str(&tc.function.arguments)
                    .unwrap_or_else(|_| json!({})); 
                
                converted_tcs.push(ToolCall {
                    id: tc.id.clone(),
                    name: tc.function.name.clone(),
                    arguments: args_json,
                });
            }
            converted_tcs
        } else {
            Vec::new()
        };

        Ok(LLMResponse {
            content: choice.message.content.clone(),
            tool_calls,
            finish_reason: choice.finish_reason.clone().unwrap_or("unknown".to_string()),
            usage: response.usage.unwrap_or_default(),
        })
    }
}
