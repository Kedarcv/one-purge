/// Model routing — select the best model for a given task type.
///
/// Primary: qwen3-next-80b-a3b (MoE, 3B active = fast, 80B total = smart, tool-calling)
/// Fallback chain through proven models.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum TaskType {
    /// Quick tooltip / one-liner descriptions
    QuickSummary,
    /// System analysis, chat, cleanup plans
    Analysis,
    /// JSON structured output (recommendations)
    StructuredOutput,
    /// Deep multi-factor diagnosis
    DeepAnalysis,
    /// Background agent health checks
    AgentCheck,
}

pub struct AiRouter;

impl AiRouter {
    /// Primary model for a task type
    pub fn model_for(task: TaskType) -> &'static str {
        match task {
            // qwen3 MoE: only 3B active params = very fast, 80B total = very smart
            TaskType::QuickSummary => "qwen/qwen3-next-80b-a3b-instruct",
            TaskType::Analysis => "qwen/qwen3-next-80b-a3b-instruct",
            TaskType::StructuredOutput => "mistralai/mistral-nemotron",
            TaskType::DeepAnalysis => "meta/llama-3.3-70b-instruct",
            TaskType::AgentCheck => "qwen/qwen3-next-80b-a3b-instruct",
        }
    }

    /// Fallback chain if primary fails
    pub fn fallbacks_for(task: TaskType) -> Vec<&'static str> {
        match task {
            TaskType::QuickSummary => vec!["meta/llama-3.1-8b-instruct", "google/gemma-3-27b-it"],
            TaskType::Analysis => vec![
                "mistralai/mistral-nemotron",
                "google/gemma-3-27b-it",
                "meta/llama-3.1-8b-instruct",
            ],
            TaskType::StructuredOutput => vec![
                "qwen/qwen3-next-80b-a3b-instruct",
                "google/gemma-3-27b-it",
            ],
            TaskType::DeepAnalysis => vec![
                "qwen/qwen3-next-80b-a3b-instruct",
                "nvidia/nemotron-3-super-120b-a12b",
            ],
            TaskType::AgentCheck => vec![
                "meta/llama-3.1-8b-instruct",
                "google/gemma-3-27b-it",
            ],
        }
    }

    pub fn max_tokens_for(task: TaskType) -> u32 {
        match task {
            TaskType::QuickSummary => 200,
            TaskType::Analysis => 1500,
            TaskType::StructuredOutput => 2048,
            TaskType::DeepAnalysis => 2048,
            TaskType::AgentCheck => 800,
        }
    }

    pub fn temperature_for(task: TaskType) -> f32 {
        match task {
            TaskType::QuickSummary => 0.2,
            TaskType::Analysis => 0.3,
            TaskType::StructuredOutput => 0.1,
            TaskType::DeepAnalysis => 0.3,
            TaskType::AgentCheck => 0.2,
        }
    }
}
