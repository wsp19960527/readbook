# E2E 测试（用户视角）

## 运行环境

| 平台 | 工具 | 说明 |
|------|------|------|
| Linux CI | WebdriverIO + `tauri-driver` | 官方方案，见 [Tauri WebDriver](https://v2.tauri.app/develop/tests/webdriver/) |
| macOS 本地 | 先跑 `pnpm test:regression` | Apple 无 WKWebView WebDriver；桌面 E2E 待 `tauri-plugin-webdriver` 接入 |

## 用户必测路径（与 `tests/regression/` 对应）

1. 导入 `tests/fixtures/sample-book.txt` → 书架可见 → 打开
2. 选中 `ThreadJigglePoint.jiggle` → 进度不变 → 点「词」显示该词
3. 侧栏搜索 `异动` → 出现结果 → 点击跳转
4. 分页/滚动切换 → 回到原段落而非章首

## 接入 WebdriverIO 后

```bash
cargo install tauri-driver --locked
pnpm test:e2e
```

规格文件：`tests/e2e/specs/reader.e2e.ts`
