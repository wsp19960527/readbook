import { useEffect } from "react";
import { checkDueReminders } from "../lib/tauri";

const POLL_MS = 60_000;

async function showReminderNotification(title: string, body: string) {
  if (typeof Notification === "undefined") return;
  if (Notification.permission === "default") {
    await Notification.requestPermission();
  }
  if (Notification.permission === "granted") {
    new Notification(title, { body });
  }
}

export function useLearningReminders() {
  useEffect(() => {
    let cancelled = false;

    const tick = async () => {
      try {
        const result = await checkDueReminders();
        if (cancelled || !result.should_notify) return;
        await showReminderNotification(result.title, result.body);
      } catch {
        // ignore outside Tauri
      }
    };

    void tick();
    const id = window.setInterval(() => void tick(), POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, []);
}
