// PDF.js 5.x requires Map.prototype.getOrInsertComputed (ES2025).
// Tauri WebKit does not support it yet — polyfill for main thread and worker.
if (typeof Map !== "undefined" && !Map.prototype.getOrInsertComputed) {
  Map.prototype.getOrInsertComputed = function getOrInsertComputed(key, callback) {
    if (this.has(key)) {
      return this.get(key);
    }
    const value = callback(key, this);
    this.set(key, value);
    return value;
  };
}
