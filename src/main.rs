mod config;
mod db;
mod documents;
mod models;
mod ollama;

use anyhow::{Context, Result, bail};
use rusqlite::Connection;

use crate::config::AppConfig;
use crate::db::{
    initialize_index, initialize_schema, insert_sample_rows, load_extension, print_hits,
    vector_full_scan, vector_quantize_scan, vector_to_json,
};
use crate::documents::{load_documents_from_file, make_dummy_documents};
use crate::ollama::OllamaClient;

/// CLI entry point:
/// 1) parse configuration
/// 2) build/rebuild DB
/// 3) embed + insert documents
/// 4) run vector search
fn main() -> Result<()> {
    let config = AppConfig::from_env_args()?;
    let ollama = OllamaClient::new(config.ollama_base_url.clone(), config.ollama_model.clone())?;

    let conn = Connection::open(&config.db_path)
        .with_context(|| format!("open DB: {}", config.db_path))?;
    load_extension(&conn, &config.extension_path)?;

    let version: String = conn.query_row("SELECT vector_version()", [], |row| row.get(0))?;
    let backend: String = conn.query_row("SELECT vector_backend()", [], |row| row.get(0))?;
    println!("sqlite-vector version: {version} (backend: {backend})");
    println!("ollama endpoint: {}", ollama.base_url);
    println!("ollama model: {}", ollama.model);
    println!("sample rows: {}", config.sample_count);
    if let Some(path) = &config.input_text_path {
        println!("input text file: {path}");
    }

    initialize_schema(&conn)?;
    let documents = match config.input_text_path.as_deref() {
        Some(path) => load_documents_from_file(path, config.sample_count)?,
        None => make_dummy_documents(config.sample_count),
    };
    let dimension = insert_sample_rows(&conn, &ollama, &documents)?;
    initialize_index(&conn, dimension)?;

    let query_vector = ollama
        .embed(&config.query_text)
        .with_context(|| format!("generate query embedding from text: {}", config.query_text))?;
    if query_vector.len() != dimension {
        bail!(
            "query vector dimension mismatch: expected {dimension}, got {}",
            query_vector.len()
        );
    }

    let query_vector_json = vector_to_json(&query_vector)?;
    println!("\nQuery text: {}", config.query_text);

    let full_scan_hits = vector_full_scan(&conn, &query_vector_json)?;
    println!("\nTop-3 (vector_full_scan):");
    print_hits(&full_scan_hits);

    let quantized_hits = vector_quantize_scan(&conn, &query_vector_json)?;
    println!("\nTop-3 (vector_quantize_scan):");
    print_hits(&quantized_hits);

    println!("\nDB file: {}", config.db_path);
    Ok(())
}
