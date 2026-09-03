//! RAG 子系统：文本分块、向量嵌入、LanceDB 存储与混合检索。

pub mod chunker;
pub mod embed;
pub mod hybrid;
pub mod vector_store;

pub use chunker::{chunk_text, TextChunk};
pub use embed::{default_dim_for_model, embed_config, embed_texts, EmbedConfig};
pub use hybrid::{merge_hybrid_results, HybridHit};
pub use vector_store::{
    delete_book_vectors, search_vectors, search_vectors_scoped, upsert_vectors, VectorRecord,
    VectorStoreMeta,
};
