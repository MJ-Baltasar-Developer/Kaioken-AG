use ag_ast::redact_secrets;
use genai::adapter::AdapterKind;
use genai::chat::{ChatMessage, ChatRequest};
use genai::resolver::{AuthData, Endpoint, ServiceTargetResolver};
use genai::{Client, ModelIden, ServiceTarget};
use serde::{Deserialize, Serialize};

use crate::{AgPromptError, CompiledPrompt, Result};

pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://localhost:11434/v1/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ByokProvider {
    Gemini,
    Anthropic,
    OpenAi,
    Ollama,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByokConfig {
    pub provider: ByokProvider,
    pub model: String,
    pub api_key: Option<String>,
    pub endpoint: Option<String>,
}

pub async fn refine_with_byok(compiled: &CompiledPrompt, config: &ByokConfig) -> Result<String> {
    // Enforce secret redaction gate before transmitting any prompt to an external/local LLM.
    let redacted_input = redact_secrets(&compiled.prompt_text);

    let provider = config.provider;
    let api_key = config.api_key.clone();
    let endpoint_override = config.endpoint.clone();

    let target_resolver = ServiceTargetResolver::from_resolver_fn(
        move |service_target: ServiceTarget| -> std::result::Result<ServiceTarget, genai::resolver::Error> {
            let model_name = service_target.model.model_name;
            let (adapter, default_env, default_endpoint) = match provider {
                ByokProvider::Gemini => (AdapterKind::Gemini, Some("GEMINI_API_KEY"), None),
                ByokProvider::Anthropic => (AdapterKind::Anthropic, Some("ANTHROPIC_API_KEY"), None),
                ByokProvider::OpenAi => (AdapterKind::OpenAI, Some("OPENAI_API_KEY"), None),
                ByokProvider::Ollama => (AdapterKind::Ollama, None, Some(DEFAULT_OLLAMA_ENDPOINT)),
            };

            let auth = match (&api_key, default_env) {
                (Some(key), _) if !key.trim().is_empty() => AuthData::from_single(key.clone()),
                (_, Some(env_name)) => AuthData::from_env(env_name),
                _ => AuthData::None,
            };

            let endpoint = if let Some(custom) = &endpoint_override {
                Endpoint::from_owned(custom.clone())
            } else if let Some(local) = default_endpoint {
                Endpoint::from_static(local)
            } else {
                service_target.endpoint
            };

            let model = ModelIden::new(adapter, model_name);
            Ok(ServiceTarget {
                endpoint,
                auth,
                model,
            })
        },
    );

    let client = Client::builder()
        .with_service_target_resolver(target_resolver)
        .build()
        .map_err(|e| AgPromptError::Refinement(e.to_string()))?;

    let chat_req = ChatRequest::new(vec![
        ChatMessage::system(
            "Refine this compiled engineering prompt for clarity and conciseness. \
             Preserve the exact 4-section cache-prefix ordering (Static Rules & Architecture, \
             Target References, Constraints & Verification, User Task Delta), never add timestamps \
             or session IDs to the prefix, and preserve all [REDACTED_SECRET] placeholders.",
        ),
        ChatMessage::user(redacted_input.sanitized_text),
    ]);

    let response = client
        .exec_chat(&config.model, chat_req, None)
        .await
        .map_err(|e| AgPromptError::Refinement(e.to_string()))?;

    let refined = response
        .first_text()
        .ok_or_else(|| AgPromptError::Refinement("provider returned empty text response".into()))?;

    Ok(redact_secrets(refined).sanitized_text)
}
