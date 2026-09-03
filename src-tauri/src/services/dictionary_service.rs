//! 词典查询：本地 SQLite 词库 lookup，阅读器划词释义。

use crate::error::{AppError, AppResult};
use crate::models::DictResult;
use sqlx::SqlitePool;

pub async fn lookup_word(pool: &SqlitePool, word: &str, lang: Option<&str>) -> AppResult<DictResult> {
    let normalized = normalize_word(word);
    if normalized.is_empty() {
        return Err(AppError::ParseError("empty lookup word".into()));
    }

    let lang = lang.unwrap_or(if is_mostly_ascii(&normalized) { "en" } else { "zh" });

    if let Some(result) = lookup_local(pool, &normalized, lang).await? {
        return Ok(result);
    }

    if lang == "en" {
        if let Some(result) = lookup_online_en(&normalized).await? {
            return Ok(result);
        }
    }

    Ok(DictResult {
        word: normalized,
        phonetic: None,
        definitions: vec!["未找到释义。可在设置中导入本地词典。".into()],
        source: "none".into(),
    })
}

async fn lookup_local(
    pool: &SqlitePool,
    word: &str,
    lang: &str,
) -> AppResult<Option<DictResult>> {
    let row: Option<(Option<String>, String)> = sqlx::query_as(
        "SELECT phonetic, definition FROM dict_entries WHERE word = ? AND lang = ? LIMIT 1",
    )
    .bind(word)
    .bind(lang)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(phonetic, definition)| DictResult {
        word: word.to_string(),
        phonetic,
        definitions: definition
            .split('\n')
            .filter(|line| !line.trim().is_empty())
            .map(str::to_string)
            .collect(),
        source: "local".into(),
    }))
}

async fn lookup_online_en(word: &str) -> AppResult<Option<DictResult>> {
    let url = format!("https://api.dictionaryapi.dev/api/v2/entries/en/{word}");
    let response = reqwest::get(&url).await.map_err(|e| AppError::IoError(e.to_string()))?;
    if !response.status().is_success() {
        return Ok(None);
    }

    let payload: Vec<OnlineDictEntry> = response
        .json()
        .await
        .map_err(|e| AppError::ParseError(e.to_string()))?;

    let Some(entry) = payload.first() else {
        return Ok(None);
    };

    let mut definitions = Vec::new();
    for meaning in &entry.meanings {
        for def in &meaning.definitions {
            if !def.definition.trim().is_empty() {
                definitions.push(def.definition.clone());
            }
        }
    }

    if definitions.is_empty() {
        return Ok(None);
    }

    Ok(Some(DictResult {
        word: word.to_string(),
        phonetic: entry.phonetic.clone(),
        definitions,
        source: "online".into(),
    }))
}

fn normalize_word(word: &str) -> String {
    word.trim()
        .trim_matches(|c: char| {
            c.is_ascii_punctuation() && c != '-' && c != '\''
        })
        .to_string()
}

fn is_mostly_ascii(text: &str) -> bool {
    let ascii = text.chars().filter(|c| c.is_ascii()).count();
    ascii * 2 >= text.chars().count()
}

#[derive(serde::Deserialize)]
struct OnlineDictEntry {
    phonetic: Option<String>,
    meanings: Vec<OnlineMeaning>,
}

#[derive(serde::Deserialize)]
struct OnlineMeaning {
    definitions: Vec<OnlineDefinition>,
}

#[derive(serde::Deserialize)]
struct OnlineDefinition {
    definition: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_word_strips_punctuation() {
        assert_eq!(normalize_word(" \"hello\", "), "hello");
    }

    #[test]
    fn detects_ascii_word() {
        assert!(is_mostly_ascii("hello"));
        assert!(!is_mostly_ascii("整洁"));
    }
}
