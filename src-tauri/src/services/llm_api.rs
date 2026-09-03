//! LLM 配置解析：OpenAI 兼容 API 的 Base URL 与 Key 校验。

use crate::models::AppSettings;

/// 请求 LLM 时使用的 Base URL（用户填写什么就用什么，不做预设覆盖）。
pub fn resolve_openai_compatible_base_url(settings: &AppSettings) -> String {
    settings.llm_base_url.trim_end_matches('/').to_string()
}

/// 根据 Base URL 推断 provider 标签（仅用于存储，不影响请求地址）。
pub fn infer_llm_provider(base_url: &str) -> &'static str {
    let url = base_url.trim().to_lowercase();
    if url.contains("127.0.0.1:11434") || url.contains("localhost:11434") {
        "ollama"
    } else {
        "openai_compatible"
    }
}

pub fn validate_llm_settings(settings: &AppSettings) -> Option<String> {
    let key = settings.llm_api_key.trim();
    if key.is_empty() {
        return None;
    }

    let base_url = settings.llm_base_url.trim();
    if base_url.is_empty() {
        return Some("请填写 LLM Base URL。".into());
    }

    if base_url.contains("coding.dashscope") {
        return Some(
            "coding.dashscope 为 Coding Plan 端点，不能用于阅读摘要/问答。\
             请改为所用服务商的 OpenAI 兼容地址（如 DeepSeek、百炼按量计费等）。"
                .into(),
        );
    }

    if key.starts_with("sk-sp-") {
        return Some(
            "sk-sp- 为 Coding Plan 专用 Key，不能用于阅读 AI。\
             请填写对应服务商的 API Key。"
                .into(),
        );
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(base_url: &str, key: &str) -> AppSettings {
        AppSettings {
            llm_provider: infer_llm_provider(base_url).to_string(),
            llm_base_url: base_url.to_string(),
            llm_model: "test-model".to_string(),
            llm_api_key: key.to_string(),
            llm_max_tokens: 2048,
            llm_temperature: 0.3,
            embed_provider: "ollama".to_string(),
            embed_base_url: "http://127.0.0.1:11434".to_string(),
            embed_model: "nomic-embed-text".to_string(),
            embed_dim: 768,
        }
    }

    #[test]
    fn uses_configured_base_url_as_is() {
        let url = resolve_openai_compatible_base_url(&settings(
            "https://api.deepseek.com/v1",
            "",
        ));
        assert_eq!(url, "https://api.deepseek.com/v1");
    }

    #[test]
    fn rejects_coding_plan_endpoint() {
        assert!(validate_llm_settings(&settings(
            "https://coding.dashscope.aliyuncs.com/v1",
            "sk-test",
        ))
        .is_some());
    }

    #[test]
    fn accepts_openai_compatible_pair() {
        assert!(validate_llm_settings(&settings(
            "https://api.deepseek.com/v1",
            "sk-test",
        ))
        .is_none());
    }

    #[test]
    fn infers_ollama_from_local_url() {
        assert_eq!(
            infer_llm_provider("http://127.0.0.1:11434/v1"),
            "ollama"
        );
    }
}
