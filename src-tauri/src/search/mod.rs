//! 全文检索：基于 Tantivy 的章节索引与关键词搜索。

mod tantivy_index;

pub use tantivy_index::{index_path, rebuild_index, search_index, ChapterRecord};
