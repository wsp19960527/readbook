# ReadBook

AI 读书桌面应用 — 本地优先 RAG + 通义千问。

## 技术栈

- Tauri 2 + Rust
- React 19 + TypeScript + Vite
- pnpm（唯一包管理器）

## 开发

```bash
corepack enable
git submodule update --init --recursive   # 首次克隆后拉取 foliate-js
pnpm install                              # 会自动 sync foliate-js → public/
pnpm tauri dev
```

### foliate-js 渲染引擎

电子书渲染使用 [vendor/foliate-js](vendor/foliate-js)（git submodule，fork 自 [wsp19960527/foliate-js](https://github.com/wsp19960527/foliate-js)）。

- 源码：`vendor/foliate-js/`
- 运行时：`public/foliate-js/`（由 `scripts/sync-foliate.mjs` 在 install/build 时生成，已 gitignore）

更新 foliate-js 版本：

```bash
cd vendor/foliate-js && git pull origin main && cd ../..
git add vendor/foliate-js
node scripts/sync-foliate.mjs
```

## 测试

```bash
pnpm test
cd src-tauri && cargo test
```

## 文档

- [技术方案](docs/TECHNICAL_PLAN.md)
