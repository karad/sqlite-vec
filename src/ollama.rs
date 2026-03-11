use anyhow::{Context, Result, anyhow, bail};
use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde_json::{Value, json};

/// Thin client for Ollama embedding endpoints.
pub struct OllamaClient {
    pub base_url: String,
    pub model: String,
    http: Client,
}

impl OllamaClient {
    /// Constructs an Ollama client with normalized base URL.
    pub fn new(base_url: String, model: String) -> Result<Self> {
        let http = Client::builder()
            .build()
            .context("build HTTP client for Ollama")?;
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            model,
            http,
        })
    }

    /// Uses /api/embed when available; falls back to /api/embeddings for compatibility.
    pub fn embed(&self, text: &str) -> Result<Vec<f32>> {
        if let Some(vector) = self.try_embed_api_embed(text)? {
            return Ok(vector);
        }
        self.embed_via_api_embeddings(text)
    }

    /// Preferred endpoint in recent Ollama versions.
    fn try_embed_api_embed(&self, text: &str) -> Result<Option<Vec<f32>>> {
        let url = format!("{}/api/embed", self.base_url);
        let response = self
            .http
            .post(&url)
            .json(&json!({
                "model": self.model,
                "input": text
            }))
            .send()
            .with_context(|| format!("request Ollama /api/embed: {url}"))?;

        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .unwrap_or_else(|_| "<unavailable response body>".to_string());
            bail!("Ollama /api/embed failed with {status}: {body}");
        }

        let value: Value = response.json().context("parse Ollama /api/embed JSON")?;
        let vector = extract_embedding(&value)
            .ok_or_else(|| anyhow!("cannot parse embedding from /api/embed response"))?;
        Ok(Some(vector))
    }

    /// Backward-compatible endpoint used by older Ollama versions.
    fn embed_via_api_embeddings(&self, text: &str) -> Result<Vec<f32>> {
        let url = format!("{}/api/embeddings", self.base_url);
        let response = self
            .http
            .post(&url)
            .json(&json!({
                "model": self.model,
                "prompt": text
            }))
            .send()
            .with_context(|| format!("request Ollama /api/embeddings: {url}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .unwrap_or_else(|_| "<unavailable response body>".to_string());
            bail!("Ollama /api/embeddings failed with {status}: {body}");
        }

        let value: Value = response
            .json()
            .context("parse Ollama /api/embeddings JSON")?;
        extract_embedding(&value)
            .ok_or_else(|| anyhow!("cannot parse embedding from /api/embeddings response"))
    }
}

/// Accept both response shapes:
/// - {"embedding": [...]}
/// - {"embeddings": [...]} or {"embeddings": [[...], ...]}
fn extract_embedding(value: &Value) -> Option<Vec<f32>> {
    if let Some(embedding) = value.get("embedding").and_then(value_to_f32_vec) {
        return Some(embedding);
    }
    let embeddings_value = value.get("embeddings")?;
    if let Some(flat) = value_to_f32_vec(embeddings_value) {
        return Some(flat);
    }
    let first = embeddings_value.as_array()?.first()?;
    value_to_f32_vec(first)
}

/// Converts a JSON array of numbers into Vec<f32>.
fn value_to_f32_vec(value: &Value) -> Option<Vec<f32>> {
    let arr = value.as_array()?;
    let mut out = Vec::with_capacity(arr.len());
    for v in arr {
        out.push(v.as_f64()? as f32);
    }
    Some(out)
}
