/** Whether a foliate relocate event should persist reading progress (user-visible %). */
export function shouldPersistReadingProgress(options: {
  suppressProgress: boolean;
  hasActiveTextSelection: boolean;
}): boolean {
  return !options.suppressProgress && !options.hasActiveTextSelection;
}
