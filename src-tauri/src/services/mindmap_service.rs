//! 思维导图：LLM 根据章节/笔记内容生成层级节点结构。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{GenerateMindmapInput, Mindmap, MindmapNode, now_iso};
use crate::services::ai_service::chat_completion;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::fs;
use uuid::Uuid;

const MAX_CHAPTER_HINT: usize = 180;
const MAX_CHAPTERS_IN_PROMPT: usize = 40;

pub async fn generate_mindmap(
    pool: &SqlitePool,
    input: GenerateMindmapInput,
) -> AppResult<Mindmap> {
    let settings = db::load_settings(pool).await?;
    if settings.llm_api_key.trim().is_empty() {
        return Err(AppError::Other(
            "请先在「设置」中填写 API Key 并点击「保存设置」".into(),
        ));
    }

    let book = db::get_book(pool, &input.book_id).await?;
    let chapters = db::list_chapters(pool, &input.book_id).await?;
    if chapters.is_empty() {
        return Err(AppError::Other("本书尚无章节内容，无法生成思维导图".into()));
    }

    let summaries = db::list_summaries(pool, &input.book_id).await?;
    let chapter_summary_map = summaries
        .iter()
        .filter(|summary| summary.summary_type == "chapter")
        .filter_map(|summary| {
            summary
                .chapter_id
                .as_ref()
                .map(|chapter_id| (chapter_id.clone(), summary.content.as_str()))
        })
        .collect::<HashMap<_, _>>();

    let context = build_chapter_context(&chapters, &chapter_summary_map);
    let system = "你是阅读结构化助手。根据书名与章节要点，输出书籍思维导图的 JSON 树。\n\
只输出 JSON，不要 markdown 代码块或解释文字。\n\
格式：{\"title\":\"根节点\",\"children\":[{\"title\":\"子节点\",\"children\":[]}]}\n\
要求：根节点为书名；每章至少一个二级节点；总深度 2-4 层；叶子节点为关键概念或论点；节点 title 简洁（≤20字）。";
    let user = format!(
        "书名：{}\n作者：{}\n\n章节与要点：\n{context}",
        book.title,
        book.author.unwrap_or_default()
    );

    let raw = chat_completion(&settings, system, &user).await?;
    let tree = parse_mindmap_json(&raw)?;
    let normalized = normalize_mindmap_tree(tree, &book.title);
    let content_json = serde_json::to_string(&normalized).map_err(|e| {
        AppError::ParseError(format!("mindmap serialize failed: {e}"))
    })?;

    let mindmap = Mindmap {
        id: Uuid::new_v4().to_string(),
        book_id: input.book_id,
        content_json,
        model: settings.llm_model,
        created_at: now_iso(),
    };
    db::upsert_mindmap(pool, &mindmap).await?;
    Ok(mindmap)
}

pub async fn get_book_mindmap(pool: &SqlitePool, book_id: &str) -> AppResult<Option<Mindmap>> {
    db::get_mindmap(pool, book_id).await
}

fn build_chapter_context(
    chapters: &[crate::models::Chapter],
    chapter_summaries: &HashMap<String, &str>,
) -> String {
    let total = chapters.len();
    let limit = if total > MAX_CHAPTERS_IN_PROMPT {
        MAX_CHAPTERS_IN_PROMPT
    } else {
        total
    };

    let mut lines = Vec::new();
    for chapter in chapters.iter().take(limit) {
        let hint = if let Some(summary) = chapter_summaries.get(&chapter.id) {
            clip_chars(summary, MAX_CHAPTER_HINT)
        } else if let Ok(text) = fs::read_to_string(&chapter.text_cache_path) {
            clip_chars(&text, MAX_CHAPTER_HINT)
        } else {
            String::new()
        };

        if hint.is_empty() {
            lines.push(format!("- {}", chapter.title));
        } else {
            lines.push(format!("- {}：{hint}", chapter.title));
        }
    }

    if total > limit {
        lines.push(format!("- … 另有 {} 章（仅列出前 {limit} 章）", total - limit));
    }

    lines.join("\n")
}

pub fn parse_mindmap_json(raw: &str) -> AppResult<MindmapNode> {
    let json_text = extract_json_payload(raw);
    let node: MindmapNode = serde_json::from_str(&json_text).map_err(|e| {
        AppError::ParseError(format!("思维导图 JSON 解析失败: {e}"))
    })?;
    if node.title.trim().is_empty() {
        return Err(AppError::ParseError("思维导图根节点 title 不能为空".into()));
    }
    Ok(node)
}

pub fn normalize_mindmap_tree(mut root: MindmapNode, book_title: &str) -> MindmapNode {
    root.title = root
        .title
        .trim()
        .chars()
        .take(80)
        .collect::<String>();
    if root.title.is_empty() {
        root.title = book_title.trim().to_string();
    }
    normalize_children(&mut root.children, 1);
    root
}

fn normalize_children(children: &mut Vec<MindmapNode>, depth: usize) {
    if depth >= 5 {
        children.clear();
        return;
    }
    children.retain(|child| !child.title.trim().is_empty());
    if children.len() > 24 {
        children.truncate(24);
    }
    for child in children.iter_mut() {
        child.title = child.title.trim().chars().take(80).collect::<String>();
        normalize_children(&mut child.children, depth + 1);
    }
}

fn extract_json_payload(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("```") {
        let without_fence = trimmed
            .trim_start_matches("```json")
            .trim_start_matches("```JSON")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        return without_fence.to_string();
    }
    trimmed.to_string()
}

fn clip_chars(text: &str, max: usize) -> String {
    let compact: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() <= max {
        compact
    } else {
        format!("{}…", compact.chars().take(max).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_from_code_fence() {
        let raw = r#"```json
{"title":"根","children":[{"title":"章一","children":[]}]}
```"#;
        let tree = parse_mindmap_json(raw).unwrap();
        assert_eq!(tree.title, "根");
        assert_eq!(tree.children.len(), 1);
    }

    #[test]
    fn normalizes_depth_and_titles() {
        let mut deep = MindmapNode {
            title: "  书  ".into(),
            children: vec![MindmapNode {
                title: "A".into(),
                children: vec![MindmapNode {
                    title: "B".into(),
                    children: vec![MindmapNode {
                        title: "C".into(),
                        children: vec![MindmapNode {
                            title: "D".into(),
                            children: vec![MindmapNode {
                                title: "E".into(),
                                children: vec![],
                            }],
                        }],
                    }],
                }],
            }],
        };
        deep = normalize_mindmap_tree(deep, "默认书名");
        assert_eq!(deep.title, "书");
        assert!(deep.children[0].children[0].children[0].children[0].children.is_empty());
    }

    #[test]
    fn rejects_empty_root_title() {
        let err = parse_mindmap_json(r#"{"title":"   ","children":[]}"#).unwrap_err();
        assert!(err.to_string().contains("根节点"));
    }
}
