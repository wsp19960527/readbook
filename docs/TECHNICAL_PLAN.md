# ReadBook 技术方案

> 版本：v1.3  
> 更新日期：2026-06-15  
> 平台定位：桌面端（macOS / Windows）· 本地优先 RAG + 百炼 Coding Plan（通义千问）

---

## 目录

1. [概述与目标](#1-概述与目标)
2. [总体架构](#2-总体架构)
3. [技术选型](#3-技术选型)
4. [功能模块技术设计](#4-功能模块技术设计)
5. [RAG 检索与问答流水线](#5-rag-检索与问答流水线)
6. [数据模型设计](#6-数据模型设计)
7. [API 与进程内通信](#7-api-与进程内通信)
8. [项目目录结构](#8-项目目录结构)
9. [MVP 分期实施计划](#9-mvp-分期实施计划)
10. [非功能需求](#10-非功能需求)
11. [风险与缓解](#11-风险与缓解)
12. [开发环境与依赖](#12-开发环境与依赖)
13. [测试策略与质量保障](#13-测试策略与质量保障)

---

## 1. 概述与目标

### 1.1 产品愿景对齐

ReadBook 的产品愿景是成为用户的「外置大脑」，打造数字化记忆宫殿——让阅读过的每一本书都能被随时调用、关联、再创作。

从技术视角，这意味着：

| 产品能力 | 技术实现方向 |
|----------|-------------|
| 随时调用 | 本地 Hybrid Search（语义 + 关键词），毫秒级检索 |
| 关联 | 跨书向量检索 + 知识图谱 + 笔记双链 |
| 再创作 | RAG 问答 + 写作助手 + 引用溯源 |
| 长期记忆 | 间隔重复复习 + 定期笔记回顾 |

### 1.2 技术目标

1. **隐私优先**：书籍原文、笔记、向量索引均存储在用户设备；RAG 检索本地完成，仅将 Top-K 相关片段发送至 LLM
2. **离线可用**：索引完成后，全文搜索与语义检索无需网络；Coding Plan 不可用时降级为段落检索
3. **可扩展**：架构预留云端同步（P1）、可选本地 Qwen（Ollama）离线 LLM 降级
4. **高性能**：大书（10 万+ 段落）后台异步索引，检索响应 < 500ms
5. **质量可控**：功能开发必须与测试同步推进；合并前须通过自动化测试与验收清单

### 1.3 工程原则

| 原则 | 要求 |
|------|------|
| 包管理 | **统一使用 pnpm**，禁止 npm / yarn，保证依赖树一致 |
| 测试先行 | 核心逻辑先写测试或同步写测试，不允许「先合码后补测」 |
| 充分测试 | 单元 + 集成 + E2E 分层覆盖；P0 功能必须有对应测试 |
| 可重复 | 测试使用固定 fixtures，CI 与本地命令一致（`pnpm test`） |

### 1.4 架构约束

| 约束项 | 决策 |
|--------|------|
| 首期部署模式 | 单机桌面应用，无强制服务端 |
| 数据边界 | 书库与索引不出本机；AI 问答仅发送检索片段至 Coding Plan / 按量 API |
| LLM 来源 | **百炼 Coding Plan**（`sk-sp-` + `coding.dashscope.aliyuncs.com`）；备选按量计费 API / Ollama 本地降级 |
| Embedding | 默认本地模型（bge-small-zh-v1.5 / ONNX）；可选 DashScope text-embedding-v3 |
| 目标平台 | macOS 12+、Windows 10+ |

### 1.5 用户场景与技术映射

| 场景 | 用户痛点 | 技术方案 |
|------|----------|----------|
| 读专业书/工具书 | 读完就忘 | RAG 检索 + 复习卡片（SM-2）+ 定期推送 |
| 读小说/文学 | 人物关系复杂 | NER 人物抽取 + 关系图（Cytoscape.js） |
| 学术研究 | 需要引用原文 | 标注锚点 + 一键导出引用（APA/MLA/GB/T 7714） |
| 碎片化学习 | 没时间通读 | Map-Reduce 摘要 + 章节思维导图 |
| 知识复用 | 写作时需要某书内容 | 自然语言 RAG 问答 + 原文出处跳转 |

---

## 2. 总体架构

### 2.1 分层架构

采用 **Tauri 2 桌面壳 + Rust 核心服务 + React Web 前端** 的分层架构：

```mermaid
flowchart TB
    subgraph ui [PresentationLayer]
        ReaderUI[ReaderUI]
        BookshelfUI[BookshelfUI]
        NotesUI[NotesUI]
        AIChatUI[AIChatUI]
        GraphUI[KnowledgeGraphUI]
    end

    subgraph app [ApplicationLayer]
        BookService[BookService]
        NoteService[NoteService]
        SearchService[SearchService]
        AIService[AIService]
        SyncService[SyncService_P1]
    end

    subgraph core [CoreLayer_Rust]
        ParserEngine[ParserEngine]
        IndexPipeline[IndexPipeline]
        RAGEngine[RAGEngine]
        EmbedEngine[EmbedEngine]
    end

    subgraph storage [StorageLayer]
        SQLite[(SQLite)]
        VectorDB[(LanceDB)]
        FileStore[LocalFileStore]
    end

    subgraph ai [AILayer]
        Qwen[CodingPlan_Qwen]
        EmbedModel[LocalEmbedModel]
        OllamaFallback[Ollama_Qwen_Fallback]
    end

    ui --> app
    app --> core
    core --> storage
    AIService --> ai
    RAGEngine --> VectorDB
    RAGEngine --> EmbedEngine
```

### 2.2 各层职责

| 层级 | 技术栈 | 职责 |
|------|--------|------|
| Presentation Layer | React 19 + TypeScript + Tailwind | 书架、阅读器、笔记、AI 对话、图谱可视化 |
| Application Layer | TypeScript Services + Tauri IPC | 业务编排、状态管理、UI 与后端桥接 |
| Core Layer | Rust | 文件解析、分块、索引、RAG 检索、AI 调度 |
| Storage Layer | SQLite + LanceDB + 本地文件系统 | 结构化数据、向量、书籍原件与缓存 |
| AI Layer | 百炼 Coding Plan / 本地 Embedding / 可选按量计费或 Ollama 降级 | LLM 推理、Embedding 生成 |

### 2.3 选型理由

**Tauri 2 vs Electron**

| 维度 | Tauri 2 | Electron |
|------|---------|----------|
| 安装包体积 | ~5-15 MB | ~80-150 MB |
| 内存占用 | 较低（系统 WebView） | 较高（捆绑 Chromium） |
| 本地 IO/计算 | Rust 原生，适合解析与索引 | 需通过 Node Native Addon |
| 安全模型 | 细粒度 Capability 权限 | 相对宽松 |

**Rust 核心层**：EPUB/PDF 解析、文本分块、向量索引、Hybrid Search 均为 CPU/IO 密集型任务，Rust 的并发安全与零成本抽象适合作为本地引擎。

**LanceDB 嵌入式向量库**：无需独立服务进程，支持磁盘持久化，Rust SDK 成熟，适合桌面本地部署。

### 2.4 数据流概览

```mermaid
flowchart LR
    UserImport[用户导入书籍] --> Parse[解析引擎]
    Parse --> StoreFile[存储原文件]
    Parse --> ExtractMeta[提取元数据]
    ExtractMeta --> SQLiteWrite[写入SQLite]
    Parse --> ChunkText[文本分块]
    ChunkText --> EmbedGen[生成Embedding]
    EmbedGen --> VecWrite[写入LanceDB]
    ChunkText --> FullTextIndex[写入Tantivy]
    UserQuery[用户提问] --> HybridSearch[HybridSearch]
    HybridSearch --> VecWrite
    HybridSearch --> FullTextIndex
    HybridSearch --> QwenGen[通义千问生成答案]
    QwenGen --> Response[答案+引用溯源]
```

---

## 3. 技术选型

### 3.1 技术栈总表

| 层级 | 选型 | 版本建议 | 说明 |
|------|------|----------|------|
| 桌面框架 | Tauri 2 | 2.x | 跨平台，Rust 后端，Capability 权限模型 |
| 前端框架 | React + TypeScript | React 19, TS 5.x | 阅读器 SPA，生态成熟 |
| 构建工具 | Vite | 6.x | 快速 HMR，Tauri 官方推荐 |
| 包管理 | **pnpm** | 9.x | **唯一**包管理器；`packageManager` 锁定版本 |
| UI 组件 | shadcn/ui + Tailwind CSS | 4.x | 书架、设置、对话框等通用 UI |
| 状态管理 | Zustand | 5.x | 轻量，适合桌面应用 |
| 关系型存储 | SQLite + sqlx | SQLite 3.x | 元数据、笔记、标注、进度 |
| 向量存储 | LanceDB | 0.10+ | 嵌入式，本地语义检索 |
| 全文检索 | Tantivy | 0.22+ | BM25 关键词/正则搜索 |
| EPUB 解析 | epub-rs | — | Rust 原生 OPF/NCX/HTML 解析 |
| PDF 解析 | pdfium-render / lopdf | — | 文本层提取 + Canvas 渲染 |
| TXT 解析 | 原生 Rust std | — | UTF-8/GBK 编码探测 |
| MOBI 解析 | mobi-rs | P1 | Phase 1 末期接入 |
| DOCX 解析 | calamine | P1 | 表格/段落提取 |
| HTML 解析 | scraper / html5ever | P1 | 网页存档导入 |
| LLM | **百炼 Coding Plan** | — | 固定月费订阅，OpenAI 兼容接口 |
| LLM 模型 | qwen3.5-plus / qwen3-max-2026-01-23 / qwen3-coder-plus | — | 须在套餐白名单内精确匹配 |
| LLM（备选） | 百炼按量计费 API | — | 产品正式发布推荐；与 Coding Plan 凭证不互通 |
| Embedding | bge-small-zh-v1.5（本地 ONNX） | — | 默认本地向量化，保护书库隐私 |
| Embedding（可选） | DashScope text-embedding-v3 | — | 与千问同生态，需联网 |
| 富文本编辑 | TipTap (ProseMirror) | 2.x | 笔记编辑器，JSON 存储 |
| 思维导图 | Markmap + React Flow | — | 章节结构可视化 |
| 知识图谱 | Cytoscape.js | 3.x | 人物/概念关系图 |
| 词典 | 本地 SQLite 词库 | — | 选中查词；可选在线 API |
| 任务队列 | tokio + 内置 async 队列 | — | 后台索引、摘要生成 |
| 密钥存储 | keyring crate | — | API Key 存入 OS Keychain |
| OCR（P1） | Tesseract | 5.x | PDF 扫描版 fallback |
| 前端单元测试 | Vitest | 3.x | 组件、hooks、工具函数 |
| 前端组件测试 | Testing Library | — | 用户行为导向断言 |
| Rust 单元/集成测试 | cargo test | — | parser、indexer、rag、db |
| E2E 测试 | WebdriverIO + tauri-driver | — | 关键用户路径端到端 |
| CI | GitHub Actions | — | push/PR 自动跑 lint + test |

### 3.2 AI Provider 抽象

```rust
// 概念性接口设计（Rust trait）
pub trait LLMProvider: Send + Sync {
    async fn generate(&self, prompt: &str, options: GenerateOptions) -> Result<String>;
    async fn generate_stream(&self, prompt: &str, options: GenerateOptions) -> Result<Stream>;
}

pub trait EmbedProvider: Send + Sync {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>>;
    fn dimension(&self) -> usize;
}

// 实现
// - CodingPlanProvider（默认，百炼 Coding Plan）
// - DashScopePaygProvider（备选，按量计费 sk- 密钥）
// - OllamaQwenProvider（可选，本地 qwen2.5 离线降级）
// - OnnxEmbedProvider（默认 Embedding，离线）
// - DashScopeEmbedProvider（可选 Embedding，需按量计费 sk- 密钥）
```

用户可在设置中配置 Coding Plan API Key（`sk-sp-` 开头，存入 OS Keychain）、选择套餐内模型；Embedding 默认走本地，无需 API Key。

### 3.3 百炼 Coding Plan 集成方案

> 参考文档：[Coding Plan 概述](https://help.aliyun.com/zh/model-studio/coding-plan)

#### 3.3.1 API 接入（Coding Plan 专属）

Coding Plan 与百炼按量计费的 **API Key、Base URL 不互通**，配置时必须成对使用，混用会导致按量扣费或调用失败。

| 项目 | Coding Plan（本项目默认） | 按量计费（备选） |
|------|---------------------------|------------------|
| 服务平台 | [百炼 Coding Plan](https://help.aliyun.com/zh/model-studio/coding-plan) | [百炼 Model Studio](https://help.aliyun.com/zh/model-studio/) |
| API Key 格式 | `sk-sp-xxxxx` | `sk-xxxxx` |
| Base URL（OpenAI 兼容） | `https://coding.dashscope.aliyuncs.com/v1` | `https://dashscope.aliyuncs.com/compatible-mode/v1` |
| 国际区 Base URL | `https://coding-intl.dashscope.aliyuncs.com/v1` | `https://dashscope-intl.aliyuncs.com/compatible-mode/v1` |
| 鉴权 | `Authorization: Bearer {CODING_PLAN_API_KEY}` | 同上 |
| 流式输出 | `stream: true`，SSE → `ai_stream_token` 事件 | 同上 |

#### 3.3.2 套餐模型选型（精确匹配白名单）

Coding Plan 模型名为**精确字符串白名单**，版本号任何差异均不支持。Pro 套餐当前可用模型（节选）：

| 场景 | 推荐模型 | 说明 |
|------|----------|------|
| AI 问答（RAG） | `qwen3.5-plus` | 通用能力强，默认选项 |
| 复杂推理 / 长摘要 | `qwen3-max-2026-01-23` | 高质量，消耗额度较多 |
| 结构化输出（思维导图/关系图 JSON） | `qwen3-coder-plus` | 代码/JSON 生成稳定 |
| 快速卡片 / 短摘要 | `qwen3-coder-next` | 响应快，适合轻量任务 |
| 离线降级（可选） | `qwen2.5:7b`（Ollama 本地） | 无网络时启用，不走 Coding Plan |

> 完整模型列表与额度规则以 [Coding Plan 购买页](https://help.aliyun.com/zh/model-studio/coding-plan) 为准。套餐还包含 glm-5、MiniMax-M2.5、kimi-k2.5 等第三方模型，可按场景切换。

#### 3.3.3 额度与用量（Pro 参考）

| 维度 | 限制 |
|------|------|
| 每 5 小时 | 6,000 次请求（滚动恢复，每分钟释放 5 小时前的额度） |
| 每周 | 45,000 次 |
| 每月 | 90,000 次 |
| 单次任务消耗 | 简单 5–10 次，复杂 10–30+ 次（受上下文与工具调用影响） |

**ReadBook 用量估算**：

- 单次 RAG 问答 ≈ 1 次 API 调用（消耗 1 次套餐额度计数）
- 全书 Map-Reduce 摘要（50 章）≈ 51 次调用（50 Map + 1 Reduce）
- 建议在设置页展示「Coding Plan 用量提示」，批量摘要任务进入队列并展示预计消耗

#### 3.3.4 服务条款与合规（重要）

根据 [Coding Plan 订阅须知](https://help.aliyun.com/zh/model-studio/coding-plan)：

| 规则 | 说明 |
|------|------|
| 允许范围 | 仅限 AI 编程工具（Cursor、Qwen Code、Claude Code 等）及 OpenClaw 类 Agent |
| **禁止** | 自动化脚本、**自定义应用程序后端**、非交互式批量 API 调用 |
| 违规后果 | 订阅暂停或 API Key 封禁 |
| 数据授权 | 模型输入/输出用于服务改进（停止使用 Coding Plan 可终止后续授权） |

ReadBook 是面向终端用户的独立桌面应用，从**字面条款**看属于「自定义应用程序后端」场景。技术方案仍按 Coding Plan 接入编写（满足当前开发选型），但需知：

1. **开发/个人试用**：团队自用、低频调用，风险相对较低，但仍需自行评估合规性
2. **产品正式发布**：强烈建议切换为 **百炼按量计费 API**（见 [3.4 节](#34-备选百炼按量计费-api)），避免 Key 被封禁
3. **应用内提示**：设置页注明当前 LLM 提供方及数据使用条款

#### 3.3.5 隐私与数据流

```mermaid
flowchart LR
    BookLocal[本地书库全文] --> LocalIndex[本地索引]
    LocalIndex --> LocalRetrieve[本地HybridSearch]
    UserQuery[用户提问] --> LocalRetrieve
    LocalRetrieve --> TopK["Top-K 片段（约 2-4K tokens）"]
    TopK --> CodingPlan[CodingPlan_通义千问]
    CodingPlan --> Answer[答案 + 引用]
```

- **不出本机**：书籍全文、向量索引、全部 chunk
- **发送至云端**：用户问题 + RAG 检索到的 Top-K 片段（非全书）
- **用户可控**：设置页展示 token 估算；可切换按量计费 API 或 Ollama 本地降级

#### 3.3.6 Rust 实现要点

```rust
pub struct CodingPlanProvider {
    api_key: String,       // sk-sp- 开头，从 Keychain 读取
    base_url: String,      // https://coding.dashscope.aliyuncs.com/v1
    model: String,         // qwen3.5-plus 等（白名单精确匹配）
    client: reqwest::Client,
}

impl LLMProvider for CodingPlanProvider {
    async fn generate(&self, prompt: &str, options: GenerateOptions) -> Result<String> {
        // POST {base_url}/chat/completions
        // body: { model, messages, temperature, max_tokens, stream }
    }

    async fn generate_stream(&self, prompt: &str, options: GenerateOptions) -> Result<Stream> {
        // stream: true → 解析 SSE data: {...} chunks
    }
}

// Provider 工厂：根据 settings.llm.provider 选择
// coding_plan | dashscope_payg | ollama
```

#### 3.3.7 配置项（settings 表）

| key | 默认值 | 说明 |
|-----|--------|------|
| `llm.provider` | `coding_plan` | coding_plan / dashscope_payg / ollama |
| `llm.base_url` | `https://coding.dashscope.aliyuncs.com/v1` | Coding Plan 专属，勿与按量 URL 混用 |
| `llm.model` | `qwen3.5-plus` | 须在套餐白名单内 |
| `llm.api_key` | — | Keychain 引用（`sk-sp-`），不存 SQLite 明文 |
| `llm.max_tokens` | `2048` | 单次生成上限 |
| `llm.temperature` | `0.3` | 问答偏低，创意写作可调高 |
| `embed.provider` | `onnx` | onnx / dashscope（Embedding 需按量 sk- 密钥） |
| `embed.model` | `bge-small-zh-v1.5` | 本地 Embedding 模型 |

### 3.4 备选：百炼按量计费 API

产品正式发布或 Coding Plan 额度不足时，切换为按量计费：

| 项目 | 值 |
|------|-----|
| API Key | `sk-xxxxx`（百炼控制台申请，与 Coding Plan 不互通） |
| Base URL | `https://dashscope.aliyuncs.com/compatible-mode/v1` |
| 推荐模型 | `qwen-plus`、`qwen-turbo`、`qwen-long` |
| Embedding | `text-embedding-v3`（若不用本地 bge-small-zh） |

切换方式：设置页 `llm.provider = dashscope_payg`，更换 API Key 与 Base URL 即可，无需改代码逻辑（共用 OpenAI 兼容协议）。

---

## 4. 功能模块技术设计

本章将产品功能方案中的每个模块映射到具体技术实现，标注优先级（P0/P1/P2）与对应 API。

### 4.1 电子书导入与管理

#### 4.1.1 功能映射

| 功能 | 优先级 | 技术实现 |
|------|--------|----------|
| 支持 EPUB/PDF/MOBI/TXT/DOCX/HTML | P0（MVP 先 EPUB/PDF/TXT） | ParserEngine 格式路由 + 各格式 Parser |
| 批量导入 | P1 | 文件夹扫描 + 拖拽 multi-file + 导入队列 |
| 元数据识别 | P0 | OPF/PDF Info/文件名 fallback + 封面提取 |
| 书架分类 | P0 | tags 多对多 + 虚拟视图 SQL |
| 云端同步 | P1 | SyncService + CRDT/Last-Write-Wins |
| 导出笔记/标注 | P0 | Markdown/CSV 模板渲染 |

#### 4.1.2 导入流程

```mermaid
sequenceDiagram
    participant UI as BookshelfUI
    participant Cmd as import_book
    participant Parser as ParserEngine
    participant DB as SQLite
    participant FS as FileStore
    participant Queue as IndexQueue

    UI->>Cmd: 选择/拖拽文件
    Cmd->>Parser: detect_format(path)
    Parser->>Parser: parse_metadata()
    Cmd->>FS: copy_to_library(book_id)
    Cmd->>DB: INSERT books, chapters
    Cmd->>Queue: enqueue IndexJob(book_id)
    Cmd-->>UI: BookImportResult
    Queue-->>UI: event index_progress
```

**存储路径规范**：

```
~/.readbook/
├── library/
│   └── {book_id}/
│       ├── original.epub          # 原文件
│       ├── cover.jpg              # 封面
│       └── parsed/                # 解析缓存
│           ├── chapter_001.html
│           └── chapter_001.txt
├── data/
│   ├── readbook.db                # SQLite
│   ├── vectors.lance/             # LanceDB
│   └── tantivy_index/             # 全文索引
├── dict/                          # 本地词典
└── logs/
```

#### 4.1.3 元数据提取策略

| 格式 | 主要来源 | Fallback |
|------|----------|----------|
| EPUB | OPF `<dc:title>`, `<dc:creator>`, `<dc:identifier>` | 文件名 |
| PDF | Document Info Dictionary | 文件名 |
| TXT | 首行标题启发式 / 用户手动编辑 | 文件名 |
| MOBI | MOBI header metadata | 文件名 |
| DOCX | core.xml properties | 文件名 |

#### 4.1.4 书架虚拟视图

| 视图名 | SQL 逻辑 |
|--------|----------|
| 未读完 | `progress < 1.0 AND status != 'archived'` |
| 高频检索 | `query_count DESC LIMIT 20`（来自 ai_messages 统计） |
| 最近添加 | `created_at DESC` |
| 待索引 | `index_status IN ('pending', 'failed')` |

#### 4.1.5 Tauri Commands

| Command | 参数 | 返回 | 优先级 |
|---------|------|------|--------|
| `import_book` | `{ paths: string[] }` | `BookImportResult[]` | P0 |
| `get_books` | `{ filter?, sort?, page? }` | `Book[]` | P0 |
| `get_book` | `{ book_id }` | `BookDetail` | P0 |
| `update_book_meta` | `{ book_id, meta }` | `Book` | P0 |
| `delete_book` | `{ book_id }` | `void` | P0 |
| `add_tag` / `remove_tag` | `{ book_id, tag }` | `void` | P0 |
| `watch_folder` | `{ path }` | `void` | P1 |
| `export_notes` | `{ book_id?, format }` | `{ file_path }` | P0 |

---

### 4.2 阅读器核心功能

#### 4.2.1 功能映射

| 功能 | 优先级 | 技术实现 |
|------|--------|----------|
| 基础阅读（翻页/字体/主题/进度） | P0 | EPUB: foliate-js / 自研 HTML 渲染；PDF: pdf.js Canvas |
| 标注与划线 | P0 | annotations 表 + CFI/rect 锚点 |
| 选中查词 | P0 | mouseup → DictionaryService → 弹层 |
| 全文搜索 | P0 | Tantivy + 高亮跳转 |
| 书签 | P1 | bookmarks 表 |
| 阅读进度统计 | P1 | reading_sessions 聚合 |

#### 4.2.2 渲染方案

**EPUB**

- 解析 NCX/Nav 目录 → 章节 HTML 列表
- 每章独立 iframe/div 渲染，避免 DOM 过大
- 锚点标准：EPUB CFI（Canonical Fragment Identifier）
- 主题：CSS 变量切换（字体、行距、背景色、夜间模式）

**PDF**

- pdfium/pdf.js 渲染 Canvas 层
- 透明文本层 overlay 支持选中
- 锚点标准：`{ page: number, rects: [{ x, y, width, height }] }`
- 缩放：fit-width / fit-page / 自由缩放

#### 4.2.3 标注数据模型

```
Annotation {
  id: UUID
  book_id: UUID
  anchor_type: "cfi" | "pdf_rect" | "txt_offset"
  anchor_value: string (JSON)
  color: "yellow" | "green" | "blue" | "red" | "purple"
  selected_text: string
  note_id: UUID?          // 关联笔记
  created_at: datetime
  updated_at: datetime
}
```

#### 4.2.4 选中查词流程

```mermaid
sequenceDiagram
    participant Reader as ReaderUI
    participant Dict as DictionaryService
    participant Local as LocalDictDB
    participant Online as OnlineDictAPI

    Reader->>Dict: lookup(word, lang)
    Dict->>Local: query SQLite
    alt 本地命中
        Local-->>Dict: definition
    else 本地未命中且在线启用
        Dict->>Online: API request
        Online-->>Dict: definition
        Dict->>Local: cache result
    end
    Dict-->>Reader: DictResult
```

#### 4.2.5 Tauri Commands

| Command | 参数 | 返回 | 优先级 |
|---------|------|------|--------|
| `get_chapter_content` | `{ book_id, chapter_id }` | `ChapterContent` | P0 |
| `save_reading_progress` | `{ book_id, anchor, progress }` | `void` | P0 |
| `create_annotation` | `{ book_id, anchor, color, text }` | `Annotation` | P0 |
| `get_annotations` | `{ book_id }` | `Annotation[]` | P0 |
| `delete_annotation` | `{ annotation_id }` | `void` | P0 |
| `search_in_book` | `{ book_id, query, options }` | `SearchHit[]` | P0 |
| `lookup_word` | `{ word, lang? }` | `DictResult` | P0 |
| `add_bookmark` | `{ book_id, anchor, label? }` | `Bookmark` | P1 |
| `get_reading_stats` | `{ range? }` | `ReadingStats` | P1 |

---

### 4.3 笔记系统

#### 4.3.1 功能映射

| 功能 | 优先级 | 技术实现 |
|------|--------|----------|
| 自由笔记（关联段落/富文本） | P0 | notes 表 + TipTap JSON |
| 卡片笔记法（原子化+双链） | P1 | note_links 反向链接 |
| 知识库视图 | P0 | SQL 多维查询 + 图谱视图 |
| 导出 Notion/Obsidian/Markdown | P1 | 模板引擎 + 文件写入 |
| 每日/每周回顾 | P1 | 定时任务 + 通知 |

#### 4.3.2 笔记类型

| 类型 | 说明 | 存储 |
|------|------|------|
| anchored_note | 挂载到书中段落 | `book_id + anchor + content_json` |
| standalone_note | 独立笔记 | `content_json` |
| card_note | 原子化卡片（P1） | `is_card=true + note_links` |

#### 4.3.3 富文本存储

- 编辑器：TipTap（基于 ProseMirror）
- 存储格式：`content_json`（ProseMirror JSON）+ `content_md`（Markdown 缓存，便于导出/搜索）
- 支持：标题、列表、表格、代码块、图片（本地路径引用）、内部链接 `[[note_id]]`

#### 4.3.4 知识库视图

| 视图 | 实现 |
|------|------|
| 按书 | `WHERE book_id = ?` |
| 按标签 | JOIN note_tags |
| 按时间线 | `ORDER BY created_at DESC` |
| 图谱 | note_links → Cytoscape.js 渲染 |

#### 4.3.5 导出格式

| 目标 | 格式 | 说明 |
|------|------|------|
| Markdown | `.md` | 含 frontmatter（书名、锚点、标签） |
| Obsidian | `.md` + `[[wikilink]]` | 兼容 Obsidian 双链语法 |
| Notion | Markdown + API 推送 | P1，需用户授权 |
| CSV | 表格化导出 | 标注 + 笔记合并 |

#### 4.3.6 Tauri Commands

| Command | 参数 | 返回 | 优先级 |
|---------|------|------|--------|
| `create_note` | `{ book_id?, anchor?, content, tags? }` | `Note` | P0 |
| `update_note` | `{ note_id, content }` | `Note` | P0 |
| `delete_note` | `{ note_id }` | `void` | P0 |
| `get_notes` | `{ filter }` | `Note[]` | P0 |
| `link_notes` | `{ source_id, target_id, type }` | `NoteLink` | P1 |
| `get_note_graph` | `{ center_id?, depth? }` | `GraphData` | P1 |
| `export_notes` | `{ filter, format, path }` | `{ file_path }` | P0 |
| `get_review_notes` | `{ count, strategy }` | `Note[]` | P1 |

---

### 4.4 AI 智能模块

#### 4.4.1 功能映射

| 功能 | 优先级 | 技术实现 |
|------|--------|----------|
| 全文摘要 + 分章节摘要 | P0 | Map-Reduce LLM Pipeline |
| 思维导图生成 | P0 | LLM 提取结构 → JSON 树 → Markmap |
| 人物/概念关系图 | P1 | NER + 共现 + LLM 关系标注 |
| AI 问答（RAG） | P0 | Hybrid Search + LLM（见第 5 章） |
| 智能复习计划 | P1 | 间隔重复（SM-2 简化版） |
| 跨书关联 | P2 | Multi-book retrieval |
| 写作助手 | P2 | RAG + 引用建议 + 大纲生成 |

#### 4.4.2 摘要 Pipeline

```mermaid
flowchart TD
    Book[全书文本] --> SplitByChapter[按章节拆分]
    SplitByChapter --> MapPhase[Map: 每章独立摘要 200-300字]
    MapPhase --> ReducePhase[Reduce: 合并为全书摘要 500-1000字]
    ReducePhase --> StoreSummary[存入 summaries 表]
    SplitByChapter --> ChapterSummary[章节摘要并行写入]
```

**Prompt 模板要点**：

- Map 阶段：要求保留关键概念、论点、数据
- Reduce 阶段：要求结构化输出（核心观点、章节脉络、关键术语）
- 输出语言：跟随书籍语言或用户设置

#### 4.4.3 思维导图生成

1. 输入：章节标题列表 + 各章摘要
2. LLM 输出：嵌套 JSON `{ title, children: [...] }`
3. 前端：Markmap 渲染为 SVG；React Flow 支持交互编辑
4. 存储：`mindmaps` 表，关联 `book_id`

#### 4.4.4 关系图生成（P1）

| 书籍类型 | 抽取策略 |
|----------|----------|
| 小说 | NER 识别人名 → 共现窗口统计 → LLM 标注关系类型（亲属/朋友/敌对） |
| 非虚构 | 关键概念 TF-IDF → 共现 → LLM 标注关系（因果/对比/包含） |
| 通用 | 用户手动添加节点/边 |

存储：`graph_nodes` + `graph_edges`，前端 Cytoscape.js 渲染。

#### 4.4.5 复习计划（P1）

1. 来源：用户标注、AI 摘要关键点、RAG 高频引用段落
2. 卡片格式：`{ front: 问题/概念, back: 答案/原文片段, source: 锚点 }`
3. 算法：SM-2 简化版（ease_factor, interval, repetitions）
4. 推送：系统通知 / 应用内「今日复习」面板

#### 4.4.6 Tauri Commands

| Command | 参数 | 返回 | 优先级 |
|---------|------|------|--------|
| `generate_summary` | `{ book_id, type: full/chapter }` | `Summary` | P0 |
| `generate_mindmap` | `{ book_id }` | `Mindmap` | P0 |
| `ask_question` | `{ query, book_ids?, options }` | `RAGResponse` | P0 |
| `generate_graph` | `{ book_id, type: character/concept }` | `GraphData` | P1 |
| `get_review_cards` | `{ due_only? }` | `ReviewCard[]` | P1 |
| `submit_review` | `{ card_id, quality: 0-5 }` | `ReviewCard` | P1 |
| `writing_assist` | `{ topic, outline? }` | `WritingSuggestion` | P2 |

---

### 4.5 RAG 检索与记忆宫殿

#### 4.5.1 功能映射

| 功能 | 优先级 | 技术实现 |
|------|--------|----------|
| 语义检索引擎 | P0 | LanceDB 向量检索 |
| 本地优先 RAG | P0 | 索引与检索全本地；LLM 默认 Coding Plan，可选按量计费或 Ollama |
| 知识图谱可视化 | P1 | 全局 graph 聚合视图 |
| 离线检索 | P1 | 索引完成后零网络依赖 |
| 空间化记忆宫殿 | P2 | Three.js 3D 场景 + 空间坐标绑定 |

#### 4.5.2 记忆宫殿（P2 远期）

- 用户自定义虚拟空间（图书馆、房间、户外等模板）
- 书籍/概念节点绑定 3D 坐标 `(x, y, z)`
- 空间导航（第一人称/轨道）触发关联检索
- 技术栈：Three.js + React Three Fiber
- 数据：`memory_palace_rooms` + `memory_palace_items`

此模块为远期目标，不在 MVP 范围内，架构预留 `spatial_index` 字段。

---

## 5. RAG 检索与问答流水线

本章详述 ReadBook 的核心差异化能力——RAG（Retrieval-Augmented Generation）全链路。

### 5.1 索引 Pipeline

```mermaid
sequenceDiagram
    participant Import as BookImport
    participant Parser as ParserEngine
    participant Chunker as Chunker
    participant Embed as EmbedEngine
    participant Vec as LanceDB
    participant Full as Tantivy
    participant DB as SQLite

    Import ->> Parser: 解析书籍
    Parser ->> Chunker: 章节/段落纯文本
    Chunker ->> Chunker: 分块 512 token, overlap 64
    Chunker ->> Embed: 批量 Embedding
    Embed ->> Vec: 写入向量 + metadata
    Chunker ->> Full: 写入 BM25 索引
    Chunker ->> DB: 写入 chunks 元数据
    Import -->> Import: event index_complete
```

#### 5.1.1 分块策略

| 参数 | 值 | 说明 |
|------|-----|------|
| chunk_size | 512 tokens | 适合中文约 800-1000 字 |
| chunk_overlap | 64 tokens | 避免语义断裂 |
| 分块单位 | 段落优先 | 段落过长则按句子切分 |
| 最小块 | 50 tokens | 过短段落合并 |

#### 5.1.2 Chunk Metadata

每条向量记录携带以下 metadata，用于过滤与溯源：

```json
{
  "chunk_id": "uuid",
  "book_id": "uuid",
  "book_title": "书名",
  "chapter_id": "uuid",
  "chapter_title": "章节名",
  "anchor": "epubcfi(/6/4[chap01ref]!/4/2/1:0)",
  "page": null,
  "chunk_index": 42,
  "text_preview": "前 200 字预览..."
}
```

#### 5.1.3 索引状态机

```
pending → parsing → chunking → embedding → indexing → completed
                ↓         ↓          ↓           ↓
              failed    failed     failed      failed
```

- 支持断点续传：记录最后成功 chunk_index，失败后从断点重试
- 增量索引：书籍更新时仅重新索引变更章节

### 5.2 Hybrid Search 检索策略

单独向量检索或单独 BM25 均有局限：向量擅长语义相似，BM25 擅长精确关键词。采用 **Reciprocal Rank Fusion (RRF)** 融合。

```mermaid
flowchart TD
    Query[用户查询] --> QEmbed[Query Embedding]
    Query --> QParse[查询解析]
    QEmbed --> VecSearch[向量 TopK=20]
    QParse --> BM25Search[BM25 TopK=20]
    VecSearch --> RRF[RRF 融合]
    BM25Search --> RRF
    RRF --> Rerank[可选 Cross-Encoder Rerank]
    Rerank --> TopN[Top N=5 结果]
```

#### 5.2.1 RRF 公式

```
RRF_score(d) = Σ 1 / (k + rank_i(d))
```

- `k = 60`（常用默认值）
- `rank_i(d)`：文档 d 在第 i 个检索器中的排名

#### 5.2.2 过滤条件

检索时可附加 filter：

| 过滤器 | 场景 |
|--------|------|
| `book_id = ?` | 单书问答：「《xxx》里关于...」 |
| `book_id IN (...)` | 多书跨书检索 |
| `chapter_id = ?` | 限定章节 |
| 标注/笔记关联 | JOIN annotations/notes 的 chunk |

#### 5.2.3 Rerank（可选）

- 模型：本地 cross-encoder（如 bge-reranker-base，ONNX 推理）
- 输入：`(query, chunk_text)` 对
- 对 RRF Top-20 重排序，取 Top-5 送入 LLM
- 无 Rerank 模型时跳过，直接取 RRF Top-5

### 5.3 问答 Pipeline

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as AIChatUI
    participant RAG as RAGEngine
    participant Search as HybridSearch
    participant Qwen as CodingPlanProvider
    participant DB as SQLite

    User->>UI: 《三体》中黑暗森林法则是什么？
    UI->>RAG: ask_question(query, book_ids)
    RAG->>RAG: 解析书名 → 解析 book_id
    RAG->>Search: hybrid_search(query, filter)
    Search-->>RAG: TopK chunks + metadata
    RAG->>RAG: 组装 Context Prompt
    RAG->>Qwen: generate(prompt)
    Qwen-->>RAG: answer text
    RAG->>DB: 保存 ai_messages + citations
    RAG-->>UI: RAGResponse
    UI-->>User: 答案 + 可点击引用
```

#### 5.3.1 Context Prompt 模板

```
你是一个阅读助手。请基于以下书籍原文片段回答用户问题。
如果原文中没有相关信息，请明确说明「书中未找到相关内容」，不要编造。

【书名】{book_title}
【章节】{chapter_title}

--- 原文片段 1 ---
{chunk_text_1}
[出处: {anchor_1}]

--- 原文片段 2 ---
{chunk_text_2}
[出处: {anchor_2}]

...

用户问题：{user_query}

请用中文回答，并在关键论点后标注引用编号 [1][2]。
```

#### 5.3.2 引用溯源

RAGResponse 结构：

```typescript
interface RAGResponse {
  answer: string;
  citations: Citation[];
  conversation_id: string;
  degraded: boolean;  // LLM 不可用时为 true
}

interface Citation {
  index: number;       // [1], [2]...
  book_id: string;
  book_title: string;
  chapter_title: string;
  anchor: string;      // CFI 或 page+rect
  text_preview: string;
  chunk_id: string;
}
```

用户点击引用 → 阅读器跳转到对应 anchor 并高亮。

#### 5.3.3 降级策略

| 条件 | 降级行为 |
|------|----------|
| Coding Plan API 不可用 | 返回 Top-K 相关段落列表，`degraded: true` |
| 未配置 API Key | 引导配置 `sk-sp-` Key；或切换按量计费 / Ollama 降级 |
| Key/Base URL 混用 | 检测 `sk-sp-` 配对了错误 Base URL 时提示修正 |
| 书籍未索引 | 提示「请先等待索引完成」 |
| 无检索结果 | 返回「未找到相关内容，建议换关键词」 |
| Embedding 不可用 | 仅 BM25 关键词检索 |

#### 5.3.4 跨书关联（P2）

- 默认单书检索；用户未指定书名时，搜索全部已索引书籍
- 结果按书籍分组展示
- 可选「关联推荐」：当前阅读书籍 A 时，后台预计算与 A 语义相近的其他书段落，侧边栏提示

---

## 6. 数据模型设计

### 6.1 ER 关系概览

```mermaid
erDiagram
    books ||--o{ chapters : contains
    books ||--o{ annotations : has
    books ||--o{ notes : has
    books ||--o{ summaries : has
    books ||--o{ mindmaps : has
    books ||--o{ book_tags : tagged
    tags ||--o{ book_tags : used_in
    chapters ||--o{ chunks : split_into
    notes ||--o{ note_links : links
    notes ||--o{ note_tags : tagged
    books ||--o{ review_cards : generates
    books ||--o{ reading_sessions : tracks
    books ||--o{ ai_conversations : context
    ai_conversations ||--o{ ai_messages : contains
    books ||--o{ graph_nodes : has
    graph_nodes ||--o{ graph_edges : connects
```

### 6.2 SQLite 表结构

#### books

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| title | TEXT NOT NULL | 书名 |
| author | TEXT | 作者 |
| publisher | TEXT | 出版社 |
| isbn | TEXT | ISBN |
| language | TEXT | 语言代码 |
| format | TEXT | epub/pdf/txt/mobi/docx/html |
| file_path | TEXT | 原文件相对路径 |
| cover_path | TEXT | 封面路径 |
| page_count | INTEGER | 总页数/章节数 |
| progress | REAL | 阅读进度 0.0-1.0 |
| current_anchor | TEXT | 当前阅读位置 |
| index_status | TEXT | pending/parsing/chunking/embedding/indexing/completed/failed |
| index_progress | REAL | 索引进度 0.0-1.0 |
| query_count | INTEGER DEFAULT 0 | 被检索次数 |
| status | TEXT DEFAULT 'active' | active/archived |
| created_at | TEXT | ISO 8601 |
| updated_at | TEXT | ISO 8601 |

#### chapters

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| title | TEXT | 章节标题 |
| index | INTEGER | 章节序号 |
| anchor_start | TEXT | 起始锚点 |
| anchor_end | TEXT | 结束锚点 |
| text_cache_path | TEXT | 纯文本缓存路径 |
| word_count | INTEGER | 字数 |

#### chunks

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| chapter_id | TEXT FK | 所属章节 |
| chunk_index | INTEGER | 块序号 |
| anchor | TEXT | 位置锚点 |
| text_preview | TEXT | 前 200 字 |
| token_count | INTEGER | Token 数 |
| vector_id | TEXT | LanceDB 中的向量 ID |

#### annotations

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| anchor_type | TEXT | cfi/pdf_rect/txt_offset |
| anchor_value | TEXT | JSON 锚点 |
| color | TEXT | 高亮颜色 |
| selected_text | TEXT | 选中原文 |
| note_id | TEXT FK NULL | 关联笔记 |
| created_at | TEXT | |
| updated_at | TEXT | |

#### notes

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK NULL | 关联书籍（可空） |
| anchor | TEXT NULL | 关联锚点 |
| title | TEXT | 笔记标题 |
| content_json | TEXT | TipTap JSON |
| content_md | TEXT | Markdown 缓存 |
| is_card | BOOLEAN DEFAULT 0 | 是否卡片笔记 |
| created_at | TEXT | |
| updated_at | TEXT | |

#### note_links

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| source_id | TEXT FK | 源笔记 |
| target_id | TEXT FK | 目标笔记 |
| link_type | TEXT | reference/related/contrast |
| created_at | TEXT | |

#### summaries

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| chapter_id | TEXT FK NULL | 章节（空=全书摘要） |
| summary_type | TEXT | full/chapter |
| content | TEXT | 摘要正文 |
| token_count | INTEGER | 字数 |
| model | TEXT | 使用的 LLM 模型 |
| created_at | TEXT | |

#### mindmaps

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| content_json | TEXT | 思维导图 JSON 树 |
| model | TEXT | 使用的 LLM 模型 |
| created_at | TEXT | |

#### graph_nodes

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| label | TEXT | 节点名称 |
| node_type | TEXT | character/concept/event |
| properties | TEXT | JSON 扩展属性 |

#### graph_edges

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| source_id | TEXT FK | 源节点 |
| target_id | TEXT FK | 目标节点 |
| relation | TEXT | 关系类型 |
| weight | REAL | 关系强度 |

#### review_cards

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 来源书籍 |
| source_anchor | TEXT | 原文锚点 |
| front | TEXT | 卡片正面（问题） |
| back | TEXT | 卡片背面（答案） |
| ease_factor | REAL DEFAULT 2.5 | SM-2 参数 |
| interval | INTEGER DEFAULT 0 | 间隔天数 |
| repetitions | INTEGER DEFAULT 0 | 复习次数 |
| next_review | TEXT | 下次复习时间 |
| created_at | TEXT | |

#### ai_conversations

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| title | TEXT | 对话标题 |
| book_ids | TEXT | JSON 数组，关联书籍 |
| created_at | TEXT | |
| updated_at | TEXT | |

#### ai_messages

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| conversation_id | TEXT FK | 所属对话 |
| role | TEXT | user/assistant |
| content | TEXT | 消息内容 |
| citations | TEXT NULL | JSON 引用列表 |
| created_at | TEXT | |

#### tags

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| name | TEXT UNIQUE | 标签名 |
| color | TEXT | 标签颜色 |

#### book_tags

| 字段 | 类型 | 说明 |
|------|------|------|
| book_id | TEXT FK | |
| tag_id | TEXT FK | |
| PRIMARY KEY | (book_id, tag_id) | |

#### note_tags

| 字段 | 类型 | 说明 |
|------|------|------|
| note_id | TEXT FK | |
| tag_id | TEXT FK | |
| PRIMARY KEY | (note_id, tag_id) | |

#### reading_sessions

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| started_at | TEXT | 开始时间 |
| ended_at | TEXT | 结束时间 |
| duration_seconds | INTEGER | 阅读时长 |
| pages_read | INTEGER | 阅读页数 |

#### bookmarks

| 字段 | 类型 | 说明 |
|------|------|------|
| id | TEXT PK | UUID |
| book_id | TEXT FK | 所属书籍 |
| anchor | TEXT | 位置锚点 |
| label | TEXT | 书签标签 |
| created_at | TEXT | |

#### settings

| 字段 | 类型 | 说明 |
|------|------|------|
| key | TEXT PK | 设置键 |
| value | TEXT | JSON 值 |

### 6.3 LanceDB Schema

```python
# 概念性 Schema
chunks_table = {
    "vector": "float32[768]",       # Embedding 维度随模型而变
    "chunk_id": "string",
    "book_id": "string",
    "book_title": "string",
    "chapter_id": "string",
    "chapter_title": "string",
    "anchor": "string",
    "page": "int32",
    "chunk_index": "int32",
    "text_preview": "string"
}
```

### 6.4 索引策略

| 表 | 索引 |
|----|------|
| books | `index_status`, `created_at`, `title` |
| chapters | `book_id, index` |
| chunks | `book_id`, `chapter_id` |
| annotations | `book_id` |
| notes | `book_id`, `created_at` |
| review_cards | `next_review` |
| ai_messages | `conversation_id` |

---

## 7. API 与进程内通信

### 7.1 通信模型

Tauri 应用采用 **Command-Event** 模式：

- **Command**：前端主动调用后端（request-response）
- **Event**：后端主动推送前端（progress、notification）

```typescript
// 前端调用示例
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

const book = await invoke('import_book', { paths: ['/path/to/book.epub'] });

const unlisten = await listen('index_progress', (event) => {
  console.log(`Indexing: ${event.payload.progress}%`);
});
```

### 7.2 Command 全览

| 模块 | Command | 优先级 |
|------|---------|--------|
| 书籍 | `import_book`, `get_books`, `get_book`, `update_book_meta`, `delete_book` | P0 |
| 书籍 | `add_tag`, `remove_tag`, `watch_folder` | P0/P1 |
| 阅读 | `get_chapter_content`, `save_reading_progress` | P0 |
| 阅读 | `create_annotation`, `get_annotations`, `delete_annotation` | P0 |
| 阅读 | `search_in_book`, `lookup_word` | P0 |
| 阅读 | `add_bookmark`, `get_reading_stats` | P1 |
| 笔记 | `create_note`, `update_note`, `delete_note`, `get_notes` | P0 |
| 笔记 | `link_notes`, `get_note_graph`, `export_notes`, `get_review_notes` | P0/P1 |
| AI | `generate_summary`, `generate_mindmap`, `ask_question` | P0 |
| AI | `generate_graph`, `get_review_cards`, `submit_review` | P1 |
| AI | `writing_assist` | P2 |
| 系统 | `get_settings`, `update_settings`, `get_index_status` | P0 |
| 系统 | `backup_library`, `restore_library` | P1 |

### 7.3 Event 全览

| Event | Payload | 触发时机 |
|-------|---------|----------|
| `index_progress` | `{ book_id, progress, stage }` | 索引进行中 |
| `index_complete` | `{ book_id, chunk_count }` | 索引完成 |
| `index_failed` | `{ book_id, error }` | 索引失败 |
| `summary_complete` | `{ book_id, summary_id }` | 摘要生成完成 |
| `ai_stream_token` | `{ conversation_id, token }` | LLM 流式输出 |
| `review_due` | `{ card_count }` | 复习卡片到期 |

### 7.4 错误处理

统一错误类型：

```rust
pub enum AppError {
    BookNotFound(String),
    ParseError(String),
    IndexError(String),
    AIProviderUnavailable(String),
    DatabaseError(String),
    IOError(String),
}
```

前端统一捕获并展示用户友好提示。

---

## 8. 项目目录结构

```
readbook/
├── docs/
│   └── TECHNICAL_PLAN.md           # 本文档
├── .github/
│   └── workflows/
│       └── ci.yml                  # lint + test + build
├── tests/                          # 跨层测试资产
│   ├── fixtures/                   # 样例 EPUB/PDF/TXT、mock 响应
│   │   ├── sample.epub
│   │   └── coding_plan_mock.json
│   └── e2e/                        # E2E 用例
│       ├── import_book.spec.ts
│       ├── reader_annotation.spec.ts
│       └── rag_qa.spec.ts
├── src-tauri/                      # Rust 后端
│   ├── src/
│   │   ├── ...
│   └── tests/                      # Rust 集成测试（crate 外）
│       ├── parser_integration.rs
│       ├── indexer_integration.rs
│       └── rag_integration.rs
├── src/                            # React 前端
│   ├── ...
│   ├── **/*.test.ts(x)             # 与源码同目录的 Vitest 单测
│   └── test/                       # 测试工具
│       ├── setup.ts                # Vitest setup
│       └── mocks/                  # Tauri IPC mock
├── package.json                    # 含 "packageManager": "pnpm@9.x"
├── pnpm-lock.yaml                  # 锁文件必须提交
├── pnpm-workspace.yaml             # 若后续拆 monorepo
├── vitest.config.ts
├── tsconfig.json
├── vite.config.ts
├── tailwind.config.ts
├── .gitignore
└── README.md
```

> **包管理约定**：根目录 `package.json` 声明 `packageManager` 字段；团队通过 `corepack enable` 启用 pnpm；CI 使用 `pnpm install --frozen-lockfile`，禁止使用 `npm install`。

---

## 9. MVP 分期实施计划

### 9.1 分期总览

```mermaid
gantt
    title ReadBook MVP 实施路线
    dateFormat YYYY-MM-DD
    section Phase0
    基础骨架           :p0, 2026-06-15, 21d
    section Phase1
    阅读闭环           :p1, after p0, 28d
    section Phase2
    本地RAG            :p2, after p1, 28d
    section Phase3
    知识可视化         :p3, after p2, 21d
    section Phase4
    增强功能           :p4, after p3, 42d
```

### 9.2 Phase 0 — 基础骨架（2-3 周）

**目标**：可运行的桌面应用骨架，能导入书籍并展示书架。

| 任务 | 产出 |
|------|------|
| Tauri 2 + React + Vite 脚手架 | 可编译运行的空壳应用 |
| pnpm 工程初始化 | `packageManager`、锁文件、CI 骨架 |
| 测试基础设施 | Vitest + cargo test + fixtures 目录 |
| SQLite 迁移框架 + books 表 | 数据库基础设施 |
| 基础书架 UI | 书籍列表、封面、元数据展示 |
| EPUB 解析 + 元数据提取 | import_book 命令 |
| 文件存储规范 | ~/.readbook/ 目录结构 |
| 设置页骨架 | Coding Plan API Key（sk-sp-）、Base URL、模型选择 |

**验收标准**：
- [ ] 能导入 EPUB 文件并在书架展示
- [ ] 元数据（书名、作者、封面）正确显示
- [ ] 应用可打包为 macOS/Windows 安装包
- [ ] `pnpm test` 与 `cargo test` 在 CI 中通过
- [ ] EPUB 元数据解析有单元测试覆盖

### 9.3 Phase 1 — 阅读闭环（3-4 周）

**目标**：完整的阅读体验——导入、阅读、标注、笔记、搜索。

| 任务 | 产出 |
|------|------|
| EPUB 阅读器 | 翻页、目录、字体/主题/行距 |
| PDF 阅读器 | Canvas 渲染 + 文本选中 |
| TXT 阅读器 | 基础文本渲染 |
| 标注系统 | 多色高亮 + 文字笔记 |
| 选中查词 | 本地词典 + 弹层 |
| Tantivy 全文搜索 | 正则/大小写/整词 |
| 笔记系统 | TipTap 编辑器 + 段落关联 |
| Markdown/CSV 导出 | 笔记和标注导出 |
| 阅读进度 | 自动保存 + 恢复 |
| 阅读器/笔记测试 | Vitest 组件测试 + Tauri command 集成测试 |

**验收标准**：
- [ ] EPUB/PDF/TXT 可正常阅读
- [ ] 标注可创建、查看、删除，重启后持久化
- [ ] 全文搜索可定位并高亮
- [ ] 笔记可关联书中段落，支持富文本
- [ ] 笔记可导出为 Markdown
- [ ] 标注/笔记/搜索有关键路径集成测试
- [ ] 阅读进度重启后恢复有回归测试

### 9.4 Phase 2 — 本地 RAG（3-4 周）

**目标**：AI 核心能力——索引、语义检索、问答、摘要。

| 任务 | 产出 |
|------|------|
| 文本分块 + Embedding | Chunker + EmbedEngine |
| LanceDB 集成 | 向量存储与检索 |
| Hybrid Search | 向量 + BM25 RRF 融合 |
| 索引进度 UI | 后台索引 + 进度条 |
| Coding Plan 集成 | CodingPlanProvider + 流式输出 |
| API Key 校验 | 检测 sk-sp- 格式，防止与按量 Key 混用 |
| AI 问答 | ask_question + 引用溯源 |
| 摘要生成 | 全书 + 章节 Map-Reduce（qwen3-max / Map-Reduce） |
| 额度提示 | 批量任务展示预计 Coding Plan 消耗 |
| 降级策略 | API 不可用 / 额度耗尽 → 段落检索或切换按量计费 / Ollama |
| RAG/AI 测试 | mock LLM 响应 + 引用溯源断言 + 降级场景测试 |

**验收标准**：
- [ ] 导入书籍后自动后台索引
- [ ] 可用自然语言提问并获得带引用的回答
- [ ] 点击引用可跳转到原文
- [ ] 可生成全书摘要和章节摘要
- [ ] 离线状态下可进行语义检索（Coding Plan 不可用时降级为段落列表）
- [ ] Hybrid Search、RAG 问答、摘要 Pipeline 有集成测试
- [ ] LLM mock 下 E2E 问答流程可自动化验证

### 9.5 Phase 3 — 知识可视化（2-3 周）

**目标**：思维导图、知识库视图、关系图。

| 任务 | 产出 |
|------|------|
| 思维导图生成 + 渲染 | Markmap / React Flow |
| 知识库多维视图 | 按书/标签/时间线 |
| 笔记图谱 | 双链关系可视化 |
| 人物/概念关系图 | NER + Cytoscape.js |
| 阅读统计 | 时长、日历、进度 |
| 可视化测试 | 思维导图/图谱渲染快照或结构断言 |

**验收标准**：
- [ ] 可一键生成书籍思维导图
- [ ] 知识库可按多维度浏览笔记
- [ ] 小说类书籍可生成人物关系图
- [ ] 图谱/思维导图生成有关键路径测试

### 9.6 Phase 4 — 增强功能（P1/P2，4-6 周）

| 功能 | 说明 |
|------|------|
| 复习计划 | SM-2 间隔重复 + 每日推送 |
| 跨书关联 | Multi-book RAG + 关联推荐 |
| 云端同步 | 阅读进度、笔记多设备同步 |
| MOBI/DOCX/HTML | 补充格式支持 |
| OCR | PDF 扫描版文字识别 |
| 批量导入 + 文件夹监控 | ✅ 已实现：`pick_and_import_folder`、`watch_folder`、路径去重 |
| 写作助手 | 基于知识库的文章辅助 |
| 记忆宫殿 | 3D 空间化记忆（远期） |
| 导出到 Obsidian/Notion | 第三方集成 |

---

## 10. 非功能需求

### 10.1 性能

| 指标 | 目标 | 测量方式 |
|------|------|----------|
| 检索响应时间 | < 500ms（本地 Hybrid Search） | 从 query 到返回 Top-K |
| 索引速度 | ≥ 100 页/分钟（EPUB 文本） | 后台 IndexJob 吞吐 |
| 应用启动 | < 3s（冷启动到书架可见） | 从点击图标到 UI 就绪 |
| 内存占用 | < 500MB（不含 LLM） | 空闲状态 RSS |
| 安装包体积 | < 30MB（不含模型） | 打包后大小 |
| 大书支持 | 10 万+ chunk 可检索 | 压力测试 |

### 10.2 隐私与安全

| 要求 | 实现 |
|------|------|
| 默认离线检索 | 索引与语义检索无需网络；AI 问答需 Coding Plan 或按量 API |
| 本地存储 | 书库、索引、笔记均在 ~/.readbook/ |
| API Key 安全 | `sk-sp-` Key 存 OS Keychain，不写入 SQLite 明文 |
| Key 配对校验 | 启动时校验 Key 前缀与 Base URL 域名匹配 |
| 数据传输透明 | 问答前展示将发送至 LLM 的 token 估算 |
| 权限最小化 | Tauri Capability 白名单 |
| 无遥测 | 默认不收集用户数据；可选匿名使用统计（明示同意） |

### 10.3 可靠性

| 要求 | 实现 |
|------|------|
| 索引断点续传 | IndexJob 记录进度，失败可重试 |
| 数据备份 | 一键导出 library + db 压缩包 |
| 数据恢复 | 从备份包恢复 |
| 崩溃恢复 | 阅读进度自动保存（每 30s） |
| 数据库迁移 | sqlx migrations 版本化管理 |

### 10.4 可观测性

| 组件 | 方式 |
|------|------|
| 应用日志 | ~/.readbook/logs/ 滚动日志 |
| 索引状态 | 书架「待索引」视图 + 进度条 |
| AI 任务 | 设置页「任务队列」面板 |
| 错误报告 | 本地日志 + 可选导出 |

### 10.5 可访问性

- 阅读器支持键盘导航（←/→ 翻页）
- 字体大小可调（12px - 32px）
- 高对比度主题
- 快捷键体系统一（自定义可配）

### 10.6 测试与质量

| 要求 | 标准 |
|------|------|
| P0 功能测试覆盖 | 每个 P0 Command / 核心 UI 流程必须有对应自动化测试 |
| 合并门禁 | PR 必须通过 `pnpm lint`、`pnpm test`、`cargo test`、`cargo clippy` |
| 覆盖率基线 | Rust 核心模块（parser/indexer/rag）行覆盖 ≥ 70%；前端 utils/hooks ≥ 80% |
| 回归测试 | 数据持久化、索引断点续传、引用跳转等 bug 修复必须附带回归用例 |
| 手工测试 | E2E 未覆盖的 UI 细节（主题、字体）每 Phase 发布前做 checklist 走查 |
| 双平台 | macOS + Windows 各至少跑通一次 E2E 冒烟套件 |

---

## 11. 风险与缓解

| 风险 | 影响 | 概率 | 缓解措施 |
|------|------|------|----------|
| PDF 扫描版无文本层 | 无法索引/搜索 | 高 | P1 接入 Tesseract OCR；导入时检测并提示 |
| 大书索引耗时 long | 用户等待焦虑 | 中 | 后台异步 + 进度条 + 断点续传；优先索引当前章节 |
| Coding Plan 额度耗尽 | 问答/摘要不可用 | 中 | 队列排队等待滚动恢复；提示切换按量计费；降级段落检索 |
| Coding Plan 合规风险 | Key 被封禁 | 中 | 正式发布切换按量计费 API；应用内注明使用条款 |
| Coding Plan API 限流 | 429 错误 | 低 | 指数退避；切换 qwen3-coder-next 等轻量模型 |
| Key/Base URL 混用 | 按量意外扣费 | 中 | 启动校验 sk-sp- ↔ coding.dashscope 配对 |
| RAG 片段泄露顾虑 | 用户隐私担忧 | 低 | 仅发送 Top-K 片段；设置页说明数据范围；支持 Ollama 全离线 |
| MOBI 格式兼容性 | 部分 MOBI 解析失败 | 中 | MVP 先 EPUB/PDF/TXT；MOBI 使用成熟库 + 降级为 TXT 提取 |
| EPUB 复杂 CSS | 渲染样式错乱 | 中 | 简化 CSS 白名单；fallback 纯文本模式 |
| 中文 Embedding 质量 | 语义检索不准 | 低 | 默认 bge-small-zh-v1.5；可切换模型 |
| 磁盘空间占用 | 向量索引膨胀 | 低 | 压缩 text_preview；定期清理失败索引 |
| 测试不足导致回归 | 功能回退、数据损坏 | 中 | 合并门禁 + P0 必测清单 + 修复必带测试 |
| 跨平台 PDF 渲染差异 | macOS/Windows 表现不一致 | 中 | 统一使用 pdfium；充分双平台测试 |
| 用户数据丢失 | 笔记/进度丢失 | 低 | 自动备份提醒；SQLite WAL 模式 |

---

## 12. 开发环境与依赖

### 12.1 开发环境

| 工具 | 版本要求 |
|------|----------|
| Rust | 1.77+ |
| Node.js | 20 LTS+ |
| pnpm | **9.x（唯一包管理器）** |
| Tauri CLI | 2.x |
| Coding Plan 订阅 | 开发 AI 功能时需要（[Coding Plan 页面](https://help.aliyun.com/zh/model-studio/coding-plan) 获取 `sk-sp-` Key） |
| Ollama | latest（可选，本地 Qwen 离线降级） |

### 12.2 系统要求（用户端）

| 项目 | 最低配置 | 推荐配置 |
|------|----------|----------|
| 操作系统 | macOS 12+ / Windows 10+ | macOS 14+ / Windows 11 |
| 内存 | 8 GB | 16 GB |
| 磁盘 | 2 GB 可用 + 书库空间 | SSD，10 GB+ |
| 网络 | AI 问答需联网 | 稳定宽带（调用 Coding Plan API） |
| GPU | 无要求 | 可选（仅 Ollama 本地降级时需要） |

### 12.3 本地开发启动（规划）

```bash
# 启用 pnpm（首次）
corepack enable
corepack prepare pnpm@9 --activate

# 安装依赖（禁止使用 npm / yarn）
pnpm install

# 配置 Coding Plan API Key（开发环境）
export CODING_PLAN_API_KEY="sk-sp-xxx"
export CODING_PLAN_BASE_URL="https://coding.dashscope.aliyuncs.com/v1"
# 或在应用设置页配置（推荐，存入 Keychain）

# 可选：Ollama 本地 Qwen 离线降级
ollama serve
ollama pull qwen2.5:7b

# 开发模式
pnpm tauri dev

# 运行全部测试
pnpm test              # Vitest 前端单测
pnpm test:e2e          # E2E（需已 build dev 或 test 二进制）
cargo test             # Rust 单元 + 集成测试
cargo clippy -- -D warnings

# 生产打包
pnpm tauri build
```

### 12.4 pnpm 脚本约定（package.json）

| 脚本 | 命令 | 说明 |
|------|------|------|
| `dev` | `tauri dev` | 开发模式 |
| `build` | `tauri build` | 生产打包 |
| `test` | `vitest run` | 前端单元/组件测试 |
| `test:watch` | `vitest` | 开发时监听模式 |
| `test:e2e` | `wdio run wdio.conf.ts` | E2E 测试 |
| `test:all` | 并行跑 vitest + cargo test | CI 本地等价命令 |
| `lint` | `eslint . && tsc --noEmit` | 前端静态检查 |
| `fmt` | `prettier --check .` | 格式检查 |

### 12.5 关键 Rust Crates（规划）

| Crate | 用途 |
|-------|------|
| tauri | 桌面框架 |
| sqlx | SQLite ORM + 迁移 |
| lancedb | 向量数据库 |
| tantivy | 全文检索 |
| tokio | 异步运行时 |
| serde / serde_json | 序列化 |
| uuid | UUID 生成 |
| epub | EPUB 解析 |
| pdfium-render | PDF 渲染 |
| reqwest | HTTP 客户端（Coding Plan / 按量计费 / Ollama API） |
| keyring | OS 密钥链 |
| tracing | 日志 |

### 12.6 关键 pnpm 依赖（规划）

| 包 | 用途 |
|----|------|
| react / react-dom | UI 框架 |
| @tauri-apps/api | Tauri IPC |
| @tiptap/react | 富文本编辑器 |
| markmap-view | 思维导图 |
| cytoscape | 知识图谱 |
| reactflow | 交互式流程/导图 |
| zustand | 状态管理 |
| tailwindcss | 样式 |
| tailwindcss | 样式 |
| @radix-ui/* | shadcn/ui 基础 |
| vitest | 单元测试运行器 |
| @testing-library/react | 组件测试 |
| @tauri-apps/api/mock | IPC mock（测试用） |

---

## 13. 测试策略与质量保障

> **原则：功能开发与测试同步交付，未充分测试的功能不得合并。**

### 13.1 测试金字塔

```mermaid
flowchart TB
    E2E[E2E_少量关键路径]
    Integration[集成测试_模块协作]
    Unit[单元测试_大量核心逻辑]

    E2E --> Integration
    Integration --> Unit
```

| 层级 | 工具 | 覆盖范围 | 占比目标 |
|------|------|----------|----------|
| 单元测试 | Vitest（前端）、cargo test（Rust） | 纯函数、parser、chunker、RRF 融合、Provider mock | ~70% |
| 集成测试 | cargo test + Vitest + 临时 SQLite/LanceDB | Tauri Commands、DB 迁移、索引 Pipeline、RAG 全流程 | ~25% |
| E2E 测试 | WebdriverIO + tauri-driver | 导入→阅读→标注→问答→跳转引用 | ~5% |

### 13.2 分模块测试要点

#### 13.2.1 书籍导入与解析（Rust）

| 用例 | 断言 |
|------|------|
| EPUB 元数据提取 | 标题、作者、ISBN、封面路径正确 |
| PDF 文本层检测 | 有/无文本层分别走正常路径 / OCR 提示 |
| TXT 编码 | UTF-8、GBK 样例均能正确读取 |
| 重复导入 | 同文件 hash 去重或版本更新策略 |
| 损坏文件 | 返回明确 `ParseError`，不 panic |

#### 13.2.2 索引与检索（Rust）

| 用例 | 断言 |
|------|------|
| 分块边界 | chunk_size / overlap 符合配置 |
| 断点续传 | 中断后从 `chunk_index` 继续 |
| Tantivy 搜索 | 关键词、正则、整词匹配 |
| Hybrid Search | 向量 + BM25 RRF 结果包含预期段落 |
| 大书压测 | 10 万 chunk 索引完成且检索 < 500ms |

#### 13.2.3 RAG 与 AI（Rust + mock）

| 用例 | 断言 |
|------|------|
| Coding Plan 请求格式 | URL、Header、model 字段正确 |
| Key 配对校验 | `sk-sp-` 配错 Base URL 时拒绝启动 |
| 引用溯源 | `citations[].anchor` 可映射回 chunk |
| 降级模式 | LLM 超时 → `degraded: true` + 段落列表 |
| 流式输出 | SSE token 顺序正确推送 |

> AI 测试**默认 mock** Coding Plan 响应（`tests/fixtures/coding_plan_mock.json`），避免 CI 消耗额度；每周/manual workflow 可跑真 API 冒烟。

#### 13.2.4 阅读器与笔记（前端 + 集成）

| 用例 | 断言 |
|------|------|
| 阅读进度 | 切换章节后 `save_reading_progress` 持久化 |
| 标注 CRUD | 创建/删除后重启仍一致 |
| 笔记富文本 | TipTap JSON 往返不丢格式 |
| 导出 Markdown | frontmatter、锚点、标签完整 |
| 全文搜索跳转 | 命中后 scroll 到正确 anchor |

#### 13.2.5 E2E 关键路径（必测）

| # | 路径 | 步骤 |
|---|------|------|
| 1 | 导入阅读 | 导入 EPUB → 书架可见 → 打开 → 翻页 |
| 2 | 标注笔记 | 选中文字 → 高亮 → 添加笔记 → 重启验证 |
| 3 | 搜索 | 输入关键词 → 跳转 → 高亮匹配 |
| 4 | RAG 问答 | 提问 → 返回答案 → 点击引用跳转原文 |
| 5 | 摘要 | 触发摘要 → 进度完成 → 内容非空 |

### 13.3 CI 流水线（GitHub Actions）

```yaml
# .github/workflows/ci.yml（规划）
name: CI
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with:
          version: 9
      - uses: actions/setup-node@v4
        with:
          node-version: 20
          cache: pnpm
      - run: pnpm install --frozen-lockfile
      - run: pnpm lint
      - run: pnpm test
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test
      - run: cargo clippy -- -D warnings
```

macOS / Windows E2E 可在 `workflow_dispatch` 或 nightly 任务中运行。

### 13.4 开发流程中的测试要求

```mermaid
flowchart LR
    Feature[功能开发] --> UnitTest[编写/更新测试]
    UnitTest --> LocalPass[本地 pnpm test + cargo test 通过]
    LocalPass --> PR[提交 PR]
    PR --> CI[CI 全绿]
    CI --> Review[Code Review]
    Review --> Merge[合并]
```

| 阶段 | 要求 |
|------|------|
| 新功能 | 至少 1 个单元测试 + 若跨模块则加集成测试 |
| Bug 修复 | 必须先写失败用例复现，修复后变绿 |
| P0 功能 | 合并前 E2E 或集成测试必覆盖主路径 |
| 数据库迁移 | migration up/down 测试 |
| 重构 | 现有测试全部通过，不允许删测凑绿 |

### 13.5 Phase 测试交付清单

| Phase | 必须交付的测试 |
|-------|----------------|
| Phase 0 | CI 骨架；EPUB 解析单测；`import_book` 集成测 |
| Phase 1 | 标注/笔记/搜索集成测；阅读进度回归测；E2E 路径 1–3 |
| Phase 2 | 索引 Pipeline 集成测；RAG mock 测；E2E 路径 4–5 |
| Phase 3 | 思维导图 JSON 结构测；图谱节点/边持久化测 |
| Phase 4 | 复习 SM-2 算法单测；同步冲突测（若启用） |

---

## 附录 A：产品功能 → 技术实现速查表

| 产品功能 | 优先级 | Phase | 核心模块 | Command / 组件 |
|----------|--------|-------|----------|----------------|
| EPUB/PDF/TXT 导入 | P0 | 0/1 | ParserEngine | `import_book` |
| 元数据识别 | P0 | 0 | ParserEngine | `import_book` |
| 书架分类 | P0 | 0 | BookService | `get_books`, `add_tag` |
| 基础阅读 | P0 | 1 | ReaderUI | `get_chapter_content` |
| 标注划线 | P0 | 1 | NoteService | `create_annotation` |
| 选中查词 | P0 | 1 | DictionaryService | `lookup_word` |
| 全文搜索 | P0 | 1 | SearchService | `search_in_book` |
| 自由笔记 | P0 | 1 | NoteService | `create_note` |
| 导出 Markdown | P0 | 1 | NoteService | `export_notes` |
| 全文摘要 | P0 | 2 | AIService | `generate_summary` |
| 思维导图 | P0 | 2 | AIService | `generate_mindmap` |
| AI 问答 RAG | P0 | 2 | RAGEngine | `ask_question` |
| 语义检索 | P0 | 2 | RAGEngine | `ask_question` |
| 知识库视图 | P0 | 3 | NotesUI | `get_notes` |
| 笔记图谱 | ✅ note_links + Cytoscape 图谱视图 |
| 卡片笔记 | P1 | 4 | NoteService | `link_notes` |
| 复习计划 | P1 | 4 | ReviewService | `get_review_cards` |
| 云端同步 | P1 | 4 | SyncService | — |
| 跨书关联 | P2 | 4 | RAGEngine | `ask_question` |
| 记忆宫殿 | P2 | 4 | MemoryPalaceUI | — |
| 写作助手 | P2 | 4 | AIService | `writing_assist` |

---

## 拓展功能

### 学习规划（已实现）

- 顶栏 **学习** 页：输入目标 → LLM 拆解计划（无 Key 时降级为默认任务）
- 节奏：每日 / 每周 / 每月 / 每年，与阅读统计对账
- 合法书源指引 + 本地导入（不提供版权书下载）
- Commands：`create_learning_goal`、`get_learning_goals`、`get_plan_items`、`regenerate_learning_plan` 等

### 学习计划提醒（已实现）

- **设置 → 学习提醒**：启用、时间、阅读/复习/计划三类提醒
- 应用打开时轮询 `check_due_reminders`，系统通知（Web Notification）

### AI 跟随阅读成长（已实现，非训练）

- `user_memories` 表 + `get_user_reading_profile`
- RAG 问答自动注入读者画像（书架、目标、记忆片段）
- 本地 Embedding + 可选 Ollama LLM；**不做**模型 Fine-tune
## 附录 B：术语表

| 术语 | 说明 |
|------|------|
| RAG | Retrieval-Augmented Generation，检索增强生成 |
| CFI | Canonical Fragment Identifier，EPUB 标准定位符 |
| Hybrid Search | 向量检索 + BM25 关键词检索融合 |
| RRF | Reciprocal Rank Fusion，倒数排名融合算法 |
| SM-2 | SuperMemo 2 间隔重复算法 |
| Map-Reduce | 分而治之：先分块处理后合并摘要 |
| Chunk | 文本分块，RAG 检索的最小单元 |
| Embedding | 文本向量表示，用于语义相似度计算 |
| LanceDB | 嵌入式向量数据库 |
| Tantivy | Rust 全文搜索引擎（类似 Lucene） |
| Coding Plan | 百炼固定月费订阅，专属 `sk-sp-` Key + `coding.dashscope.aliyuncs.com` |
| 通义千问（Qwen） | 阿里云大语言模型，Coding Plan 套餐内提供 qwen3.5-plus 等 |
| DashScope 按量计费 | 百炼常规 API（`sk-` Key），产品正式发布推荐备选 |
| Ollama | 本地 LLM 运行时（可选，加载 qwen2.5 离线降级） |
| pnpm | 唯一包管理器，严格依赖锁定 |
| NER | Named Entity Recognition，命名实体识别 |

---

*本文档将随项目演进持续更新。*
