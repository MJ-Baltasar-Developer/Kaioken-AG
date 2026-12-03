use std::sync::OnceLock;

use ag_ast::redact_secrets;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tiktoken_rs::{o200k_base, CoreBPE};

use crate::{AgPromptError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenProvider {
    OpenAi,
    Claude,
    Gemini,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExactCountProvider {
    Gemini,
    Anthropic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorCacheWindow {
    pub min_tokens: usize,
    pub max_min_tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenReport {
    pub tokens: usize,
    pub tokenizer: String,
    pub provider: TokenProvider,
    pub is_estimate: bool,
    pub disclaimer: Option<String>,
    pub cache_window: VendorCacheWindow,
    pub meets_cache_minimum: bool,
}

fn o200k_bpe() -> &'static CoreBPE {
    static BPE: OnceLock<CoreBPE> = OnceLock::new();
    BPE.get_or_init(|| o200k_base().expect("o200k_base tiktoken vocabulary must initialize"))
}

pub fn count_tokens_offline(text: &str, provider: TokenProvider) -> TokenReport {
    let tokens = o200k_bpe().encode_ordinary(text).len();

    let (is_estimate, disclaimer, cache_window) = match provider {
        TokenProvider::OpenAi => (
            false,
            None,
            VendorCacheWindow {
                min_tokens: 1024,
                max_min_tokens: 1024,
            },
        ),
        TokenProvider::Claude => (
            true,
            Some(
                "Offline estimate via o200k_base; use Anthropic /v1/messages/count_tokens for exact counts."
                    .to_string(),
            ),
            VendorCacheWindow {
                min_tokens: 512,
                max_min_tokens: 4096,
            },
        ),
        TokenProvider::Gemini => (
            true,
            Some(
                "Offline estimate via o200k_base; use Google countTokens API for exact counts."
                    .to_string(),
            ),
            VendorCacheWindow {
                min_tokens: 2048,
                max_min_tokens: 4096,
            },
        ),
    };

    TokenReport {
        tokens,
        tokenizer: "o200k_base".to_string(),
        provider,
        is_estimate,
        disclaimer,
        meets_cache_minimum: tokens >= cache_window.min_tokens,
        cache_window,
    }
}

pub async fn count_tokens_exact(
    text: &str,
    provider: ExactCountProvider,
    api_key: &str,
) -> Result<usize> {
    // Enforce secret redaction gate before transmitting any text to an external API.
    let redacted = redact_secrets(text);
    let client = reqwest::Client::new();

    match provider {
        ExactCountProvider::Gemini => {
            let url =
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:countTokens";
            let body = json!({
                "contents": [
                    {
                        "parts": [
                            { "text": redacted.sanitized_text }
                        ]
                    }
                ]
            });

            let resp = client
                .post(url)
                .header("x-goog-api-key", api_key)
                .json(&body)
                .send()
                .await
                .map_err(|e| AgPromptError::Http(e.to_string()))?;

            if !resp.status().is_success() {
                return Err(AgPromptError::Http(format!(
                    "Gemini countTokens returned HTTP {}",
                    resp.status()
                )));
            }

            let payload: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| AgPromptError::Http(e.to_string()))?;
            payload["totalTokens"]
                .as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| {
                    AgPromptError::Http("Gemini countTokens response missing totalTokens".into())
                })
        }
        ExactCountProvider::Anthropic => {
            let url = "https://api.anthropic.com/v1/messages/count_tokens";
            let body = json!({
                "model": "claude-sonnet-4-20250514",
                "messages": [
                    {
                        "role": "user",
                        "content": redacted.sanitized_text
                    }
                ]
            });

            let resp = client
                .post(url)
                .header("x-api-key", api_key)
                .header("anthropic-version", "2023-06-01")
                .json(&body)
                .send()
                .await
                .map_err(|e| AgPromptError::Http(e.to_string()))?;

            if !resp.status().is_success() {
                return Err(AgPromptError::Http(format!(
                    "Anthropic count_tokens returned HTTP {}",
                    resp.status()
                )));
            }

            let payload: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| AgPromptError::Http(e.to_string()))?;
            payload["input_tokens"]
                .as_u64()
                .map(|n| n as usize)
                .ok_or_else(|| {
                    AgPromptError::Http(
                        "Anthropic count_tokens response missing input_tokens".into(),
                    )
                })
        }
    }
}
