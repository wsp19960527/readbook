import { FormEvent, useCallback, useEffect, useRef, useState } from "react";
import type { AiMessage, Citation, RAGResponse } from "../../types";
import { parseAiCitations } from "../../lib/ai/citations";
import { formatInvokeError, withTimeout } from "../../lib/invoke-error";
import {
  askBookQuestion,
  formatIndexStatus,
  getAiMessages,
  getIndexStatus,
  indexBook,
} from "../../lib/tauri";

interface Props {
  bookId: string;
  onJumpToCitation?: (citation: Citation) => void;
}

const ASK_TIMEOUT_MS = 130_000;

function responseToAssistantMessage(bookId: string, response: RAGResponse): AiMessage {
  return {
    id: `assistant-${Date.now()}`,
    book_id: bookId,
    role: "assistant",
    content: response.answer.trim() || "（未收到有效回答，请重试或检查 API 配置）",
    citations_json: JSON.stringify(response.citations),
    created_at: new Date().toISOString(),
  };
}

export function AIChatPanel({ bookId, onJumpToCitation }: Props) {
  const [messages, setMessages] = useState<AiMessage[]>([]);
  const [query, setQuery] = useState("");
  const [asking, setAsking] = useState(false);
  const [statusHint, setStatusHint] = useState<string | null>(null);
  const [indexing, setIndexing] = useState(false);
  const [indexStatus, setIndexStatus] = useState<string>("pending");
  const [chunkCount, setChunkCount] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);

  const loadHistory = useCallback(async () => {
    const [history, progress] = await Promise.all([
      getAiMessages(bookId),
      getIndexStatus(bookId),
    ]);
    setMessages(history);
    setIndexStatus(progress.index_status);
    setChunkCount(progress.chunk_count);
  }, [bookId]);

  useEffect(() => {
    void loadHistory().catch((e: unknown) => setError(formatInvokeError(e)));
  }, [loadHistory]);

  useEffect(() => {
    listRef.current?.scrollTo({ top: listRef.current.scrollHeight, behavior: "smooth" });
  }, [messages.length, asking, statusHint]);

  const handleAsk = async (e: FormEvent) => {
    e.preventDefault();
    const trimmed = query.trim();
    if (!trimmed || asking) return;

    setAsking(true);
    setError(null);
    setStatusHint("正在检索相关内容…");
    const userMessage: AiMessage = {
      id: `user-${Date.now()}`,
      book_id: bookId,
      role: "user",
      content: trimmed,
      citations_json: null,
      created_at: new Date().toISOString(),
    };
    setMessages((prev) => [...prev, userMessage]);
    setQuery("");
    panelRef.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });

    try {
      setStatusHint("正在生成回答…");
      const response = await withTimeout(
        askBookQuestion({ book_id: bookId, query: trimmed }),
        ASK_TIMEOUT_MS,
        "请求超时（超过 2 分钟），请检查网络或 API 配置后重试",
      );
      const assistant = responseToAssistantMessage(bookId, response);
      setMessages((prev) => [...prev, assistant]);
      setStatusHint(null);
      void loadHistory().catch(() => undefined);
    } catch (err) {
      setError(formatInvokeError(err));
      setStatusHint(null);
      setQuery(trimmed);
    } finally {
      setAsking(false);
    }
  };

  const handleReindex = async () => {
    setIndexing(true);
    setError(null);
    try {
      const progress = await indexBook(bookId);
      setIndexStatus(progress.index_status);
      setChunkCount(progress.chunk_count);
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setIndexing(false);
    }
  };

  const indexMeta =
    chunkCount > 0
      ? `${formatIndexStatus(indexStatus)} · ${chunkCount} 块`
      : `${formatIndexStatus(indexStatus)} · 待索引`;

  return (
    <div className="sidebar-block ai-chat-panel" ref={panelRef}>
      <div className="reader-panel-toolbar">
        <span className="reader-panel-meta">{indexMeta}</span>
        <button
          type="button"
          className="reader-panel-btn"
          disabled={indexing}
          onClick={() => void handleReindex()}
        >
          {indexing ? "索引中…" : "重建索引"}
        </button>
      </div>

      {error && <p className="banner error">{error}</p>}

      <div className="ai-chat-messages" ref={listRef}>
        {messages.length === 0 && !asking && (
          <p className="reader-panel-empty">基于本书内容提问，回答会附带原文引用。</p>
        )}
        {messages.map((msg) => {
          const citations = parseAiCitations(msg.citations_json);
          return (
            <div key={msg.id} className={`ai-chat-message role-${msg.role}`}>
              <span className="ai-chat-role">{msg.role === "user" ? "你" : "AI"}</span>
              <div className="ai-chat-bubble">{msg.content}</div>
              {citations.length > 0 && (
                <ul className="ai-citation-list">
                  {citations.map((citation) => (
                    <li key={`${citation.index}-${citation.chapter_id}`}>
                      <button
                        type="button"
                        className="ai-citation-item"
                        onClick={() => onJumpToCitation?.(citation)}
                        title="跳转到原文"
                      >
                        <strong>
                          [{citation.index}] {citation.chapter_title}
                        </strong>
                        <span>{citation.text_preview}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          );
        })}
        {asking && (
          <p className="ai-chat-status">{statusHint ?? "思考中…"}</p>
        )}
      </div>

      <form className="ai-chat-composer" onSubmit={(e) => void handleAsk(e)}>
        <textarea
          className="reader-panel-textarea"
          rows={3}
          value={query}
          placeholder="例如：作者的核心论点是什么？"
          disabled={asking}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              void handleAsk(e);
            }
          }}
        />
        <button
          type="submit"
          className="reader-panel-btn primary ai-chat-submit"
          disabled={asking || !query.trim()}
        >
          {asking ? "发送中…" : "提问"}
        </button>
      </form>
    </div>
  );
}
