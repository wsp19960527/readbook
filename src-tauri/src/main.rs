// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// 桌面端二进制入口，实际逻辑在 `readbook_lib::run()`。
fn main() {
    readbook_lib::run()
}
