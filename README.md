# sqlite-vec Rust CLI sample (with Ollama embeddings)

This project is a minimal end-to-end example using:

- local SQLite
- [`sqlite-vector`](https://github.com/sqliteai/sqlite-vector) extension
- local Ollama (default model: `nomic-embed-text`)

What it demonstrates:

- generating embeddings from text and storing them in SQLite
- converting a text query into an embedding and running vector similarity search

## Prerequisites

### 1. Prepare the `sqlite-vector` extension

Download the binary for your OS from:  
https://github.com/sqliteai/sqlite-vector/releases

Examples:
- macOS: `./vector.dylib`
- Linux: `./vector.so`
- Windows: `./vector.dll`

### 2. Start Ollama and pull the model

```bash
ollama pull nomic-embed-text
```

Make sure `ollama serve` is running before executing this app.

## Run

```bash
cargo run -- <extension_path> [query_text] [db_path] [sample_count] [input_text_file]
```

Argument details:

- `extension_path`: path to the `sqlite-vector` extension library (required)
- `query_text`: query text to search (optional; uses a default text if omitted)
- `db_path`: SQLite file path (optional; default: `sample_vectors.db`)
- `sample_count`: max number of rows to insert (optional; default: `100`)
- `input_text_file`: external text file for import (optional; if omitted, dummy data is generated)

Examples:

```bash
cargo run -- ./vector.dylib
cargo run -- ./vector.dylib "Rust and SQLite optimization"
cargo run -- ./vector.dylib "Rust and SQLite optimization" ./my-vectors.db
cargo run -- ./vector.dylib "Rust and SQLite optimization" ./my-vectors.db 100
cargo run -- ./vector.dylib "Rust and SQLite optimization" ./my-vectors.db 100 ./docs_sample.txt
```

## Environment variables

You can also configure the app using environment variables:

```bash
export SQLITE_VECTOR_PATH=./vector.dylib
export OLLAMA_BASE_URL=http://127.0.0.1:11434
export OLLAMA_MODEL=nomic-embed-text
export SAMPLE_COUNT=100
cargo run
```

## External text file format

If `input_text_file` is provided, documents are loaded from that file.

- one document per line
- format 1: `title<TAB>content`
- format 2: `content` only (title auto-generated as `Imported #NNN`)
- empty lines are ignored
- both actual tab (`\t`) and literal `\\t` separators are supported
- imported rows are capped by `sample_count`

## Processing flow

1. Open SQLite DB
2. Load `sqlite-vector` extension
3. Recreate `documents(id, title, content, embedding)` table
4. Generate embeddings and insert rows via `vector_as_f32(...)`
5. Initialize vector metadata with `vector_init(...)` (dimension auto-detected)
6. Build quantized index with `vector_quantize(...)`
7. Generate embedding for the query text
8. Run Top-3 search with:
   - `vector_full_scan(...)`
   - `vector_quantize_scan(...)`
