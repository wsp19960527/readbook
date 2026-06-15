use crate::models::AppSettings;

pub const DASHSCOPE_COMPATIBLE_URL: &str = "https://dashscope.aliyuncs.com/compatible-mode/v1";

/// ReadBook 的阅读 AI（摘要 / 问答 / 向量）走 OpenAI 兼容接口，不走 Coding Plan Agent 端点。
pub fn resolve_openai_compatible_base_url(settings: &AppSettings) -> String {
    match settings.llm_provider.as_str() {
        "ollama" => settings.llm_base_url.trim_end_matches('/').to_string(),
        _ if settings.llm_base_url.contains("coding.dashscope") => {
            DASHSCOPE_COMPATIBLE_URL.to_string()
        }
        _ => settings.llm_base_url.trim_end_matches('/').to_string(),
    }
}

pub fn validate_llm_settings(settings: &AppSettings) -> Option<String> {
    let key = settings.llm_api_key.trim();
    if key.is_empty() {
        return None;
    }

    if settings.llm_provider == "coding_plan"
        || settings.llm_base_url.contains("coding.dashscope")
    {
        return Some(
            "Coding Plan 端点仅支持 Coding Agent，不能用于阅读摘要/问答。\
             请在设置中选择「按量计费」，Base URL 使用 \
             https://dashscope.aliyuncs.com/compatible-mode/v1 ，\
             并填写百炼控制台创建的 sk- 开头 API Key。"
                .into(),
        );
    }

    if key.starts_with("sk-sp-") {
        return Some(
            "sk-sp- 为 Coding Plan 专用 Key，不能用于阅读 AI。\
             请改用百炼按量计费 API Key（sk- 开头）。"
                .into(),
        );
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(provider: &str, base_url: &str, key: &str) -> AppSettings {
        AppSettings {
            llm_provider: provider.to_string(),
            llm_base_url: base_url.to_string(),
            llm_model: "qwen-plus".to_string(),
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
    fn routes_coding_plan_url_to_compatible_mode() {
        let url = resolve_openai_compatible_base_url(&settings(
            "coding_plan",
            "https://coding.dashscope.aliyuncs.com/v1",
            "sk-sp-test",
        ));
        assert_eq!(url, DASHSCOPE_COMPATIBLE_URL);
    }

    #[test]
    fn rejects_coding_plan_provider_on_save() {
        assert!(validate_llm_settings(&settings(
            "coding_plan",
            "https://coding.dashscope.aliyuncs.com/v1",
            "sk-sp-test",
        ))
        .is_some());
    }

    #[test]
    fn accepts_payg_pair() {
        assert!(validate_llm_settings(&settings(
            "dashscope_payg",
            DASHSCOPE_COMPATIBLE_URL,
            "sk-test",
        ))
        .is_none());
    }
}
