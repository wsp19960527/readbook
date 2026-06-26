import { FormEvent, useCallback, useEffect, useRef, useState } from "react";
import type { Citation, LibraryAiMessage, RAGResponse } from "../../types";
import { groupCitationsByBook } from "../../lib/ai/group-citations";
import { parseAiCitations } from "../../lib/ai/citations";
import { formatInvokeError, withTimeout } from "../../lib/invoke-error";
import {
  askLibraryQuestion,
  getLibraryAiMessages,
  getSearchableBookCount,
} from "../../lib/tauri";

interface Props {
  onOpenBook?: (bookId: string, citation?: Citation) => void;
}

const ASK_TIMEOUT_MS = 130_000;

function responseToAssistantMessage(response: RAGResponse): LibraryAiMessage {
  return {
    id: `assistant-${Date.now()}`,
    role: "assistant",
    content: response.answer.trim() || "（未收到有效回答，请重试或检查 API 配置）",
    citations_json: JSON.stringify(response.citations),
    created_at: new Date().toISOString(),
  };
}

export function LibraryChatPage({ onOpenBook }: Props) {
  const [messages, setMessages] = useState<LibraryAiMessage[]>([]);
  const [query, setQuery] = useState("");
  const [asking, setAsking] = useState(false);
  const [statusHint, setStatusHint] = useState<string | null>(null);
  const [searchableCount, setSearchableCount] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const load = useCallback(async () => {
    const [history, count] = await Promise.all([
      getLibraryAiMessages(),
      getSearchableBookCount(),
    ]);
    setMessages(history);
    setSearchableCount(count);
  }, []);

  useEffect(() => {
    void load().catch((e: unknown) => setError(formatInvokeError(e)));
  }, [load]);

  useEffect(() => {
    listRef.current?.scrollTo({ top: listRef.current.scrollHeight, behavior: "smooth" });
  }, [messages.length, asking, statusHint]);

  const handleAsk = async (e: FormEvent) => {
    e.preventDefault();
    const trimmed = query.trim();
    if (!trimmed || asking) return;

    setAsking(true);
    setError(null);
    setStatusHint("正在跨书检索…");
    const userMessage: LibraryAiMessage = {
      id: `user-${Date.now()}`,
      role: "user",
      content: trimmed,
      citations_json: null,
      created_at: new Date().toISOString(),
    };
    setMessages((prev) => [...prev, userMessage]);
    setQuery("");

    try {
      setStatusHint("正在生成回答…");
      const response = await withTimeout(
        askLibraryQuestion({ query: trimmed }),
        ASK_TIMEOUT_MS,
        "请求超时（超过 2 分钟），请检查网络或 API 配置后重试",
      );
      setMessages((prev) => [...prev, responseToAssistantMessage(response)]);
      setStatusHint(null);
      void load().catch(() => undefined);
    } catch (err) {
      setError(formatInvokeError(err));
      setStatusHint(null);
      setQuery(trimmed);
    } finally {
      setAsking(false);
    }
  };

  return (
    <div className="page library-chat-page">
      <header className="library-chat-header">
        <div>
          <h1 className="library-chat-title">全书问答</h1>
          <p className="library-chat-subtitle">
            跨 {searchableCount} 本已索引书籍检索 · 引用按书名分组
          </p>
        </div>
      </header>

      {error && <p className="error-banner">{error}</p>}

      {searchableCount === 0 && (
        <p className="banner error">
          暂无已索引书籍。请先在阅读器中为书籍点击「重建索引」，再回来提问。
        </p>
      )}

      <div className="library-chat-messages" ref={listRef}>
        {messages.length === 0 && !asking && (
          <p className="library-chat-empty">
            例如：「这几本书对深度工作有什么共同建议？」
          </p>
        )}
        {messages.map((msg) => {
          const citations = parseAiCitations(msg.citations_json);
          const groups = groupCitationsByBook(citations);
          return (
            <div key={msg.id} className={`library-chat-message role-${msg.role}`}>
              <span className="library-chat-role">{msg.role === "user" ? "你" : "AI"}</span>
              <div className="library-chat-bubble">{msg.content}</div>
              {groups.length > 0 && (
                <div className="library-citation-groups">
                  {groups.map((group) => (
                    <section key={group.bookId} className="library-citation-group">
                      <h3 className="library-citation-group-title">{group.bookTitle}</h3>
                      <ul className="ai-citation-list">
                        {group.citations.map((citation) => (
                          <li key={`${citation.index}-${citation.chapter_id}`}>
                            <button
                              type="button"
                              className="ai-citation-item"
                              onClick={() => onOpenBook?.(citation.book_id, citation)}
                              title="打开书籍"
                            >
                              <strong>
                                [{citation.index}] {citation.chapter_title}
                              </strong>
                              <span>{citation.text_preview}</span>
                            </button>
                          </li>
                        ))}
                      </ul>
                    </section>
                  ))}
                </div>
              )}
            </div>
          );
        })}
        {asking && <p className="library-chat-status">{statusHint ?? "思考中…"}</p>}
      </div>

      <form className="library-chat-composer" onSubmit={(e) => void handleAsk(e)}>
        <textarea
          className="reader-panel-textarea"
          rows={3}
          value={query}
          placeholder="跨书提问，回答会标注来自哪本书…"
          disabled={asking || searchableCount === 0}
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
          className="reader-panel-btn primary library-chat-submit"
          disabled={asking || !query.trim() || searchableCount === 0}
        >
          {asking ? "发送中…" : "提问"}
        </button>
      </form>
    </div>
  );
}
