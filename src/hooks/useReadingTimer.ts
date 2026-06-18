import { useEffect, useRef } from "react";
import { localDateString } from "../lib/reading-stats";
import { recordReadingTime } from "../lib/tauri";

const TICK_MS = 10_000;
const FLUSH_THRESHOLD_SECONDS = 30;

export function useReadingTimer(bookId: string) {
  const accumulatedRef = useRef(0);
  const lastActiveRef = useRef(Date.now());

  useEffect(() => {
    accumulatedRef.current = 0;
    lastActiveRef.current = Date.now();

    const flush = (force = false) => {
      if (!force && accumulatedRef.current < FLUSH_THRESHOLD_SECONDS) {
        return;
      }
      const seconds = accumulatedRef.current;
      if (seconds < 5) return;

      accumulatedRef.current = 0;
      void recordReadingTime({
        book_id: bookId,
        duration_seconds: seconds,
        local_date: localDateString(),
      }).catch(() => {
        accumulatedRef.current += seconds;
      });
    };

    const tick = () => {
      const now = Date.now();
      if (document.hidden) {
        lastActiveRef.current = now;
        return;
      }
      accumulatedRef.current += Math.floor((now - lastActiveRef.current) / 1000);
      lastActiveRef.current = now;
      if (accumulatedRef.current >= FLUSH_THRESHOLD_SECONDS) {
        flush(true);
      }
    };

    const interval = window.setInterval(tick, TICK_MS);

    const onVisibility = () => {
      if (document.hidden) {
        flush(true);
      } else {
        lastActiveRef.current = Date.now();
      }
    };

    window.addEventListener("beforeunload", () => flush(true));
    document.addEventListener("visibilitychange", onVisibility);

    return () => {
      window.clearInterval(interval);
      document.removeEventListener("visibilitychange", onVisibility);
      flush(true);
    };
  }, [bookId]);
}
