use anyhow::{Context, Result, anyhow, bail};
use rusqlite::{Connection, params};

use crate::models::{SampleDocument, SearchHit};
use crate::ollama::OllamaClient;

/// Enables extension loading temporarily, loads sqlite-vector, and disables it again.
pub fn load_extension(conn: &Connection, extension_path: &str) -> Result<()> {
    unsafe {
        conn.load_extension_enable()?;
        conn.load_extension(extension_path, None)
            .with_context(|| format!("load sqlite-vector extension: {extension_path}"))?;
        conn.load_extension_disable()?;
    }
    Ok(())
}

/// Recreates the table on each run to keep the sample deterministic.
pub fn initialize_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        DROP TABLE IF EXISTS documents;
        CREATE TABLE documents (
            id INTEGER PRIMARY KEY,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            embedding BLOB NOT NULL
        );
        "#,
    )?;
    Ok(())
}

/// Embeds each document and inserts it as FLOAT32 vector blob.
/// Returns detected embedding dimension for index initialization.
pub fn insert_sample_rows(
    conn: &Connection,
    ollama: &OllamaClient,
    rows: &[SampleDocument],
) -> Result<usize> {
    let mut stmt = conn.prepare(
        "INSERT INTO documents (title, content, embedding) VALUES (?1, ?2, vector_as_f32(?3))",
    )?;
    let mut expected_dimension: Option<usize> = None;
    for row in rows {
        let text_for_embedding = format!("{}\n{}", row.title, row.content);
        let embedding = ollama
            .embed(&text_for_embedding)
            .with_context(|| format!("generate embedding for seed doc: {}", row.title))?;

        if let Some(dim) = expected_dimension {
            if embedding.len() != dim {
                bail!(
                    "embedding dimension mismatch in sample rows: expected {dim}, got {} for title {}",
                    embedding.len(),
                    row.title
                );
            }
        } else {
            expected_dimension = Some(embedding.len());
        }

        let embedding_json = vector_to_json(&embedding)?;
        stmt.execute(params![row.title, row.content, embedding_json])?;
    }
    expected_dimension.ok_or_else(|| anyhow!("no sample rows to insert"))
}

/// Initializes sqlite-vector metadata and builds quantization artifacts.
pub fn initialize_index(conn: &Connection, dimension: usize) -> Result<()> {
    let options = format!("type=FLOAT32,dimension={dimension},distance=COSINE");
    let _: () = conn.query_row(
        "SELECT vector_init('documents', 'embedding', ?1)",
        params![options],
        |_| Ok(()),
    )?;
    let _: () = conn.query_row(
        "SELECT vector_quantize('documents', 'embedding')",
        [],
        |_| Ok(()),
    )?;
    Ok(())
}

/// Exact scan over stored vectors.
pub fn vector_full_scan(conn: &Connection, query: &str) -> Result<Vec<SearchHit>> {
    let mut stmt = conn.prepare(
        r#"
        SELECT d.id, d.title, d.content, v.distance
        FROM vector_full_scan('documents', 'embedding', vector_as_f32(?1), 3) AS v
        JOIN documents AS d ON d.rowid = v.rowid
        ORDER BY v.distance ASC
        "#,
    )?;

    let rows = stmt.query_map(params![query], |row| {
        Ok(SearchHit {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            distance: row.get(3)?,
        })
    })?;

    let mut hits = Vec::new();
    for row in rows {
        hits.push(row?);
    }
    Ok(hits)
}

/// Quantized scan for faster approximate retrieval.
pub fn vector_quantize_scan(conn: &Connection, query: &str) -> Result<Vec<SearchHit>> {
    let mut stmt = conn.prepare(
        r#"
        SELECT d.id, d.title, d.content, v.distance
        FROM vector_quantize_scan('documents', 'embedding', vector_as_f32(?1), 3) AS v
        JOIN documents AS d ON d.rowid = v.rowid
        ORDER BY v.distance ASC
        "#,
    )?;

    let rows = stmt.query_map(params![query], |row| {
        Ok(SearchHit {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            distance: row.get(3)?,
        })
    })?;

    let mut hits = Vec::new();
    for row in rows {
        hits.push(row?);
    }
    Ok(hits)
}

/// Pretty-prints search hits for the CLI output.
pub fn print_hits(hits: &[SearchHit]) {
    for hit in hits {
        println!(
            "  id={} title=\"{}\" distance={:.6}\n    content={}",
            hit.id, hit.title, hit.distance, hit.content
        );
    }
}

/// sqlite-vector expects vectors as JSON string when using vector_as_f32(?).
pub fn vector_to_json(vector: &[f32]) -> Result<String> {
    serde_json::to_string(vector).context("serialize vector to JSON string")
}
