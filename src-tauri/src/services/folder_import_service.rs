//! 批量导入：扫描文件夹、去重（canonical key）、调用 book_service 逐本导入。

use crate::db;
use crate::error::AppResult;
use crate::models::{BookImportResult, ImportFolderResult};
use crate::parser;
use crate::services::book_service::import_book;
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::path::{Path, PathBuf};

const BOOK_EXTENSIONS: &[&str] = &["epub", "pdf", "txt", "mobi", "docx", "html", "htm"];

pub fn is_supported_book_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| BOOK_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn scan_folder(path: &str, recursive: bool) -> AppResult<Vec<PathBuf>> {
    let root = PathBuf::from(path);
    if !root.is_dir() {
        return Err(crate::error::AppError::IoError(format!(
            "not a directory: {path}"
        )));
    }

    let mut files = Vec::new();
    collect_files(&root, recursive, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_files(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> AppResult<()> {
    for entry in std::fs::read_dir(dir).map_err(|e| {
        crate::error::AppError::IoError(format!("read_dir failed: {e}"))
    })? {
        let entry = entry.map_err(|e| crate::error::AppError::IoError(e.to_string()))?;
        let path = entry.path();
        if path.is_dir() {
            if recursive {
                collect_files(&path, recursive, out)?;
            }
            continue;
        }
        if is_supported_book_file(&path) {
            if parser::detect_format(&path).is_ok() {
                out.push(path);
            }
        }
    }
    Ok(())
}

pub async fn import_folder(
    pool: &SqlitePool,
    paths: &DataPaths,
    folder_path: &str,
    recursive: bool,
) -> AppResult<ImportFolderResult> {
    let files = scan_folder(folder_path, recursive)?;
    let mut results = Vec::with_capacity(files.len());
    let mut imported = 0usize;
    let mut skipped = 0usize;

    for file in files {
        let path_str = file.to_string_lossy().to_string();
        if let Some(existing) =
            db::find_book_by_source_import_path(pool, &canonical_import_key(&file)).await?
        {
            skipped += 1;
            results.push(BookImportResult {
                success: true,
                book: Some(existing),
                path: path_str,
                error: Some("已导入，跳过".into()),
            });
            continue;
        }

        let result = import_book(pool, paths, &path_str).await;
        if result.success {
            imported += 1;
        }
        results.push(result);
    }

    Ok(ImportFolderResult {
        scanned: results.len(),
        imported,
        skipped,
        results,
    })
}

pub fn canonical_import_key(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_supported_files_recursively() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.epub"), b"x").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub/b.txt"), b"hello").unwrap();
        fs::write(dir.path().join("ignore.md"), b"nope").unwrap();

        let files = scan_folder(dir.path().to_str().unwrap(), true).unwrap();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn detects_supported_extension() {
        assert!(is_supported_book_file(Path::new("/tmp/book.epub")));
        assert!(!is_supported_book_file(Path::new("/tmp/readme.md")));
    }
}
