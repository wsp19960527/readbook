//! LLM 对话封装：调用 OpenAI 兼容 API（百炼等），供 RAG、摘要、学习规划使用。

use crate::error::{AppError, AppResult};
use crate::models::AppSettings;
use crate::services::llm_api::resolve_openai_compatible_base_url;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: Option<serde_json::Value>,
}

fn format_llm_api_error(status: u16, text: &str) -> String {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(text) {
        let code = json
            .pointer("/error/code")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let message = json
            .pointer("/error/message")
            .and_then(|value| value.as_str())
            .unwrap_or("");

        if code == "invalid_api_key" || message.contains("Incorrect API key") {
            return "API Key 无效或未授权。请在阿里云百炼控制台创建「按量计费」API Key（sk- 开头，不是 sk-sp-），\
                    在「设置 → 按量计费」中填写并点击「保存设置」后重试。\
                    文档：https://help.aliyun.com/zh/model-studio/error-code#apikey-error"
                .into();
        }
    }

    if status == 401 {
        return "API Key 认证失败（401）。请确认使用百炼按量计费 sk- Key，Base URL 为 \
                https://dashscope.aliyuncs.com/compatible-mode/v1 ，并在设置页保存后再试。"
            .into();
    }

    format!("LLM API 错误 ({status}): {text}")
}

fn extract_message_content(message: &ChatMessage) -> Option<String> {
    match message.content.as_ref()? {
        serde_json::Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        serde_json::Value::Array(parts) => {
            let text: String = parts
                .iter()
                .filter_map(|part| {
                    part.get("text")
                        .and_then(|value| value.as_str())
                        .or_else(|| part.as_str())
                })
                .collect::<Vec<_>>()
                .join("");
            let trimmed = text.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        _ => None,
    }
}

pub async fn chat_completion(
    settings: &AppSettings,
    system: &str,
    user: &str,
) -> AppResult<String> {
    if settings.llm_api_key.trim().is_empty() {
        return Err(AppError::Other(
            "需要配置百炼按量计费 API Key（设置 → 按量计费）".into(),
        ));
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| AppError::Other(e.to_string()))?;

    let base = resolve_openai_compatible_base_url(settings);
    let url = format!("{base}/chat/completions");

    let body = serde_json::json!({
        "model": settings.llm_model,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user },
        ],
        "max_tokens": settings.llm_max_tokens,
        "temperature": settings.llm_temperature,
    });

    let api_key = settings.llm_api_key.trim();

    let response = client
        .post(url)
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::Other(format!("LLM 请求失败: {e}")))?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(AppError::Other(format_llm_api_error(status.as_u16(), &text)));
    }

    let parsed: ChatResponse = response
        .json()
        .await
        .map_err(|e| AppError::Other(format!("LLM 响应解析失败: {e}")))?;

    parsed
        .choices
        .into_iter()
        .next()
        .and_then(|choice| extract_message_content(&choice.message))
        .ok_or_else(|| AppError::Other("LLM 返回空内容".into()))
}
