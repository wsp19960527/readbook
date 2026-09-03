//! 文本分块：按段落/长度切分章节正文，供向量嵌入使用。

#[derive(Debug, Clone)]
pub struct TextChunk {
    pub chunk_index: usize,
    pub text: String,
    pub text_preview: String,
    pub token_count: usize,
}

const CHUNK_SIZE: usize = 800;
const CHUNK_OVERLAP: usize = 100;
const MIN_CHUNK: usize = 50;

pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count()
}

pub fn chunk_text(text: &str) -> Vec<TextChunk> {
    let normalized = text.replace("\r\n", "\n");
    if normalized.trim().is_empty() {
        return vec![];
    }

    let paragraphs: Vec<&str> = normalized
        .split('\n')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();

    let mut units = Vec::new();
    if paragraphs.is_empty() {
        units.push(normalized.trim().to_string());
    } else {
        let mut buffer = String::new();
        for para in paragraphs {
            if para.chars().count() > CHUNK_SIZE {
                if !buffer.is_empty() {
                    units.push(buffer.trim().to_string());
                    buffer.clear();
                }
                units.extend(split_long_paragraph(para));
            } else if buffer.is_empty() {
                buffer.push_str(para);
            } else if buffer.chars().count() + para.chars().count() + 1 <= CHUNK_SIZE {
                buffer.push('\n');
                buffer.push_str(para);
            } else {
                units.push(buffer.trim().to_string());
                buffer = para.to_string();
            }
        }
        if !buffer.is_empty() {
            units.push(buffer.trim().to_string());
        }
    }

    merge_short_units(sliding_chunks(&units))
}

fn split_long_paragraph(para: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut start = 0;
    let chars: Vec<char> = para.chars().collect();
    while start < chars.len() {
        let end = (start + CHUNK_SIZE).min(chars.len());
        parts.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start = end.saturating_sub(CHUNK_OVERLAP);
    }
    parts
}

fn sliding_chunks(units: &[String]) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for unit in units {
        if current.is_empty() {
            current = unit.clone();
            continue;
        }
        if current.chars().count() + 1 + unit.chars().count() <= CHUNK_SIZE {
            current.push('\n');
            current.push_str(unit);
        } else {
            chunks.push(current.clone());
            let overlap = tail_chars(&current, CHUNK_OVERLAP);
            current = if overlap.is_empty() {
                unit.clone()
            } else {
                format!("{overlap}\n{unit}")
            };
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn merge_short_units(chunks: Vec<String>) -> Vec<TextChunk> {
    let mut merged = Vec::new();
    let mut buffer = String::new();

    for chunk in chunks {
        if buffer.is_empty() {
            buffer = chunk;
            continue;
        }
        if buffer.chars().count() < MIN_CHUNK {
            buffer.push('\n');
            buffer.push_str(&chunk);
        } else if chunk.chars().count() < MIN_CHUNK {
            buffer.push('\n');
            buffer.push_str(&chunk);
        } else {
            merged.push(buffer);
            buffer = chunk;
        }
    }
    if !buffer.is_empty() {
        merged.push(buffer);
    }

    merged
        .into_iter()
        .enumerate()
        .map(|(chunk_index, text)| {
            let preview_len = text.chars().count().min(200);
            let text_preview: String = text.chars().take(preview_len).collect();
            TextChunk {
                chunk_index,
                token_count: estimate_tokens(&text),
                text_preview,
                text,
            }
        })
        .collect()
}

fn tail_chars(text: &str, count: usize) -> String {
    text.chars().rev().take(count).collect::<String>().chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_long_text_into_multiple_chunks() {
        let text = "段落一。\n".repeat(200);
        let chunks = chunk_text(&text);
        assert!(chunks.len() > 1);
        assert!(chunks[0].text.chars().count() <= CHUNK_SIZE + CHUNK_OVERLAP);
    }

    #[test]
    fn keeps_short_text_as_single_chunk() {
        let chunks = chunk_text("Hello world");
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, "Hello world");
    }
}
