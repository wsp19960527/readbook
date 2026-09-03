//! EPUB 元数据解析（标题、作者、封面等）。

use crate::error::{AppError, AppResult};
use crate::parser::ParsedMetadata;
use epub::doc::EpubDoc;
use std::path::Path;

fn meta_value(doc: &EpubDoc<std::io::BufReader<std::fs::File>>, key: &str) -> Option<String> {
    doc.mdata(key).map(|item| item.value.clone())
}

pub fn parse_epub_metadata(path: &Path) -> AppResult<ParsedMetadata> {
    let doc = EpubDoc::new(path)
        .map_err(|e| AppError::ParseError(format!("epub open failed: {e}")))?;

    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    let title = meta_value(&doc, "title").unwrap_or(fallback_title);
    let author = meta_value(&doc, "creator");
    let publisher = meta_value(&doc, "publisher");
    let isbn = meta_value(&doc, "identifier").filter(|id| {
        id.to_lowercase().contains("isbn") || id.chars().any(|c| c.is_ascii_digit())
    });
    let language = meta_value(&doc, "language");
    let page_count = Some(doc.get_num_chapters() as i64);

    Ok(ParsedMetadata {
        title,
        author,
        publisher,
        isbn,
        language,
        format: "epub".to_string(),
        page_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn write_minimal_epub(dir: &Path) -> std::path::PathBuf {
        let epub_path = dir.join("sample.epub");
        let file = File::create(&epub_path).unwrap();
        let mut zip = ZipWriter::new(file);

        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        zip.write_all(b"application/epub+zip").unwrap();

        zip.start_file("META-INF/container.xml", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
        )
        .unwrap();

        zip.start_file("OEBPS/content.opf", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Test Book Title</dc:title>
    <dc:creator>Test Author</dc:creator>
    <dc:language>zh</dc:language>
    <dc:identifier id="uid">urn:isbn:9780000000000</dc:identifier>
  </metadata>
  <manifest>
    <item id="c1" href="chapter.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="c1"/>
  </spine>
</package>"#,
        )
        .unwrap();

        zip.start_file("OEBPS/chapter.xhtml", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><body><p>Hello</p></body></html>"#,
        )
        .unwrap();

        zip.finish().unwrap();
        epub_path
    }

    #[test]
    fn parses_epub_metadata() {
        let dir = tempdir().unwrap();
        let epub_path = write_minimal_epub(dir.path());
        let meta = parse_epub_metadata(&epub_path).unwrap();
        assert_eq!(meta.title, "Test Book Title");
        assert_eq!(meta.author.as_deref(), Some("Test Author"));
        assert_eq!(meta.language.as_deref(), Some("zh"));
        assert_eq!(meta.format, "epub");
    }
}
