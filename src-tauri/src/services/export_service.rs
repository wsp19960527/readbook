use crate::models::{Annotation, Book, Chapter};
use std::collections::HashMap;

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

pub fn render_notes_markdown(book: &Book, notes: &[crate::models::Note]) -> String {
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

    fn sample_book() -> Book {
        Book {
            id: "b1".into(),
            title: "测试书".into(),
            author: Some("作者甲".into()),
            publisher: None,
            isbn: None,
            language: None,
            format: "epub".into(),
            file_path: "/tmp/book.epub".into(),
            cover_path: None,
            page_count: None,
            progress: 0.0,
            current_anchor: None,
            index_status: "pending".into(),
            status: "active".into(),
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn renders_annotation_with_chapter_title() {
        let book = sample_book();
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
    fn renders_empty_state() {
        let book = sample_book();
        let md = render_annotations_markdown(&book, &[], &[]);
        assert!(md.contains("暂无标注"));
    }
}
