use tauri::State;

use crate::ai::router::{AiRouter, TaskType};
use crate::ai::NvidiaAiClient;
use crate::models::ai::*;
use crate::monitor::MonitorState;
use crate::models::process::ProcessSortField;

pub struct AiState {
    pub client: Option<NvidiaAiClient>,
}

impl AiState {
    pub fn new() -> Self {
        // Try to load API key from environment
        let client = std::env::var("NVIDIA_API_KEY").ok().map(|key| {
            let base_url = std::env::var("NVIDIA_LLM_BASE_URL")
                .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".to_string());
            NvidiaAiClient::new(key, base_url)
        });
        Self { client }
    }
}

#[tauri::command]
pub async fn ai_check_connection(
    ai: State<'_, std::sync::Mutex<AiState>>,
) -> Result<AiConnectionStatus, String> {
    let client = {
        let state = ai.lock().map_err(|e| e.to_string())?;
        state.client.as_ref().map(|_| {
            // Clone the relevant info to make request outside lock
            NvidiaAiClient::new_with_defaults(
                std::env::var("NVIDIA_API_KEY").unwrap_or_default(),
            )
        })
    };

    match client {
        Some(c) => Ok(c.check_connection().await),
        None => Ok(AiConnectionStatus {
            connected: false,
            model: None,
            error: Some("No API key configured. Set NVIDIA_API_KEY environment variable.".to_string()),
        }),
    }
}

#[tauri::command]
pub async fn ai_chat(
    ai: State<'_, std::sync::Mutex<AiState>>,
    monitor: State<'_, MonitorState>,
    message: String,
    history: Vec<ChatMessage>,
) -> Result<String, String> {
    let (api_key, base_url) = {
        let state = ai.lock().map_err(|e| e.to_string())?;
        if state.client.is_none() {
            return Err("AI not configured. Set NVIDIA_API_KEY environment variable.".to_string());
        }
        (
            std::env::var("NVIDIA_API_KEY").unwrap_or_default(),
            std::env::var("NVIDIA_LLM_BASE_URL")
                .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".to_string()),
        )
    };

    let client = NvidiaAiClient::new(api_key, base_url);

    // Get system context
    let (snapshot, top_procs) = {
        let mut mon = monitor.lock().map_err(|e| e.to_string())?;
        let snapshot = mon.snapshot();
        let procs = mon.get_processes(&ProcessSortField::Cpu, 10);
        (snapshot, procs)
    };

    let context = crate::ai::prompts::build_system_context(&snapshot, &top_procs);
    let messages = crate::ai::prompts::chat_prompt(&context, &message, &history);

    let model = AiRouter::model_for(TaskType::Analysis);
    let max_tokens = AiRouter::max_tokens_for(TaskType::Analysis);
    let temperature = AiRouter::temperature_for(TaskType::Analysis);

    // Try primary model, then fallbacks
    match client.chat(model, messages.clone(), Some(max_tokens), Some(temperature)).await {
        Ok(response) => Ok(response),
        Err(_) => {
            for fallback in AiRouter::fallbacks_for(TaskType::Analysis) {
                if let Ok(response) = client
                    .chat(fallback, messages.clone(), Some(max_tokens), Some(temperature))
                    .await
                {
                    return Ok(response);
                }
            }
            Err("All AI models unavailable. Please try again later.".to_string())
        }
    }
}

#[tauri::command]
pub async fn ai_analyze_system(
    ai: State<'_, std::sync::Mutex<AiState>>,
    monitor: State<'_, MonitorState>,
) -> Result<String, String> {
    let (api_key, base_url) = {
        let state = ai.lock().map_err(|e| e.to_string())?;
        if state.client.is_none() {
            return Err("AI not configured. Set NVIDIA_API_KEY environment variable.".to_string());
        }
        (
            std::env::var("NVIDIA_API_KEY").unwrap_or_default(),
            std::env::var("NVIDIA_LLM_BASE_URL")
                .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".to_string()),
        )
    };

    let client = NvidiaAiClient::new(api_key, base_url);

    let (snapshot, top_procs) = {
        let mut mon = monitor.lock().map_err(|e| e.to_string())?;
        let snapshot = mon.snapshot();
        let procs = mon.get_processes(&ProcessSortField::Cpu, 15);
        (snapshot, procs)
    };

    let context = crate::ai::prompts::build_system_context(&snapshot, &top_procs);
    let messages = crate::ai::prompts::system_analysis_prompt(&context);

    let model = AiRouter::model_for(TaskType::Analysis);
    let max_tokens = AiRouter::max_tokens_for(TaskType::Analysis);
    let temperature = AiRouter::temperature_for(TaskType::Analysis);

    client
        .chat(model, messages, Some(max_tokens), Some(temperature))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ai_set_api_key(
    ai: State<'_, std::sync::Mutex<AiState>>,
    key: String,
) -> Result<(), String> {
    // Set in environment for this process
    std::env::set_var("NVIDIA_API_KEY", &key);

    let mut state = ai.lock().map_err(|e| e.to_string())?;
    let base_url = std::env::var("NVIDIA_LLM_BASE_URL")
        .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".to_string());
    state.client = Some(NvidiaAiClient::new(key, base_url));
    Ok(())
}
