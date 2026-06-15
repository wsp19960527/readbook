/**
 * 桌面 E2E（WebdriverIO + tauri-driver）
 * macOS 上默认 skip；Linux CI / Windows 本地可运行。
 *
 * 用户故事见 tests/regression/ 与同目录 README。
 */
describe("用户：打开书籍并选中文字", () => {
  it.skip("选中代码文本后进度百分比不变", async () => {
    // TODO: 接入 tauri-driver 后实现
    // 1. 导入 tests/fixtures/sample-book.txt
    // 2. 打开阅读器，记录 footer 进度
    // 3. 选中 ThreadJigglePoint.jiggle
    // 4. 断言进度文本未变
  });

  it.skip("选中文字后查词显示选中的词", async () => {
    // TODO: 选中 → 点「词」→ 弹层标题含 ThreadJigglePoint.jiggle
  });
});
