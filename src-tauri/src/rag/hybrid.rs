//! 混合检索：合并向量相似度与 Tantivy BM25 分数，去重排序。

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct HybridHit {
    pub chunk_id: String,
    pub book_id: String,
    pub chapter_id: String,
    pub chapter_title: String,
    pub text_preview: String,
    pub anchor: Option<String>,
    pub score: f64,
}

pub fn merge_hybrid_results(
    vector_hits: Vec<(String, String, String, String, String, Option<String>)>,
    keyword_hits: Vec<(String, String, String, String, String, Option<String>)>,
    limit: usize,
) -> Vec<HybridHit> {
    const K: f64 = 60.0;
    let mut scores: HashMap<String, (f64, String, String, String, String, Option<String>)> =
        HashMap::new();

    for (rank, (chunk_id, book_id, chapter_id, chapter_title, preview, anchor)) in
        vector_hits.into_iter().enumerate()
    {
        let entry = scores.entry(chunk_id.clone()).or_insert((
            0.0,
            book_id,
            chapter_id,
            chapter_title,
            preview,
            anchor,
        ));
        entry.0 += 1.0 / (K + rank as f64 + 1.0);
    }

    for (rank, (chunk_id, book_id, chapter_id, chapter_title, preview, anchor)) in
        keyword_hits.into_iter().enumerate()
    {
        let entry = scores.entry(chunk_id.clone()).or_insert((
            0.0,
            book_id,
            chapter_id,
            chapter_title,
            preview,
            anchor,
        ));
        entry.0 += 1.0 / (K + rank as f64 + 1.0);
    }

    let mut merged: Vec<HybridHit> = scores
        .into_iter()
        .map(
            |(chunk_id, (score, book_id, chapter_id, chapter_title, text_preview, anchor))| {
                HybridHit {
                    chunk_id,
                    book_id,
                    chapter_id,
                    chapter_title,
                    text_preview,
                    anchor,
                    score,
                }
            },
        )
        .collect();

    merged.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    merged.truncate(limit);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rrf_prefers_items_in_both_lists() {
        let vector = vec![(
            "c1".into(),
            "b1".into(),
            "ch1".into(),
            "第一章".into(),
            "preview1".into(),
            None,
        )];
        let keyword = vec![(
            "c1".into(),
            "b1".into(),
            "ch1".into(),
            "第一章".into(),
            "preview1".into(),
            None,
        )];
        let hits = merge_hybrid_results(vector, keyword, 5);
        assert_eq!(hits[0].chunk_id, "c1");
        assert!(hits[0].score > 0.03);
    }
}
