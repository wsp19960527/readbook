//! 向量嵌入：调用 embedding API，将文本块转为浮点向量。

use crate::error::{AppError, AppResult};
use crate::models::AppSettings;
use crate::services::llm_api::resolve_openai_compatible_base_url;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct EmbedConfig {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub dim: usize,
}

pub fn embed_config(settings: &AppSettings) -> EmbedConfig {
    let dim = if settings.embed_dim > 0 {
        settings.embed_dim as usize
    } else {
        default_dim_for_model(&settings.embed_model)
    };
    EmbedConfig {
        provider: settings.embed_provider.clone(),
        base_url: settings.embed_base_url.trim_end_matches('/').to_string(),
        model: settings.embed_model.clone(),
        dim,
    }
}

pub fn default_dim_for_model(model: &str) -> usize {
    match model.trim().trim_end_matches(":latest") {
        "nomic-embed-text" => 768,
        "bge-m3" => 1024,
        "mxbai-embed-large" => 1024,
        "text-embedding-v3" => 1024,
        _ => 768,
    }
}

fn ollama_root(base_url: &str) -> String {
    base_url
        .trim_end_matches('/')
        .trim_end_matches("/v1")
        .to_string()
}

#[derive(Debug, Deserialize)]
struct OllamaEmbedResponse {
    embeddings: Vec<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct OpenAiEmbeddingResponse {
    data: Vec<OpenAiEmbeddingItem>,
}

#[derive(Debug, Deserialize)]
struct OpenAiEmbeddingItem {
    embedding: Vec<f32>,
}

pub async fn embed_texts(settings: &AppSettings, texts: &[String]) -> AppResult<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(vec![]);
    }
    let config = embed_config(settings);
    match config.provider.as_str() {
        "dashscope" => embed_dashscope(settings, &config, texts).await,
        _ => embed_ollama(&config, texts).await,
    }
}

async fn embed_ollama(config: &EmbedConfig, texts: &[String]) -> AppResult<Vec<Vec<f32>>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    let url = format!("{}/api/embed", ollama_root(&config.base_url));
    let body = serde_json::json!({
        "model": config.model,
        "input": texts,
    });

    let response = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            AppError::Other(format!(
                "Ollama 向量请求失败: {e}。请确认已运行 ollama serve 并执行 ollama pull {}",
                config.model
            ))
        })?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(AppError::Other(format!(
            "Ollama 向量 API 错误 ({status}): {text}"
        )));
    }

    let parsed: OllamaEmbedResponse = response
        .json()
        .await
        .map_err(|e| AppError::Other(format!("Ollama 向量响应解析失败: {e}")))?;

    validate_embeddings(&parsed.embeddings, config.dim)
}

async fn embed_dashscope(
    settings: &AppSettings,
    config: &EmbedConfig,
    texts: &[String],
) -> AppResult<Vec<Vec<f32>>> {
    if settings.llm_api_key.trim().is_empty() {
        return Err(AppError::Other(
            "DashScope 向量需要 API Key，或请在设置中改用 Ollama 免费向量模型。".into(),
        ));
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    let base = resolve_openai_compatible_base_url(settings);
    let url = format!("{base}/embeddings");
    let mut all = Vec::with_capacity(texts.len());

    for batch in texts.chunks(10) {
        let body = serde_json::json!({
            "model": config.model,
            "input": batch,
            "dimensions": config.dim,
        });

        let response = client
            .post(&url)
            .bearer_auth(&settings.llm_api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Other(format!("Embedding 请求失败: {e}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Other(format!(
                "Embedding API 错误 ({status}): {text}"
            )));
        }

        let parsed: OpenAiEmbeddingResponse = response
            .json()
            .await
            .map_err(|e| AppError::Other(format!("Embedding 响应解析失败: {e}")))?;

        let batch_vectors: Vec<Vec<f32>> = parsed.data.into_iter().map(|item| item.embedding).collect();
        validate_embeddings(&batch_vectors, config.dim)?;
        all.extend(batch_vectors);
    }

    Ok(all)
}

fn validate_embeddings(embeddings: &[Vec<f32>], expected_dim: usize) -> AppResult<Vec<Vec<f32>>> {
    for (index, vector) in embeddings.iter().enumerate() {
        if vector.len() != expected_dim {
            return Err(AppError::Other(format!(
                "向量维度不匹配: 第 {} 条 expected {expected_dim}, got {}",
                index + 1,
                vector.len()
            )));
        }
    }
    Ok(embeddings.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_dims() {
        assert_eq!(default_dim_for_model("nomic-embed-text"), 768);
        assert_eq!(default_dim_for_model("bge-m3"), 1024);
    }

    #[test]
    fn defaults_to_ollama_embed_config() {
        let settings = AppSettings::defaults();
        let config = embed_config(&settings);
        assert_eq!(config.provider, "ollama");
        assert_eq!(config.dim, 768);
    }
}
