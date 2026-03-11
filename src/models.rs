/// A source document before embedding.
#[derive(Debug, Clone)]
pub struct SampleDocument {
    pub title: String,
    pub content: String,
}

/// A search result joined from vector scan output + document metadata.
#[derive(Debug)]
pub struct SearchHit {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub distance: f64,
}
