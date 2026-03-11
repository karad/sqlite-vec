use std::env;

use anyhow::{Context, Result, bail};

/// Default runtime configuration values.
const DEFAULT_DB_PATH: &str = "sample_vectors.db";
const DEFAULT_MODEL: &str = "nomic-embed-text";
const DEFAULT_OLLAMA_URL: &str = "http://127.0.0.1:11434";
const DEFAULT_QUERY_TEXT: &str = "I want to optimize vector search with Rust and SQLite";
const DEFAULT_SAMPLE_COUNT: usize = 100;

/// Parsed application settings from CLI args and environment variables.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub extension_path: String,
    pub query_text: String,
    pub db_path: String,
    pub sample_count: usize,
    pub input_text_path: Option<String>,
    pub ollama_model: String,
    pub ollama_base_url: String,
}

impl AppConfig {
    /// Parse CLI args and env vars with CLI taking precedence where applicable.
    pub fn from_env_args() -> Result<Self> {
        let mut args = env::args().skip(1);
        let extension_path = match args.next().or_else(|| env::var("SQLITE_VECTOR_PATH").ok()) {
            Some(path) => path,
            None => {
                bail!(
                    "sqlite-vector extension path is required.\n\
                     Usage: cargo run -- <extension_path> [query_text] [db_path] [sample_count] [input_text_file]\n\
                     Or set SQLITE_VECTOR_PATH."
                );
            }
        };

        let query_text = args
            .next()
            .unwrap_or_else(|| DEFAULT_QUERY_TEXT.to_string());
        let db_path = args.next().unwrap_or_else(|| DEFAULT_DB_PATH.to_string());
        let sample_count = match args.next() {
            Some(raw) => raw
                .parse::<usize>()
                .with_context(|| format!("invalid sample_count: {raw}"))?,
            None => env::var("SAMPLE_COUNT")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(DEFAULT_SAMPLE_COUNT),
        };
        let input_text_path = args.next();

        if args.next().is_some() {
            bail!(
                "Too many arguments. Usage: cargo run -- <extension_path> [query_text] [db_path] [sample_count] [input_text_file]"
            );
        }
        if sample_count == 0 {
            bail!("sample_count must be >= 1");
        }

        let ollama_model = env::var("OLLAMA_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string());
        let ollama_base_url =
            env::var("OLLAMA_BASE_URL").unwrap_or_else(|_| DEFAULT_OLLAMA_URL.to_string());

        Ok(Self {
            extension_path,
            query_text,
            db_path,
            sample_count,
            input_text_path,
            ollama_model,
            ollama_base_url,
        })
    }
}
