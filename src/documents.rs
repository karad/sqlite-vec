use std::fs;

use anyhow::{Context, Result, bail};

use crate::models::SampleDocument;

/// Imports documents from a plain text file.
/// Accepted formats per line:
/// - title<TAB>content
/// - title\\tcontent
/// - content only (title auto-generated)
pub fn load_documents_from_file(path: &str, sample_count: usize) -> Result<Vec<SampleDocument>> {
    let raw = fs::read_to_string(path).with_context(|| format!("read input text file: {path}"))?;
    let mut rows = Vec::new();

    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let (title, content) = if let Some((left, right)) = trimmed.split_once('\t') {
            (left.trim().to_string(), right.trim().to_string())
        } else if let Some((left, right)) = trimmed.split_once("\\\\t") {
            (left.trim().to_string(), right.trim().to_string())
        } else {
            (format!("Imported #{:03}", idx + 1), trimmed.to_string())
        };

        if !title.is_empty() && !content.is_empty() {
            rows.push(SampleDocument { title, content });
        }

        if rows.len() >= sample_count {
            break;
        }
    }

    if rows.is_empty() {
        bail!("input file has no usable lines: {path}");
    }
    Ok(rows)
}

/// Creates synthetic documents with topic/focus combinations.
/// This yields diverse text while remaining deterministic.
pub fn make_dummy_documents(sample_count: usize) -> Vec<SampleDocument> {
    let domains = [
        (
            "Rust tutorial",
            "ownership, traits, and async programming in Rust",
        ),
        (
            "SQLite indexing",
            "index design and query planning in SQLite",
        ),
        (
            "Pasta recipe",
            "cooking steps and ingredient choices for pasta",
        ),
        ("Mountain travel", "hiking plans, gear, and route decisions"),
        (
            "Database optimization",
            "load testing and performance tuning for databases",
        ),
        (
            "Machine learning",
            "classification model design and evaluation metrics",
        ),
        (
            "Web performance",
            "LCP optimization and cache control strategies",
        ),
        (
            "Team management",
            "project planning and progress review practices",
        ),
        (
            "Cloud architecture",
            "microservices and high-availability design",
        ),
        (
            "Security operations",
            "vulnerability management and incident response",
        ),
        ("Data engineering", "ETL design and data quality management"),
        (
            "Mobile development",
            "UI design and optimization for iOS/Android",
        ),
    ];
    let focuses = [
        "Beginner Guide",
        "Implementation Patterns",
        "Operations Checklist",
        "Troubleshooting",
        "Best Practices",
        "Performance Improvements",
        "Design Review",
        "Automation Strategy",
        "Validation Report",
        "Migration Plan",
    ];

    let mut rows = Vec::with_capacity(sample_count);
    for i in 0..sample_count {
        let (domain_title, domain_body) = domains[i % domains.len()];
        let focus = focuses[(i / domains.len()) % focuses.len()];
        let title = format!("{domain_title} / {focus} #{:03}", i + 1);
        let content = format!(
            "Dummy document about {} with a {} perspective. case_id={:03}, priority={}, batch={}",
            domain_body,
            focus,
            i + 1,
            (i % 5) + 1,
            i / domains.len()
        );
        rows.push(SampleDocument { title, content });
    }
    rows
}
