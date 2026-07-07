use anyhow::Result;
use reqwest::Client;

use crate::models::ai::*;

pub struct NvidiaAiClient {
    http: Client,
    api_key: String,
    base_url: String,
}

impl NvidiaAiClient {
    pub fn new(api_key: String, base_url: String) -> Self {
        // Ensure base_url ends with /v1
        let base_url = if base_url.ends_with("/v1") {
            base_url
        } else {
            format!("{}/v1", base_url.trim_end_matches('/'))
        };
        Self {
            http: Client::new(),
            api_key,
            base_url,
        }
    }

    pub fn new_with_defaults(api_key: String) -> Self {
        Self::new(api_key, "https://integrate.api.nvidia.com/v1".to_string())
    }

    /// Send a chat completion request
    pub async fn chat(
        &self,
        model: &str,
        messages: Vec<ChatMessage>,
        max_tokens: Option<u32>,
        temperature: Option<f32>,
    ) -> Result<String> {
        let request = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            max_tokens,
            temperature,
            stream: Some(false),
        };

        let response = self
            .http
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("NVIDIA API error ({}): {}", status, body));
        }

        let completion: ChatCompletionResponse = response.json().await?;
        completion
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| anyhow::anyhow!("No response from model"))
    }

    /// List available models
    pub async fn list_models(&self) -> Result<Vec<AiModel>> {
        let response = self
            .http
            .get(format!("{}/models", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(anyhow::anyhow!("NVIDIA API error ({}): {}", status, body));
        }

        let models: ModelsResponse = response.json().await?;
        Ok(models.data)
    }

    /// Quick connectivity check
    pub async fn check_connection(&self) -> AiConnectionStatus {
        match self.list_models().await {
            Ok(_) => AiConnectionStatus {
                connected: true,
                model: Some("qwen/qwen3-next-80b-a3b (MoE 3B active)".to_string()),
                error: None,
            },
            Err(e) => AiConnectionStatus {
                connected: false,
                model: None,
                error: Some(e.to_string()),
            },
        }
    }
}
