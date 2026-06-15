/** PDF.js 5.x needs Map.prototype.getOrInsertComputed — missing in Tauri WebKit. */
export function installMapPolyfills(): void {
  if (typeof Map === "undefined") return;
  const proto = Map.prototype as Map<unknown, unknown> & {
    getOrInsertComputed?: (key: unknown, callback: (key: unknown) => unknown) => unknown;
  };
  if (proto.getOrInsertComputed) return;

  proto.getOrInsertComputed = function getOrInsertComputed(key, callback) {
    if (this.has(key)) {
      return this.get(key);
    }
    const value = callback(key);
    this.set(key, value);
    return value;
  };
}

installMapPolyfills();
