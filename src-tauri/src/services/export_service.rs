//! 知识库导出：Markdown / JSON / CSV 等格式，含标注、笔记与书籍元数据。

use crate::models::{Annotation, Book, Chapter, Note};
use crate::services::knowledge_service::KnowledgeExportData;
use std::collections::{HashMap, HashSet};

pub fn sanitize_filename(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "untitled".into();
    }
    trimmed
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else if c.is_whitespace() {
                '-'
            } else {
                c
            }
        })
        .collect()
}

pub fn obsidian_wikilink(label: &str) -> String {
    format!("[[{}]]", label.trim())
}

fn obsidian_wikilink_with_alias(path: &str, alias: &str) -> String {
    format!("[[{path}|{alias}]]")
}

#[derive(Debug, Clone)]
pub struct ExportedFile {
    pub relative_path: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub enum ExportBundle {
    Single {
        content: String,
        default_name: String,
    },
    Vault {
        folder_name: String,
        files: Vec<ExportedFile>,
    },
}

pub fn build_knowledge_export(data: &KnowledgeExportData, format: &str) -> ExportBundle {
    match format {
        "obsidian" => build_obsidian_vault(data),
        "csv" => build_csv_export(data),
        _ => build_combined_markdown(data),
    }
}

pub fn item_count(data: &KnowledgeExportData) -> usize {
    data.notes.len() + data.annotations.len()
}

fn build_combined_markdown(data: &KnowledgeExportData) -> ExportBundle {
    let item_count = item_count(data);
    let mut lines = vec![
        "---".into(),
        "source: ReadBook".into(),
        format!("exported_at: {}", crate::models::now_iso()),
        format!("item_count: {item_count}"),
        "---".into(),
        String::new(),
        "# ReadBook 知识库导出".into(),
        String::new(),
        format!("- 导出时间：{}", crate::models::now_iso()),
        format!("- 笔记：{} 条", data.notes.len()),
        format!("- 标注：{} 条", data.annotations.len()),
        String::new(),
    ];

    if item_count == 0 {
        lines.push("暂无内容可导出。".into());
        return ExportBundle::Single {
            content: lines.join("\n"),
            default_name: "readbook-knowledge.md".into(),
        };
    }

    let mut entries = Vec::new();
    for note in &data.notes {
        entries.push(("note", note.updated_at.as_str(), note.id.as_str()));
    }
    for annotation in &data.annotations {
        entries.push((
            "annotation",
            annotation.updated_at.as_str(),
            annotation.id.as_str(),
        ));
    }
    entries.sort_by(|a, b| b.1.cmp(a.1));

    for (kind, _, id) in entries {
        if kind == "note" {
            if let Some(note) = data.notes.iter().find(|n| n.id == id) {
                lines.push(render_note_section(note, &data.books, false));
            }
        } else if let Some(annotation) = data.annotations.iter().find(|a| a.id == id) {
            lines.push(render_annotation_section(
                annotation,
                &data.books,
                &data.chapters_by_book,
                false,
            ));
        }
    }

    ExportBundle::Single {
        content: lines.join("\n"),
        default_name: "readbook-knowledge.md".into(),
    }
}

fn build_obsidian_vault(data: &KnowledgeExportData) -> ExportBundle {
    let item_count = item_count(data);
    let mut files = Vec::new();
    let mut index_lines = vec![
        "---".into(),
        "source: ReadBook".into(),
        format!("exported_at: {}", crate::models::now_iso()),
        format!("item_count: {item_count}"),
        "---".into(),
        String::new(),
        "# ReadBook 知识库".into(),
        String::new(),
    ];

    if item_count == 0 {
        index_lines.push("暂无内容可导出。".into());
        files.push(ExportedFile {
            relative_path: "索引.md".into(),
            content: index_lines.join("\n"),
        });
        return ExportBundle::Vault {
            folder_name: format!("readbook-vault-{}", export_date_stamp()),
            files,
        };
    }

    let mut used_paths: HashSet<String> = HashSet::new();

    for note in &data.notes {
        let book_title = note
            .book_id
            .as_deref()
            .and_then(|id| data.books.get(id))
            .map(|book| book.title.as_str())
            .unwrap_or("独立笔记");
        let book_dir = sanitize_filename(book_title);
        let base_name = format!("笔记-{}", sanitize_filename(&note.title));
        let file_name = unique_path(format!("{book_dir}/{base_name}.md"), &mut used_paths);
        let wikilink = obsidian_wikilink_with_alias(&file_name.trim_end_matches(".md"), &note.title);
        index_lines.push(format!("- {} {}", obsidian_wikilink(book_title), wikilink));

        files.push(ExportedFile {
            relative_path: file_name.clone(),
            content: render_obsidian_note(note, book_title),
        });
    }

    for annotation in &data.annotations {
        let book_title = data
            .books
            .get(&annotation.book_id)
            .map(|book| book.title.as_str())
            .unwrap_or("未知书籍");
        let book_dir = sanitize_filename(book_title);
        let snippet = if annotation.selected_text.trim().is_empty() {
            "标注".into()
        } else {
            truncate_chars(annotation.selected_text.trim(), 32)
        };
        let base_name = format!("标注-{}", sanitize_filename(&snippet));
        let file_name = unique_path(format!("{book_dir}/{base_name}.md"), &mut used_paths);
        let link_target = file_name.trim_end_matches(".md");
        let wikilink = obsidian_wikilink_with_alias(link_target, &snippet);
        index_lines.push(format!("- {} {}", obsidian_wikilink(book_title), wikilink));

        files.push(ExportedFile {
            relative_path: file_name,
            content: render_obsidian_annotation(
                annotation,
                book_title,
                &data.chapters_by_book,
            ),
        });
    }

    files.insert(
        0,
        ExportedFile {
            relative_path: "索引.md".into(),
            content: index_lines.join("\n"),
        },
    );

    ExportBundle::Vault {
        folder_name: format!("readbook-vault-{}", export_date_stamp()),
        files,
    }
}

fn build_csv_export(data: &KnowledgeExportData) -> ExportBundle {
    let mut lines = vec![
        "kind,book_title,title,content,anchor,mark_type,color,created_at,updated_at".into(),
    ];

    for note in &data.notes {
        let book_title = note
            .book_id
            .as_deref()
            .and_then(|id| data.books.get(id))
            .map(|book| book.title.as_str())
            .unwrap_or("");
        lines.push(csv_row(&[
            "note",
            book_title,
            &note.title,
            &note.content_md,
            note.anchor.as_deref().unwrap_or(""),
            "",
            "",
            &note.created_at,
            &note.updated_at,
        ]));
    }

    for annotation in &data.annotations {
        let book_title = data
            .books
            .get(&annotation.book_id)
            .map(|book| book.title.as_str())
            .unwrap_or("");
        let title = if annotation.selected_text.trim().is_empty() {
            "标注"
        } else {
            annotation.selected_text.trim()
        };
        let content = annotation
            .note_text
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(annotation.selected_text.trim());
        lines.push(csv_row(&[
            "annotation",
            book_title,
            title,
            content,
            &annotation.anchor_value,
            &annotation.mark_type,
            &annotation.color,
            &annotation.created_at,
            &annotation.updated_at,
        ]));
    }

    ExportBundle::Single {
        content: lines.join("\n"),
        default_name: "readbook-knowledge.csv".into(),
    }
}

fn render_note_section(note: &Note, books: &HashMap<String, Book>, obsidian: bool) -> String {
    let book_title = note
        .book_id
        .as_deref()
        .and_then(|id| books.get(id))
        .map(|book| book.title.as_str())
        .unwrap_or("独立笔记");

    let mut lines = vec![String::new()];
    if obsidian {
        lines.push(render_note_frontmatter(note, book_title));
        lines.push(format!("来自 {}", obsidian_wikilink(book_title)));
    } else {
        lines.push(format!("## {}", note.title));
        lines.push(String::new());
        lines.push(format!("- 类型：笔记"));
        lines.push(format!("- 书籍：{book_title}"));
        if let Some(anchor) = note.anchor.as_deref().filter(|a| !a.is_empty()) {
            lines.push(format!("- 锚点：`{anchor}`"));
        }
        lines.push(format!("- 更新：{}", note.updated_at));
        lines.push(String::new());
    }
    lines.push(String::new());
    if note.content_md.trim().is_empty() {
        lines.push("（空笔记）".into());
    } else {
        lines.push(note.content_md.clone());
    }
    lines.push(String::new());
    lines.push("---".into());
    lines.join("\n")
}

fn render_annotation_section(
    annotation: &Annotation,
    books: &HashMap<String, Book>,
    chapters_by_book: &HashMap<String, Vec<Chapter>>,
    obsidian: bool,
) -> String {
    let book_title = books
        .get(&annotation.book_id)
        .map(|book| book.title.as_str())
        .unwrap_or("未知书籍");
    let chapter_label = annotation
        .chapter_id
        .as_deref()
        .and_then(|id| {
            chapters_by_book
                .get(&annotation.book_id)
                .and_then(|chapters| chapters.iter().find(|c| c.id == id))
        })
        .map(|chapter| chapter.title.as_str())
        .unwrap_or("未知章节");

    let heading = if annotation.selected_text.trim().is_empty() {
        "标注".into()
    } else {
        truncate_chars(annotation.selected_text.trim(), 80)
    };

    let mut lines = vec![String::new()];
    if obsidian {
        lines.push(render_annotation_frontmatter(annotation, book_title, chapter_label));
        lines.push(format!("来自 {}", obsidian_wikilink(book_title)));
    } else {
        lines.push(format!("## {heading}"));
        lines.push(String::new());
        lines.push(format!("- 类型：标注"));
        lines.push(format!("- 书籍：{book_title}"));
        lines.push(format!("- 章节：{chapter_label}"));
        lines.push(format!("- 样式：{}", annotation.mark_type));
        lines.push(format!("- 颜色：{}", annotation.color));
        lines.push(format!("- 更新：{}", annotation.updated_at));
        lines.push(String::new());
    }
    if !annotation.selected_text.trim().is_empty() {
        lines.push(format!(
            "> {}",
            annotation.selected_text.replace('\n', "\n> ")
        ));
        lines.push(String::new());
    }
    if let Some(note) = annotation.note_text.as_deref().filter(|n| !n.is_empty()) {
        lines.push("**批注**".into());
        lines.push(String::new());
        lines.push(note.to_string());
        lines.push(String::new());
    }
    lines.push("---".into());
    lines.join("\n")
}

fn render_obsidian_note(note: &Note, book_title: &str) -> String {
    let mut lines = vec![
        render_note_frontmatter(note, book_title),
        String::new(),
        format!("来自 {}", obsidian_wikilink(book_title)),
        String::new(),
    ];
    if note.content_md.trim().is_empty() {
        lines.push("（空笔记）".into());
    } else {
        lines.push(note.content_md.clone());
    }
    lines.push(String::new());
    lines.push(format!("↩ {}", obsidian_wikilink("索引")));
    lines.join("\n")
}

fn render_obsidian_annotation(
    annotation: &Annotation,
    book_title: &str,
    chapters_by_book: &HashMap<String, Vec<Chapter>>,
) -> String {
    let chapter_label = annotation
        .chapter_id
        .as_deref()
        .and_then(|id| {
            chapters_by_book
                .get(&annotation.book_id)
                .and_then(|chapters| chapters.iter().find(|c| c.id == id))
        })
        .map(|chapter| chapter.title.as_str())
        .unwrap_or("未知章节");

    let mut lines = vec![
        render_annotation_frontmatter(annotation, book_title, chapter_label),
        String::new(),
        format!("来自 {}", obsidian_wikilink(book_title)),
        String::new(),
    ];
    if !annotation.selected_text.trim().is_empty() {
        lines.push(format!(
            "> {}",
            annotation.selected_text.replace('\n', "\n> ")
        ));
        lines.push(String::new());
    }
    if let Some(note) = annotation.note_text.as_deref().filter(|n| !n.is_empty()) {
        lines.push("**批注**".into());
        lines.push(String::new());
        lines.push(note.to_string());
        lines.push(String::new());
    }
    lines.push(format!("↩ {}", obsidian_wikilink("索引")));
    lines.join("\n")
}

fn render_note_frontmatter(note: &Note, book_title: &str) -> String {
    let mut fields = vec![
        ("type", "note"),
        ("title", &note.title),
        ("book", book_title),
        ("created_at", &note.created_at),
        ("updated_at", &note.updated_at),
    ];
    if let Some(anchor) = note.anchor.as_deref().filter(|a| !a.is_empty()) {
        fields.push(("anchor", anchor));
    }
    render_frontmatter(&fields)
}

fn render_annotation_frontmatter(
    annotation: &Annotation,
    book_title: &str,
    chapter_label: &str,
) -> String {
    render_frontmatter(&[
        ("type", "annotation"),
        ("book", book_title),
        ("chapter", chapter_label),
        ("mark_type", &annotation.mark_type),
        ("color", &annotation.color),
        ("anchor", &annotation.anchor_value),
        ("created_at", &annotation.created_at),
        ("updated_at", &annotation.updated_at),
    ])
}

fn render_frontmatter(fields: &[(&str, &str)]) -> String {
    let mut lines = vec!["---".into()];
    for (key, value) in fields {
        lines.push(format!("{key}: {}", yaml_escape(value)));
    }
    lines.push("---".into());
    lines.join("\n")
}

fn yaml_escape(value: &str) -> String {
    if value.contains(':')
        || value.contains('\n')
        || value.contains('"')
        || value.starts_with(' ')
        || value.ends_with(' ')
    {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn csv_row(values: &[&str]) -> String {
    values
        .iter()
        .map(|value| {
            let escaped = value.replace('"', "\"\"");
            if escaped.contains(',') || escaped.contains('\n') || escaped.contains('"') {
                format!("\"{escaped}\"")
            } else {
                escaped
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn unique_path(path: String, used: &mut HashSet<String>) -> String {
    if used.insert(path.clone()) {
        return path;
    }
    let (base, ext) = if let Some(dot) = path.rfind('.') {
        (path[..dot].to_string(), path[dot..].to_string())
    } else {
        (path.clone(), String::new())
    };
    let mut index = 2;
    loop {
        let candidate = format!("{base}-{index}{ext}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        index += 1;
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}

fn export_date_stamp() -> String {
    crate::models::now_iso()
        .chars()
        .take(10)
        .collect::<String>()
}

pub fn render_annotations_markdown(
    book: &Book,
    chapters: &[Chapter],
    annotations: &[Annotation],
) -> String {
    let chapter_titles: HashMap<&str, &str> = chapters
        .iter()
        .map(|c| (c.id.as_str(), c.title.as_str()))
        .collect();

    let mut lines = vec![
        format!("# {} — 标注导出", book.title),
        String::new(),
        format!(
            "- 作者：{}",
            book.author.as_deref().unwrap_or("未知")
        ),
        format!("- 导出时间：{}", crate::models::now_iso()),
        format!("- 标注数量：{}", annotations.len()),
        String::new(),
    ];

    if annotations.is_empty() {
        lines.push("暂无标注。".to_string());
        return lines.join("\n");
    }

    for (index, ann) in annotations.iter().enumerate() {
        let chapter_label = ann
            .chapter_id
            .as_deref()
            .and_then(|id| chapter_titles.get(id).copied())
            .unwrap_or("未知章节");

        lines.push(format!("## {}. {}", index + 1, chapter_label));
        lines.push(String::new());
        lines.push(format!("> {}", ann.selected_text.replace('\n', "\n> ")));
        lines.push(String::new());
        lines.push(format!("- 样式：{}", ann.mark_type));
        lines.push(format!("- 颜色：{}", ann.color));
        if let Some(note) = ann.note_text.as_deref().filter(|n| !n.is_empty()) {
            lines.push(String::new());
            lines.push("**笔记**".to_string());
            lines.push(String::new());
            lines.push(note.to_string());
        }
        lines.push(String::new());
        lines.push("---".to_string());
        lines.push(String::new());
    }

    lines.join("\n")
}

pub fn render_notes_markdown(book: &Book, notes: &[Note]) -> String {
    let mut lines = vec![
        format!("# {} — 笔记导出", book.title),
        String::new(),
        format!("- 作者：{}", book.author.as_deref().unwrap_or("未知")),
        format!("- 导出时间：{}", crate::models::now_iso()),
        format!("- 笔记数量：{}", notes.len()),
        String::new(),
    ];

    if notes.is_empty() {
        lines.push("暂无笔记。".to_string());
        return lines.join("\n");
    }

    for (index, note) in notes.iter().enumerate() {
        lines.push(format!("## {}. {}", index + 1, note.title));
        lines.push(String::new());
        if !note.content_md.is_empty() {
            lines.push(note.content_md.clone());
        } else {
            lines.push("（空笔记）".to_string());
        }
        lines.push(String::new());
        lines.push("---".to_string());
        lines.push(String::new());
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{now_iso, Annotation, Book, Chapter, Note};

    fn sample_book(id: &str, title: &str) -> Book {
        let now = now_iso();
        Book {
            id: id.into(),
            title: title.into(),
            author: Some("作者甲".into()),
            publisher: None,
            isbn: None,
            language: None,
            format: "epub".into(),
            file_path: format!("/tmp/{id}.epub"),
            source_import_path: None,
            cover_path: None,
            page_count: None,
            progress: 0.0,
            current_anchor: None,
            index_status: "ready".into(),
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    fn sample_data() -> KnowledgeExportData {
        let now = now_iso();
        let book = sample_book("b1", "测试书");
        KnowledgeExportData {
            notes: vec![Note {
                id: "n1".into(),
                book_id: Some("b1".into()),
                anchor: Some("anchor-1".into()),
                title: "章节笔记".into(),
                content_json: "{}".into(),
                content_md: "笔记正文".into(),
                is_card: 0,
                created_at: now.clone(),
                updated_at: now.clone(),
            }],
            annotations: vec![Annotation {
                id: "a1".into(),
                book_id: "b1".into(),
                chapter_id: Some("c1".into()),
                anchor_type: "text_quote".into(),
                anchor_value: "{}".into(),
                color: "yellow".into(),
                mark_type: "highlight".into(),
                selected_text: "Hello world".into(),
                note_text: Some("我的批注".into()),
                created_at: now.clone(),
                updated_at: now,
            }],
            books: HashMap::from([("b1".into(), book)]),
            chapters_by_book: HashMap::from([(
                "b1".into(),
                vec![Chapter {
                    id: "c1".into(),
                    book_id: "b1".into(),
                    title: "第一章".into(),
                    chapter_index: 0,
                    anchor_start: None,
                    text_cache_path: "/tmp/c1.txt".into(),
                    html_cache_path: None,
                    word_count: Some(100),
                }],
            )]),
        }
    }

    #[test]
    fn renders_annotation_with_chapter_title() {
        let book = sample_book("b1", "测试书");
        let chapters = vec![Chapter {
            id: "c1".into(),
            book_id: "b1".into(),
            title: "第一章".into(),
            chapter_index: 0,
            anchor_start: None,
            text_cache_path: "/tmp/c1.txt".into(),
            html_cache_path: None,
            word_count: Some(100),
        }];
        let annotations = vec![Annotation {
            id: "a1".into(),
            book_id: "b1".into(),
            chapter_id: Some("c1".into()),
            anchor_type: "text_quote".into(),
            anchor_value: "{}".into(),
            color: "yellow".into(),
            mark_type: "highlight".into(),
            selected_text: "Hello world".into(),
            note_text: Some("我的笔记".into()),
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
        }];

        let md = render_annotations_markdown(&book, &chapters, &annotations);
        assert!(md.contains("# 测试书 — 标注导出"));
        assert!(md.contains("## 1. 第一章"));
        assert!(md.contains("> Hello world"));
        assert!(md.contains("我的笔记"));
    }

    #[test]
    fn combined_markdown_includes_frontmatter_and_items() {
        let data = sample_data();
        let bundle = build_knowledge_export(&data, "markdown");
        let ExportBundle::Single { content, .. } = bundle else {
            panic!("expected single file");
        };
        assert!(content.contains("source: ReadBook"));
        assert!(content.contains("## 章节笔记"));
        assert!(content.contains("笔记正文"));
        assert!(content.contains("> Hello world"));
    }

    #[test]
    fn obsidian_vault_creates_index_and_files() {
        let data = sample_data();
        let bundle = build_knowledge_export(&data, "obsidian");
        let ExportBundle::Vault { files, .. } = bundle else {
            panic!("expected vault");
        };
        assert!(files.iter().any(|file| file.relative_path == "索引.md"));
        assert!(files.iter().any(|file| file.relative_path.contains("笔记-章节笔记.md")));
        assert!(files
            .iter()
            .any(|file| file.content.contains("[[测试书]]")));
    }

    #[test]
    fn csv_export_has_header_and_rows() {
        let data = sample_data();
        let bundle = build_knowledge_export(&data, "csv");
        let ExportBundle::Single { content, .. } = bundle else {
            panic!("expected csv file");
        };
        assert!(content.starts_with("kind,book_title,title,content"));
        assert!(content.contains("note,测试书,章节笔记,笔记正文"));
        assert!(content.contains("annotation,测试书,Hello world"));
    }

    #[test]
    fn sanitize_filename_replaces_invalid_chars() {
        assert_eq!(sanitize_filename("Hello/World"), "Hello_World");
        assert_eq!(sanitize_filename("章节笔记"), "章节笔记");
    }
}
