//! 笔记图谱：解析 `[[wikilink]]`、维护 note_links 表、构建 Cytoscape 图数据。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    Annotation, GetNoteGraphFilter, GraphData, GraphEdge, GraphNode, LinkNotesInput, Note,
    NoteLink, now_iso,
};
use regex::Regex;
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet, VecDeque};
use uuid::Uuid;

const LINK_TYPES: &[&str] = &["reference", "related", "contrast"];

pub async fn link_notes(pool: &SqlitePool, input: LinkNotesInput) -> AppResult<NoteLink> {
    if input.source_id == input.target_id {
        return Err(AppError::Other("不能将笔记链接到自身".into()));
    }
    let link_type = normalize_link_type(input.link_type.as_deref().unwrap_or("reference"))?;
    db::get_note(pool, &input.source_id).await?;
    db::get_note(pool, &input.target_id).await?;

    if let Some(existing) =
        db::find_note_link(pool, &input.source_id, &input.target_id, &link_type).await?
    {
        return Ok(existing);
    }

    let link = NoteLink {
        id: Uuid::new_v4().to_string(),
        source_id: input.source_id,
        target_id: input.target_id,
        link_type,
        created_at: now_iso(),
    };
    db::insert_note_link(pool, &link).await?;
    Ok(link)
}

pub async fn unlink_notes(
    pool: &SqlitePool,
    source_id: &str,
    target_id: &str,
    link_type: Option<&str>,
) -> AppResult<()> {
    db::delete_note_link(pool, source_id, target_id, link_type).await
}

pub async fn sync_note_links_from_content(pool: &SqlitePool, note: &Note) -> AppResult<()> {
    let targets = resolve_wikilink_targets(pool, note).await?;
    db::delete_auto_note_links_for_source(pool, &note.id).await?;

    for target_id in targets {
        if target_id == note.id {
            continue;
        }
        let link = NoteLink {
            id: Uuid::new_v4().to_string(),
            source_id: note.id.clone(),
            target_id,
            link_type: "wikilink".into(),
            created_at: now_iso(),
        };
        let _ = db::insert_note_link(pool, &link).await;
    }
    Ok(())
}

pub async fn get_note_graph(
    pool: &SqlitePool,
    filter: GetNoteGraphFilter,
) -> AppResult<GraphData> {
    let include_annotations = filter.include_annotations.unwrap_or(true);
    let depth = filter.depth.unwrap_or(2).clamp(1, 4) as usize;

    let notes = if let Some(book_id) = filter.book_id.as_deref() {
        db::list_notes(pool, Some(book_id)).await?
    } else {
        db::list_notes(pool, None).await?
    };

    let note_ids: HashSet<String> = notes.iter().map(|note| note.id.clone()).collect();
    let annotations = if include_annotations {
        if let Some(book_id) = filter.book_id.as_deref() {
            db::list_annotations(pool, book_id).await?
        } else {
            db::list_annotations_scoped(pool, None).await?
        }
    } else {
        vec![]
    };

    let links = db::list_note_links_for_notes(pool, &note_ids.iter().cloned().collect::<Vec<_>>()).await?;

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut book_titles: HashMap<String, String> = HashMap::new();

    for note in &notes {
        if let Some(book_id) = note.book_id.as_deref() {
            if let Ok(book) = db::get_book(pool, book_id).await {
                book_titles.insert(book_id.to_string(), book.title);
            }
        }
        nodes.push(note_to_graph_node(note, &book_titles));
    }

    for annotation in &annotations {
        if let Ok(book) = db::get_book(pool, &annotation.book_id).await {
            book_titles.insert(book.id.clone(), book.title);
        }
        nodes.push(annotation_to_graph_node(annotation, &book_titles));
        edges.push(GraphEdge {
            id: format!("belongs-annotation-{}", annotation.id),
            source: format!("annotation:{}", annotation.id),
            target: format!("book:{}", annotation.book_id),
            edge_type: "belongs_to".into(),
            label: Some("来自".into()),
        });
    }

    let mut seen_books: HashSet<String> = HashSet::new();
    for note in &notes {
        if let Some(book_id) = note.book_id.as_deref() {
            if seen_books.insert(book_id.to_string()) {
                nodes.push(GraphNode {
                    id: format!("book:{book_id}"),
                    label: book_titles
                        .get(book_id)
                        .cloned()
                        .unwrap_or_else(|| "未知书籍".into()),
                    node_type: "book".into(),
                    book_id: Some(book_id.to_string()),
                    book_title: book_titles.get(book_id).cloned(),
                    preview: None,
                });
            }
            edges.push(GraphEdge {
                id: format!("belongs-note-{}", note.id),
                source: format!("note:{}", note.id),
                target: format!("book:{book_id}"),
                edge_type: "belongs_to".into(),
                label: Some("来自".into()),
            });
        }
    }

    for link in links {
        if !note_ids.contains(&link.source_id) || !note_ids.contains(&link.target_id) {
            continue;
        }
        edges.push(GraphEdge {
            id: link.id.clone(),
            source: format!("note:{}", link.source_id),
            target: format!("note:{}", link.target_id),
            edge_type: link.link_type.clone(),
            label: Some(link_type_label(&link.link_type)),
        });
    }

    if let Some(center_id) = filter.center_id.as_deref() {
        let center_node = normalize_center_id(center_id);
        let (filtered_nodes, filtered_edges) =
            filter_graph_by_depth(&nodes, &edges, &center_node, depth);
        return Ok(GraphData {
            nodes: filtered_nodes,
            edges: filtered_edges,
        });
    }

    Ok(GraphData { nodes, edges })
}

fn note_to_graph_node(note: &Note, book_titles: &HashMap<String, String>) -> GraphNode {
    GraphNode {
        id: format!("note:{}", note.id),
        label: note.title.clone(),
        node_type: "note".into(),
        book_id: note.book_id.clone(),
        book_title: note
            .book_id
            .as_deref()
            .and_then(|id| book_titles.get(id).cloned()),
        preview: truncate_preview(&note.content_md),
    }
}

fn annotation_to_graph_node(
    annotation: &Annotation,
    book_titles: &HashMap<String, String>,
) -> GraphNode {
    let label = if annotation.selected_text.trim().is_empty() {
        "标注".into()
    } else {
        truncate_preview(annotation.selected_text.trim()).unwrap_or_else(|| "标注".into())
    };
    GraphNode {
        id: format!("annotation:{}", annotation.id),
        label,
        node_type: "annotation".into(),
        book_id: Some(annotation.book_id.clone()),
        book_title: book_titles.get(&annotation.book_id).cloned(),
        preview: annotation
            .note_text
            .as_deref()
            .map(|text| truncate_preview(text))
            .flatten(),
    }
}

fn filter_graph_by_depth(
    nodes: &[GraphNode],
    edges: &[GraphEdge],
    center_id: &str,
    depth: usize,
) -> (Vec<GraphNode>, Vec<GraphEdge>) {
    let node_ids: HashSet<String> = nodes.iter().map(|node| node.id.clone()).collect();
    if !node_ids.contains(center_id) {
        return (nodes.to_vec(), edges.to_vec());
    }

    let mut visited: HashSet<String> = HashSet::from([center_id.to_string()]);
    let mut queue = VecDeque::from([(center_id.to_string(), 0usize)]);

    while let Some((current, level)) = queue.pop_front() {
        if level >= depth {
            continue;
        }
        for edge in edges {
            let next = if edge.source == current {
                Some(edge.target.clone())
            } else if edge.target == current {
                Some(edge.source.clone())
            } else {
                None
            };
            if let Some(next_id) = next {
                if visited.insert(next_id.clone()) {
                    queue.push_back((next_id, level + 1));
                }
            }
        }
    }

    let filtered_nodes: Vec<GraphNode> = nodes
        .iter()
        .filter(|node| visited.contains(&node.id))
        .cloned()
        .collect();
    let kept: HashSet<String> = filtered_nodes.iter().map(|n| n.id.clone()).collect();
    let filtered_edges: Vec<GraphEdge> = edges
        .iter()
        .filter(|edge| kept.contains(&edge.source) && kept.contains(&edge.target))
        .cloned()
        .collect();
    (filtered_nodes, filtered_edges)
}

async fn resolve_wikilink_targets(pool: &SqlitePool, note: &Note) -> AppResult<Vec<String>> {
    let re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let mut targets = Vec::new();
    let haystack = format!("{}\n{}", note.title, note.content_md);

    for cap in re.captures_iter(&haystack) {
        let token = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if token.is_empty() {
            continue;
        }
        if let Ok(existing) = db::get_note(pool, token).await {
            targets.push(existing.id);
            continue;
        }
        if let Some(id) = db::find_note_id_by_title(pool, token).await? {
            targets.push(id);
        }
    }

    targets.sort();
    targets.dedup();
    Ok(targets)
}

fn normalize_link_type(raw: &str) -> AppResult<String> {
    if LINK_TYPES.contains(&raw) {
        Ok(raw.into())
    } else {
        Err(AppError::Other(format!("无效链接类型: {raw}")))
    }
}

fn normalize_center_id(center_id: &str) -> String {
    if center_id.contains(':') {
        center_id.to_string()
    } else {
        format!("note:{center_id}")
    }
}

fn link_type_label(link_type: &str) -> String {
    match link_type {
        "related" => "相关".into(),
        "contrast" => "对比".into(),
        "wikilink" => "双链".into(),
        _ => "引用".into(),
    }
}

fn truncate_preview(text: &str) -> Option<String> {
    let compact: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        None
    } else if compact.chars().count() <= 80 {
        Some(compact)
    } else {
        Some(compact.chars().take(80).collect::<String>() + "…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, insert_note};
    use crate::models::Note;

    fn sample_note(id: &str, title: &str, md: &str) -> Note {
        let now = now_iso();
        Note {
            id: id.into(),
            book_id: None,
            anchor: None,
            title: title.into(),
            content_json: r#"{"type":"doc","content":[]}"#.into(),
            content_md: md.into(),
            is_card: 0,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    #[test]
    fn filters_graph_by_depth() {
        let nodes = vec![
            GraphNode {
                id: "note:a".into(),
                label: "A".into(),
                node_type: "note".into(),
                book_id: None,
                book_title: None,
                preview: None,
            },
            GraphNode {
                id: "note:b".into(),
                label: "B".into(),
                node_type: "note".into(),
                book_id: None,
                book_title: None,
                preview: None,
            },
        ];
        let edges = vec![GraphEdge {
            id: "l1".into(),
            source: "note:a".into(),
            target: "note:b".into(),
            edge_type: "reference".into(),
            label: None,
        }];
        let (filtered_nodes, _) = filter_graph_by_depth(&nodes, &edges, "note:a", 1);
        assert_eq!(filtered_nodes.len(), 2);
    }

    #[tokio::test]
    async fn syncs_wikilink_targets() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_note(
            &pool,
            &sample_note("n1", "概念A", "参见 [[n2]]"),
        )
        .await
        .unwrap();
        insert_note(
            &pool,
            &sample_note("n2", "概念B", "内容"),
        )
        .await
        .unwrap();
        let note = db::get_note(&pool, "n1").await.unwrap();
        sync_note_links_from_content(&pool, &note).await.unwrap();
        let links = db::list_note_links_for_notes(&pool, &["n1".into(), "n2".into()])
            .await
            .unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].target_id, "n2");
        assert_eq!(links[0].link_type, "wikilink");
    }
}
