import { FormEvent, useEffect, useState } from "react";
import type { AppSettings } from "../../types";
import { formatInvokeError } from "../../lib/invoke-error";
import { getDataDir, getSettings, updateSettings } from "../../lib/tauri";

const LLM_PRESETS: Record<
  string,
  Pick<AppSettings, "llm_base_url" | "llm_model"> & { keyHint: string; help: string }
> = {
  dashscope_payg: {
    llm_base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
    llm_model: "qwen-plus",
    keyHint: "sk-...",
    help: "阅读摘要 / AI 问答使用百炼按量计费 OpenAI 兼容接口。请在百炼控制台创建 API Key（sk- 开头）。",
  },
  ollama: {
    llm_base_url: "http://127.0.0.1:11434/v1",
    llm_model: "qwen2.5:7b",
    keyHint: "可留空",
    help: "本地 Ollama 需先运行 ollama serve 并 pull 对应模型。",
  },
};

const EMBED_PRESETS: Record<
  string,
  Pick<AppSettings, "embed_provider" | "embed_base_url" | "embed_model" | "embed_dim"> & {
    label: string;
    help: string;
  }
> = {
  ollama_nomic: {
    label: "Ollama · nomic-embed-text（免费，推荐）",
    embed_provider: "ollama",
    embed_base_url: "http://127.0.0.1:11434",
    embed_model: "nomic-embed-text",
    embed_dim: 768,
    help: "本地免费向量模型。先运行 ollama serve，再执行：ollama pull nomic-embed-text",
  },
  ollama_bge: {
    label: "Ollama · bge-m3（中文更好）",
    embed_provider: "ollama",
    embed_base_url: "http://127.0.0.1:11434",
    embed_model: "bge-m3",
    embed_dim: 1024,
    help: "中文语义检索更强。执行：ollama pull bge-m3",
  },
  dashscope: {
    label: "百炼 text-embedding-v3（按量计费）",
    embed_provider: "dashscope",
    embed_base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1",
    embed_model: "text-embedding-v3",
    embed_dim: 1024,
    help: "需配置上方 LLM 的 API Key，按调用量计费。",
  },
};

function embedPresetKey(settings: AppSettings): string {
  for (const [key, preset] of Object.entries(EMBED_PRESETS)) {
    if (
      preset.embed_provider === settings.embed_provider &&
      preset.embed_model === settings.embed_model
    ) {
      return key;
    }
  }
  return "custom";
}

export function SettingsPage() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [dataDir, setDataDir] = useState("");
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    void (async () => {
      try {
        const [s, dir] = await Promise.all([getSettings(), getDataDir()]);
        setSettings({
          ...s,
          embed_provider: s.embed_provider || "ollama",
          embed_base_url: s.embed_base_url || "http://127.0.0.1:11434",
          embed_model: s.embed_model || "nomic-embed-text",
          embed_dim: s.embed_dim || 768,
        });
        setDataDir(dir);
      } catch (e) {
        setError(formatInvokeError(e));
      }
    })();
  }, []);

  const applyLlmProvider = (provider: string) => {
    if (!settings) return;
    const preset = LLM_PRESETS[provider];
    if (!preset) {
      setSettings({ ...settings, llm_provider: provider });
      return;
    }
    setSettings({
      ...settings,
      llm_provider: provider,
      llm_base_url: preset.llm_base_url,
      llm_model: preset.llm_model,
    });
  };

  const applyEmbedPreset = (key: string) => {
    if (!settings || key === "custom") return;
    const preset = EMBED_PRESETS[key];
    if (!preset) return;
    setSettings({
      ...settings,
      embed_provider: preset.embed_provider,
      embed_base_url: preset.embed_base_url,
      embed_model: preset.embed_model,
      embed_dim: preset.embed_dim,
    });
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!settings) return;
    setSaving(true);
    setMessage(null);
    setError(null);
    try {
      await updateSettings(settings);
      setMessage("设置已保存。若更换了向量模型，请在阅读器侧栏重建索引。");
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setSaving(false);
    }
  };

  if (!settings) {
    return <div className="empty">加载设置…</div>;
  }

  const llmPreset = LLM_PRESETS[settings.llm_provider];
  const llmHelp =
    llmPreset?.help ??
    "Coding Plan（sk-sp-）仅支持 Coding Agent，不能用于阅读 AI。请改用「按量计费」。";
  const embedKey = embedPresetKey(settings);
  const embedHelp =
    embedKey === "custom"
      ? "自定义向量配置。更换模型后请重建索引。"
      : EMBED_PRESETS[embedKey]?.help;

  return (
    <div className="page settings-page">
      <header className="page-header">
        <div>
          <h1>设置</h1>
          <p className="muted page-subtitle">向量检索与 LLM 问答配置</p>
        </div>
      </header>

      {message && <div className="banner success">{message}</div>}
      {error && <div className="banner error">{error}</div>}

      <form className="settings-form" onSubmit={(e) => void handleSubmit(e)}>
        <h2 className="settings-section-title">向量模型（RAG 检索）</h2>

        <label>
          向量 Provider
          <select
            value={embedKey}
            onChange={(e) => applyEmbedPreset(e.target.value)}
          >
            {Object.entries(EMBED_PRESETS).map(([key, preset]) => (
              <option key={key} value={key}>
                {preset.label}
              </option>
            ))}
            <option value="custom">自定义</option>
          </select>
        </label>

        {embedHelp && <p className="muted small settings-help">{embedHelp}</p>}

        <label>
          向量 Base URL
          <input
            type="url"
            value={settings.embed_base_url}
            onChange={(e) => setSettings({ ...settings, embed_base_url: e.target.value })}
          />
        </label>

        <label>
          向量模型
          <input
            type="text"
            value={settings.embed_model}
            onChange={(e) => setSettings({ ...settings, embed_model: e.target.value })}
            placeholder="nomic-embed-text"
          />
        </label>

        <label>
          向量维度
          <input
            type="number"
            value={settings.embed_dim}
            onChange={(e) =>
              setSettings({ ...settings, embed_dim: Number(e.target.value) })
            }
          />
        </label>

        <h2 className="settings-section-title">LLM（摘要 / 问答）</h2>

        <label>
          LLM Provider
          <select
            value={settings.llm_provider}
            onChange={(e) => applyLlmProvider(e.target.value)}
          >
            <option value="dashscope_payg">按量计费</option>
            <option value="ollama">Ollama 本地</option>
            <option value="coding_plan">Coding Plan（不支持阅读 AI）</option>
          </select>
        </label>

        <p className="muted small settings-help">{llmHelp}</p>

        <label>
          LLM Base URL
          <input
            type="url"
            value={settings.llm_base_url}
            onChange={(e) => setSettings({ ...settings, llm_base_url: e.target.value })}
          />
        </label>

        <label>
          LLM 模型
          <input
            type="text"
            value={settings.llm_model}
            onChange={(e) => setSettings({ ...settings, llm_model: e.target.value })}
            placeholder="qwen-plus"
          />
        </label>

        <label>
          API Key
          <input
            type="password"
            value={settings.llm_api_key}
            onChange={(e) => setSettings({ ...settings, llm_api_key: e.target.value })}
            placeholder={llmPreset?.keyHint ?? "sk-..."}
            autoComplete="off"
          />
        </label>

        <label>
          Max Tokens
          <input
            type="number"
            value={settings.llm_max_tokens}
            onChange={(e) =>
              setSettings({ ...settings, llm_max_tokens: Number(e.target.value) })
            }
          />
        </label>

        <label>
          Temperature
          <input
            type="number"
            step="0.1"
            min="0"
            max="2"
            value={settings.llm_temperature}
            onChange={(e) =>
              setSettings({ ...settings, llm_temperature: Number(e.target.value) })
            }
          />
        </label>

        <p className="muted small">数据目录：{dataDir}</p>

        <button type="submit" className="btn primary" disabled={saving}>
          {saving ? "保存中…" : "保存设置"}
        </button>
      </form>
    </div>
  );
}
