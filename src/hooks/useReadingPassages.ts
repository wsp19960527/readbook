import { useCallback, useEffect, useRef, useState } from "react";
import { recordReadingPassage, type RecordReadingPassageInput } from "../lib/tauri";
import { formatInvokeError } from "../lib/invoke-error";

export function useReadingPassages(bookId: string) {
  const captureRef = useRef<() => Omit<RecordReadingPassageInput, "book_id">[]>(() => []);
  const sent = useRef(new Set<string>());
  const pending = useRef(new Map<string, RecordReadingPassageInput>());
  const inFlight = useRef<Promise<void> | null>(null);
  const [recordingError, setRecordingError] = useState<string | null>(null);

  const flushPassages = useCallback(async (): Promise<void> => {
    for (const passage of captureRef.current()) {
      const chars = Array.from(passage.text);
      for (let offset = 0; offset < chars.length; offset += 10000) {
        const input = { ...passage, book_id: bookId, start_offset: passage.start_offset + offset, text: chars.slice(offset, offset + 10000).join("") };
        const key = JSON.stringify(input);
        if (!sent.current.has(key)) pending.current.set(key, input);
      }
    }
    if (inFlight.current) await inFlight.current;
    const saving = (async () => {
      for (const [key, input] of pending.current) {
        await recordReadingPassage(input);
        sent.current.add(key);
        pending.current.delete(key);
      }
    })();
    inFlight.current = saving;
    try {
      await saving;
      setRecordingError(null);
    } catch (error) {
      setRecordingError(`已读内容记录失败：${formatInvokeError(error)}。请重试后再总结。`);
      throw error;
    } finally {
      if (inFlight.current === saving) inFlight.current = null;
    }
  }, [bookId]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") void flushPassages().catch(() => {});
    }, 2000);
    return () => window.clearInterval(timer);
  }, [flushPassages]);

  return { captureRef, flushPassages, recordingError };
}
