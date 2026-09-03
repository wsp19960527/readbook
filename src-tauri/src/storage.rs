//! 本地存储路径：统一管理 `~/.readbook` 下的书库、数据库与向量目录。

use crate::error::{AppError, AppResult};
use std::fs;
use std::path::{Path, PathBuf};

/// 用户本地数据路径（均在 home 目录下的 `.readbook`）。
#[derive(Clone)]
pub struct DataPaths {
    /// 根目录，如 `~/.readbook`
    pub root: PathBuf,
    /// 导入的书籍文件副本
    pub library: PathBuf,
    #[allow(dead_code)]
    /// 数据库与向量索引所在目录
    pub data: PathBuf,
    /// SQLite 文件路径
    pub db_path: PathBuf,
}

impl DataPaths {
    /// 首次启动时创建目录；无需用户手动配置。
    pub fn init() -> AppResult<Self> {
        let root = dirs::home_dir()
            .ok_or_else(|| AppError::IoError("cannot resolve home directory".into()))?
            .join(".readbook");

        let library = root.join("library");
        let data = root.join("data");
        let db_path = data.join("readbook.db");

        fs::create_dir_all(&library)?;
        fs::create_dir_all(&data)?;
        fs::create_dir_all(root.join("logs"))?;

        Ok(Self {
            root,
            library,
            data,
            db_path,
        })
    }

    pub fn book_dir(&self, book_id: &str) -> PathBuf {
        self.library.join(book_id)
    }

    pub fn copy_book_file(&self, book_id: &str, source: &Path, format: &str) -> AppResult<String> {
        let book_dir = self.book_dir(book_id);
        fs::create_dir_all(&book_dir)?;

        let dest = book_dir.join(format!("original.{format}"));
        fs::copy(source, &dest)?;
        Ok(dest.to_string_lossy().to_string())
    }

    pub fn vectors_path(&self) -> PathBuf {
        // LanceDB 向量库目录，RAG 索引写入此处
        self.data.join("vectors.lance")
    }
}
