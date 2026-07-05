//! LLM module — local model inference via llama.cpp OpenAI-compatible API.
//!
//! Two local models on GTX 1650 (4GB VRAM), both on llama.cpp:
//!   BONSAI (port 8084): Ternary-Bonsai-8B-1.58bit-Q1_0 (1.1GB) — ternary structural decisions, routing
//!   FSM230 (port 8083): LiquidFM-2.5-230M-Q4_K_M (small) — fast state-space model, general text

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub enum Model {
    /// Ternary-Bonsai-8B-1.58bit — structured ternary inference (-1/0/+1)
    Bonsai,
    /// LiquidFM-2.5-230M-FSM — fast state-space model for general tasks
    Fsm230,
}

impl Model {
    pub fn endpoint(&self) -> &str {
        match self {
            Model::Bonsai => "http://localhost:8084/v1/chat/completions",
            Model::Fsm230 => "http://localhost:8083/v1/chat/completions",
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Model::Bonsai => "bonsai",
            Model::Fsm230 => "fsm230",
        }
    }
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    max_tokens: u32,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ChoiceMessage,
}

#[derive(Debug, Deserialize)]
struct ChoiceMessage {
    content: String,
    #[serde(default)]
    reasoning_content: Option<String>,
}

pub struct LlmClient {
    client: reqwest::Client,
}

impl LlmClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    /// Send a prompt to a local model and get the response
    pub async fn chat(
        &self,
        model: Model,
        system: &str,
        user: &str,
        max_tokens: u32,
        temperature: f32,
    ) -> Result<String, String> {
        let messages = vec![
            ChatMessage {
                role: "system".to_string(),
                content: system.to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: user.to_string(),
            },
        ];

        let request = ChatRequest {
            model: model.name().to_string(),
            messages,
            max_tokens,
            temperature,
            stop: None,
        };

        let resp = self
            .client
            .post(model.endpoint())
            .json(&request)
            .timeout(std::time::Duration::from_secs(60))
            .send()
            .await
            .map_err(|e| format!("HTTP error: {}", e))?;

        let body: ChatResponse = resp
            .json()
            .await
            .map_err(|e| format!("JSON parse error: {}", e))?;

        let choice = body
            .choices
            .into_iter()
            .next()
            .ok_or("No choices in response".to_string())?;

        // Qwen reasoning model returns empty content with reasoning_content
        let text = if choice.message.content.is_empty() {
            choice
                .message
                .reasoning_content
                .unwrap_or_else(|| "[empty response]".to_string())
        } else {
            choice.message.content
        };

        Ok(text.trim().to_string())
    }

    /// Bonsai ternary check: returns -1, 0, or +1 for a claim
    pub async fn bonsai_ternary(&self, claim: &str) -> Result<i8, String> {
        let response = self
            .chat(
                Model::Bonsai,
                "You are a ternary validator. Respond with exactly one character: + for PROVEN, - for DISPROVEN, 0 for UNKNOWN. No other output.",
                claim,
                2,
                0.0,
            )
            .await?;

        let trimmed = response.trim();
        if trimmed.contains('+') || trimmed.to_lowercase().contains("proven") {
            Ok(1)
        } else if trimmed.contains('-') || trimmed.to_lowercase().contains("disproven") {
            Ok(-1)
        } else {
            Ok(0) // UNKNOWN is the default
        }
    }

    /// FSM230 for general reflection/critique
    pub async fn fsm_reflect(
        &self,
        task: &str,
        outcome: &str,
        context: &str,
    ) -> Result<String, String> {
        self.chat(
            Model::Fsm230,
            "You are a reflective agent. Analyze the task outcome and provide a concise self-critique. Identify root causes of failure. Suggest concrete improvements.",
            &format!(
                "Task: {}\nOutcome: {}\nContext: {}\n\nProvide your reflection:",
                task, outcome, context
            ),
            256,
            0.3,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_endpoints() {
        assert_eq!(Model::Bonsai.endpoint(), "http://localhost:8084/v1/chat/completions");
        assert_eq!(Model::Fsm230.endpoint(), "http://localhost:8083/v1/chat/completions");
        assert_eq!(Model::Bonsai.name(), "bonsai");
        assert_eq!(Model::Fsm230.name(), "fsm230");
    }
}
