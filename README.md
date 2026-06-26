# ReadBook

本地优先的 AI 读书桌面应用：EPUB / PDF / TXT 阅读、标注笔记、RAG 问答、复习与学习规划。

[![CI](https://github.com/wsp19960527/readbook/actions/workflows/ci.yml/badge.svg)](https://github.com/wsp19960527/readbook/actions/workflows/ci.yml)

## 功能概览

| 模块 | 说明 |
|------|------|
| 书架 | 导入单本 / 文件夹，标签筛选，文件夹监控 |
| 阅读器 | foliate-js 渲染，标注、笔记、AI 摘要、思维导图 |
| 知识库 | 时间线 / 按书 / 笔记图谱，导出 Markdown / Obsidian |
| 全书问答 | 跨书 RAG，引用可跳回原文 |
| 统计 / 复习 | 阅读日历，SM-2 间隔重复 |
| 学习 | AI 拆解计划、提醒、阅读画像 |

**无需 API 也能跑通核心流程**：导入书籍、阅读、标注、笔记、统计。AI 相关能力在「设置」里配置（见下文）。

## 环境要求

| 工具 | 版本 | 说明 |
|------|------|------|
| Node.js | **≥ 20** | 推荐 LTS |
| pnpm | **10.x** | 通过 corepack 锁定，勿用 npm/yarn |
| Rust | **stable** | [rustup.rs](https://rustup.rs/) |
| 系统依赖 | 见下 | Tauri 2 编译所需 |

### Tauri 系统依赖（首次 `pnpm tauri dev` 前）

- **macOS**：Xcode Command Line Tools（`xcode-select --install`）
- **Windows**： [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) + [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)（Win11 通常已带）
- **Linux（Debian/Ubuntu 示例）**：

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

完整列表见 [Tauri 官方文档 — Prerequisites](https://v2.tauri.app/start/prerequisites/)。

## 快速开始（推荐）

```bash
# 1. 克隆（务必带子模块，foliate-js 渲染引擎）
git clone --recurse-submodules https://github.com/wsp19960527/readbook.git
cd readbook

# 若已克隆但忘了 submodule：
git submodule update --init --recursive

# 2. 一键安装依赖
pnpm setup

# 3. 启动开发版（首次会编译 Rust，约 3–10 分钟）
pnpm tauri dev
```

等价手动步骤：

```bash
corepack enable
pnpm install          # postinstall 会自动 sync foliate-js → public/
pnpm tauri dev
```

## AI 能力（可选）

应用内 **设置** 页配置，密钥保存在本机数据库，不会提交到 Git。

| 模式 | 适用 | 配置要点 |
|------|------|----------|
| **Ollama 本地** | 零 API 费用、离线 | `ollama serve` + `ollama pull nomic-embed-text` + `ollama pull qwen2.5:7b` |
| **百炼按量** | 云端、效果较好 | Provider 选「按量计费」，API Key 为 `sk-` 开头，Base URL 为 compatible-mode |

注意：**Coding Plan（`sk-sp-`）不能用于阅读 AI**，请使用按量计费 Key。

首次使用 RAG：在阅读器侧栏对书籍 **重建索引**。

## 常用命令

```bash
pnpm tauri dev        # 开发
pnpm tauri build      # 打包安装包（产物在 src-tauri/target/release/bundle/）
pnpm test:all         # Vitest + cargo test（与 CI 一致）
pnpm lint             # TypeScript 检查
pnpm test:watch       # 前端测试监听
```

## 项目结构

```
readbook/
├── src/                 # React 前端
├── src-tauri/           # Rust 后端（Tauri、SQLite、LanceDB、RAG）
├── vendor/foliate-js/   # 电子书渲染（git submodule）
├── public/foliate-js/   # 运行时拷贝（gitignore，install 时生成）
├── scripts/             # sync-foliate、setup 等
└── docs/TECHNICAL_PLAN.md
```

## 数据存储

**不需要安装或配置任何数据库服务。** 首次启动应用时会自动完成：

1. 创建数据目录 `~/.readbook/`（Windows 为 `%USERPROFILE%\.readbook\`）
2. 创建 SQLite 文件 `data/readbook.db`（`create_if_missing`）
3. 执行内置迁移 `001`–`014`，自动建好 `books`、`notes`、`annotations` 等全部表
4. RAG 向量写入本地 LanceDB 目录 `data/vectors.lance`（对书籍「重建索引」时生成）

书库文件在 `library/` 子目录。升级应用版本后，若代码有新 migration，**下次启动会自动升级表结构**，用户无需操作。

用户数据不会进 Git 仓库。设置页可查看完整数据目录路径。

## 参与贡献

1. Fork → 分支 → `pnpm setup` → `pnpm test:all` 通过 → PR
2. 修改 `vendor/foliate-js` 后执行 `node scripts/sync-foliate.mjs` 并说明 submodule 变更
3. 不要提交 API Key、`.env` 或个人书库文件

更细的架构说明见 [docs/TECHNICAL_PLAN.md](docs/TECHNICAL_PLAN.md)。

## 开源前自查（维护者）

- [ ] 添加 **LICENSE**（MIT / Apache-2.0 等，需与 foliate-js 等依赖兼容）
- [ ] 确认 git 历史无密钥：`git log -p | rg -i 'sk-[a-z]'` 
- [ ] `package.json` 中 `"private": false`（若希望明确为开源包）
- [ ] GitHub Release 附 `pnpm tauri build` 产物，方便非开发者试用
- [ ] Issue 模板：环境（OS / Node / Rust 版本）、复现步骤、是否配置 AI

## 技术栈

- **桌面**：Tauri 2 + Rust
- **前端**：React 19 + TypeScript + Vite
- **包管理**：pnpm（唯一）

## foliate-js 子模块

渲染引擎：[vendor/foliate-js](vendor/foliate-js)（fork 自 [wsp19960527/foliate-js](https://github.com/wsp19960527/foliate-js)）。

更新子模块：

```bash
cd vendor/foliate-js && git pull origin main && cd ../..
git add vendor/foliate-js
node scripts/sync-foliate.mjs
```

## License

<!-- TODO: 添加 LICENSE 文件后更新此处，例如 MIT -->

待补充开源许可证。
