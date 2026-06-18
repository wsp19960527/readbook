import type { DailyReadingStat } from "../types";

export function localDateString(date = new Date()): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

export function formatDuration(seconds: number): string {
  if (seconds <= 0) return "0 分钟";
  if (seconds < 60) return `${seconds} 秒`;

  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} 分钟`;

  const hours = Math.floor(minutes / 60);
  const remainMinutes = minutes % 60;
  if (hours < 24) {
    return remainMinutes > 0 ? `${hours} 小时 ${remainMinutes} 分钟` : `${hours} 小时`;
  }

  const days = Math.floor(hours / 24);
  const remainHours = hours % 24;
  return remainHours > 0 ? `${days} 天 ${remainHours} 小时` : `${days} 天`;
}

export function formatProgress(progress: number): string {
  return `${Math.round(Math.max(0, Math.min(1, progress)) * 100)}%`;
}

export function heatLevel(seconds: number, maxSeconds: number): number {
  if (seconds <= 0) return 0;
  if (maxSeconds <= 0) return 1;
  const ratio = seconds / maxSeconds;
  if (ratio < 0.25) return 1;
  if (ratio < 0.5) return 2;
  if (ratio < 0.75) return 3;
  return 4;
}

export interface CalendarCell {
  date: string;
  seconds: number;
  inRange: boolean;
}

export function buildCalendarGrid(daily: DailyReadingStat[], weeks = 12): CalendarCell[][] {
  const map = new Map(daily.map((item) => [item.date, item.seconds]));
  const today = new Date();
  today.setHours(0, 0, 0, 0);

  const grid: CalendarCell[][] = Array.from({ length: 7 }, () =>
    Array.from({ length: weeks }, () => ({ date: "", seconds: 0, inRange: false })),
  );

  const endSunday = new Date(today);
  endSunday.setDate(endSunday.getDate() - today.getDay());

  const startSunday = new Date(endSunday);
  startSunday.setDate(startSunday.getDate() - (weeks - 1) * 7);

  const cursor = new Date(startSunday);
  for (let col = 0; col < weeks; col += 1) {
    for (let row = 0; row < 7; row += 1) {
      const date = localDateString(cursor);
      grid[row][col] = {
        date,
        seconds: map.get(date) ?? 0,
        inRange: cursor <= today,
      };
      cursor.setDate(cursor.getDate() + 1);
    }
  }

  return grid;
}

export function maxDailySeconds(daily: DailyReadingStat[]): number {
  return daily.reduce((max, item) => Math.max(max, item.seconds), 0);
}

export const WEEKDAY_LABELS = ["日", "一", "二", "三", "四", "五", "六"];
