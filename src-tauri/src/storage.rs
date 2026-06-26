use crate::error::{AppError, AppResult};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct DataPaths {
    pub root: PathBuf,
    pub library: PathBuf,
    #[allow(dead_code)]
    pub data: PathBuf,
    pub db_path: PathBuf,
}

impl DataPaths {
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
        self.data.join("vectors.lance")
    }
}
