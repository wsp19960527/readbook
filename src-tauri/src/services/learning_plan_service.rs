//! 学习规划业务：创建目标、LLM 生成递进式路线图、进度统计与提醒。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    CreateLearningGoalInput, LearningGoal, LearningGoalWithProgress, PlanItem, PlanItemWithBook,
    UpdatePlanItemInput, now_iso,
};
use crate::services::ai_service::chat_completion;
use chrono::{Duration, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct GeneratedPlanItem {
    #[serde(default)]
    phase: Option<String>,
    title: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    book_title: Option<String>,
    #[serde(default)]
    target_minutes: Option<i64>,
    #[serde(default)]
    due_date: Option<String>,
}

#[derive(Debug, Clone)]
struct RoadmapStep {
    phase: String,
    title: String,
    description: String,
    book_hint: Option<String>,
    target_minutes: i64,
}

/// 创建学习目标；默认生成由浅入深的路线图任务（非仅每日时长）。
pub async fn create_learning_goal(
    pool: &SqlitePool,
    input: CreateLearningGoalInput,
) -> AppResult<LearningGoalWithProgress> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Other("学习目标不能为空".into()));
    }

    let now = now_iso();
    let cadence = normalize_cadence(input.cadence.as_deref().unwrap_or("daily"));
    let daily_minutes = input.daily_minutes.unwrap_or(30).clamp(5, 480);

    let goal = LearningGoal {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        description: input
            .description
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty()),
        target_date: input.target_date.filter(|d| !d.trim().is_empty()),
        cadence,
        daily_minutes,
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_learning_goal(pool, &goal).await?;

    let _ = crate::services::user_profile_service::add_goal_memory(pool, &goal.title).await;

    if input.generate_plan.unwrap_or(true) {
        ensure_plan_items(pool, &goal).await?;
    }

    build_goal_progress(pool, &goal).await
}

pub async fn regenerate_learning_plan(pool: &SqlitePool, goal_id: &str) -> AppResult<LearningGoalWithProgress> {
    let goal = db::get_learning_goal(pool, goal_id).await?;
    db::delete_plan_items_for_goal(pool, goal_id).await?;
    ensure_plan_items(pool, &goal).await?;
    build_goal_progress(pool, &goal).await
}

pub async fn list_goals_with_progress(pool: &SqlitePool) -> AppResult<Vec<LearningGoalWithProgress>> {
    let goals = db::list_learning_goals(pool).await?;
    let mut result = Vec::with_capacity(goals.len());
    for goal in goals {
        result.push(build_goal_progress(pool, &goal).await?);
    }
    Ok(result)
}

pub async fn list_plan_items_with_books(
    pool: &SqlitePool,
    goal_id: &str,
) -> AppResult<Vec<PlanItemWithBook>> {
    let items = db::list_plan_items(pool, goal_id).await?;
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        let (book_title, book_progress) = if let Some(book_id) = item.book_id.as_deref() {
            if let Ok(book) = db::get_book(pool, book_id).await {
                (Some(book.title), Some(book.progress))
            } else {
                (item.external_book_title.clone(), None)
            }
        } else {
            (item.external_book_title.clone(), None)
        };
        result.push(PlanItemWithBook {
            item,
            book_title,
            book_progress,
        });
    }
    Ok(result)
}

pub async fn update_plan_item(
    pool: &SqlitePool,
    input: UpdatePlanItemInput,
) -> AppResult<PlanItem> {
    if let Some(status) = input.status.as_deref() {
        let normalized = match status {
            "pending" | "in_progress" | "done" | "skipped" => status,
            _ => return Err(AppError::Other("无效的任务状态".into())),
        };
        db::update_plan_item_status(pool, &input.item_id, normalized, &now_iso()).await?;
    }
    get_plan_item_by_id(pool, &input.item_id).await
}

async fn get_plan_item_by_id(pool: &SqlitePool, item_id: &str) -> AppResult<PlanItem> {
    let item: Option<PlanItem> = sqlx::query_as(
        "SELECT * FROM plan_items WHERE id = ?",
    )
    .bind(item_id)
    .fetch_optional(pool)
    .await?;
    item.ok_or_else(|| AppError::Other(format!("plan item not found: {item_id}")))
}

pub async fn delete_goal(pool: &SqlitePool, goal_id: &str) -> AppResult<()> {
    db::delete_learning_goal(pool, goal_id).await
}

/// 优先生成 AI 路线图；失败或结果为空时回退到内置模板，确保总有可执行步骤。
async fn ensure_plan_items(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<()> {
    if let Err(err) = generate_plan_items(pool, goal).await {
        eprintln!("AI 学习路线图生成失败，将使用模板路线: {err}");
    }
    let (count, _) = db::count_plan_items(pool, &goal.id).await?;
    if count == 0 {
        generate_roadmap_fallback(pool, goal).await?;
    }
    Ok(())
}

async fn generate_plan_items(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<()> {
    let settings = db::load_settings(pool).await?;
    if settings.llm_api_key.trim().is_empty() {
        return generate_roadmap_fallback(pool, goal).await;
    }

    // 路线图 JSON 较长，适当提高 token 上限，避免截断成半截计划
    let mut plan_settings = settings.clone();
    plan_settings.llm_max_tokens = plan_settings.llm_max_tokens.max(4096);

    let system = roadmap_system_prompt();
    let user = roadmap_user_prompt(goal);

    let raw = chat_completion(&plan_settings, system, &user).await?;
    let parsed = parse_plan_json(&raw)?;
    if parsed.is_empty() || is_generic_roadmap(&parsed) {
        eprintln!("AI 返回空泛或无效路线图，改用领域模板");
        return generate_roadmap_fallback(pool, goal).await;
    }

    insert_generated_items(pool, goal, parsed).await
}

fn roadmap_system_prompt() -> &'static str {
    "你是领域学习路径规划师。只输出该领域的知识单元路线，从零基础一步步深入。\n\
输出纯 JSON 数组，不要 markdown、不要解释。\n\
格式：[{\"phase\":\"阶段名\",\"title\":\"具体知识单元名\",\"description\":\"学什么知识点；练什么练习/小作业；如何验收掌握\",\"book_title\":\"具体教材或官方文档名\",\"target_minutes\":2400,\"due_date\":null}]\n\
硬性要求：\n\
1. 必须针对用户目标所属领域拆知识单元，禁止输出通用学习方法。\n\
2. 正确示例（Python）：环境与语法 → 数据类型与控制流 → 函数与模块 → 面向对象 → 标准库 → 第三方库/方向选学 → 综合项目。\n\
3. 正确示例（前端）：HTML → CSS → JavaScript → TypeScript → React/Vue → 工程化 → 项目。\n\
4. 错误示例（严禁）：梳理学习范围、建立核心概念框架、精读与笔记、交叉验证理解、输出驱动学习、复盘巩固、规划准备。\n\
5. 8-14 个任务；title 必须是可单独学习的知识点/技能名；phase 按入门→核心→进阶→实战递进。\n\
6. 每步必须有具体 book_title（教材名或官方文档）；不要假设用户已有藏书。\n\
7. target_minutes 为该知识单元预计总投入（分钟）：入门单元 600-2400（10-40h），核心模块 1800-4800（30-80h），综合项目 2400-6000（40-100h）。\n\
8. due_date 仅在用户给出目标日期时按阶段均匀填 YYYY-MM-DD，否则一律 null。"
}

fn roadmap_user_prompt(goal: &LearningGoal) -> String {
    format!(
        "请为下列目标生成「该领域专属」的递进学习路线（不是学习方法 checklist）：\n\
目标：{}\n\
补充说明：{}\n\
目标完成日期：{}\n\
每日可投入：约 {} 分钟（仅用于估算节奏，不要据此把任务写成「每天读一会」）\n\
\n\
请先判断领域，再按该领域公认的入门→进阶顺序拆步骤。每一步的 title 必须出现具体知识点名称。",
        goal.title,
        goal.description.as_deref().unwrap_or("无（按零基础规划）"),
        goal.target_date.as_deref().unwrap_or("未设定"),
        goal.daily_minutes,
    )
}

/// 检测空泛「学习方法论」路线图（应被拒绝并回退模板）。
fn is_generic_roadmap(items: &[GeneratedPlanItem]) -> bool {
    if items.len() < 4 {
        return true;
    }
    let banned = [
        "梳理学习范围",
        "验收标准",
        "建立核心概念框架",
        "精读与笔记",
        "交叉验证",
        "输出驱动",
        "规划准备",
        "复盘巩固",
        "总结与复习",
        "通读第一本",
        "知识脉络图",
        "疑问清单",
    ];
    let generic_hits = items
        .iter()
        .filter(|item| {
            let blob = format!(
                "{} {}",
                item.title,
                item.description.as_deref().unwrap_or("")
            );
            banned.iter().any(|kw| blob.contains(kw))
        })
        .count();
    // 超过一半步骤都是方法论空话 → 判定为不可用
    generic_hits * 2 >= items.len()
}

async fn generate_roadmap_fallback(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<()> {
    let steps = build_template_roadmap(&goal.title, goal.description.as_deref());
    let generated: Vec<GeneratedPlanItem> = steps
        .into_iter()
        .map(|step| GeneratedPlanItem {
            phase: Some(step.phase),
            title: step.title,
            description: Some(step.description),
            book_title: step.book_hint,
            target_minutes: Some(step.target_minutes),
            due_date: None,
        })
        .collect();
    insert_generated_items(pool, goal, generated).await
}

async fn insert_generated_items(
    pool: &SqlitePool,
    goal: &LearningGoal,
    parsed: Vec<GeneratedPlanItem>,
) -> AppResult<()> {
    let now = now_iso();
    for (index, generated) in parsed.into_iter().enumerate() {
        let title = generated.title.trim();
        if title.is_empty() {
            continue;
        }
        // 规划阶段只推荐书目，不自动绑定书架已有书籍（用户通常尚未备齐教材）
        let item = PlanItem {
            id: Uuid::new_v4().to_string(),
            goal_id: goal.id.clone(),
            book_id: None,
            external_book_title: generated
                .book_title
                .filter(|t| !t.trim().is_empty() && t.trim().to_lowercase() != "null"),
            title: title.into(),
            description: generated.description,
            phase: generated.phase.filter(|p| !p.trim().is_empty()),
            target_minutes: normalize_study_minutes(generated.target_minutes),
            due_date: generated.due_date,
            sort_order: index as i64,
            status: "pending".into(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        db::insert_plan_item(pool, &item).await?;
    }

    db::update_learning_goal_timestamp(pool, &goal.id, &now).await?;
    Ok(())
}

/// 单步预计总学习时长（分钟），允许数小时到数百小时量级。
fn normalize_study_minutes(raw: Option<i64>) -> i64 {
    raw.unwrap_or(40 * 60).clamp(60, 25_000)
}

fn build_template_roadmap(goal_title: &str, description: Option<&str>) -> Vec<RoadmapStep> {
    let context = format!(
        "{} {}",
        goal_title,
        description.unwrap_or_default()
    )
    .to_lowercase();

    if matches_topic(
        &context,
        &[
            "前端",
            "frontend",
            "web开发",
            "web 开发",
            "javascript",
            "react",
            "vue",
            "html",
            "css",
        ],
    ) {
        return vec![
            step_hours("基础入门", "HTML 语义化与文档结构", "学：常用标签、表单、语义化结构。练：手写 2 个静态页面。验收：页面结构清晰、表单可用。", Some("MDN Web Docs · HTML"), 25),
            step_hours("基础入门", "CSS 布局与响应式", "学：盒模型、Flex/Grid、媒体查询。练：还原常见布局。验收：桌面/移动两端可用。", Some("MDN Web Docs · CSS"), 40),
            step_hours("核心语言", "JavaScript 基础语法", "学：变量、函数、数组对象、DOM 与事件。练：交互小功能。验收：能独立写页面交互。", Some("《JavaScript 高级程序设计》前几章"), 60),
            step_hours("核心语言", "JavaScript 进阶", "学：异步、闭包、模块化、ES6+。练：封装工具函数。验收：理解事件循环与模块导入。", Some("《JavaScript 高级程序设计》进阶部分"), 70),
            step_hours("类型与框架", "TypeScript 入门", "学：类型、接口、泛型。练：给小项目加类型。验收：完成类型安全改造。", Some("TypeScript Handbook"), 40),
            step_hours("类型与框架", "React 或 Vue 二选一", "学：组件、状态、路由。练：小型 SPA。验收：完成可交互单页应用。", Some("官方文档（React / Vue）"), 90),
            step_hours("工程化实践", "构建工具与包管理", "学：npm/pnpm、Vite。练：从零搭建脚手架。验收：能独立初始化并构建项目。", Some("Vite 官方文档"), 30),
            step_hours("工程化实践", "综合项目实战", "学：整合前端技术栈。练：完成可展示作品。验收：有 README、可运行、能演示。", None, 60),
        ];
    }

    if matches_topic(&context, &["python", "蟒蛇", "爬虫", "数据分析", "django", "flask", "fastapi"]) {
        return vec![
            step_hours("环境入门", "Python 环境与基础语法", "学：安装、交互解释器、变量、运算符、输入输出。练：写 10 个小脚本。验收：能独立运行 .py 文件。", Some("《Python 编程：从入门到实践》第 1–2 章"), 25),
            step_hours("环境入门", "数据类型与控制流", "学：字符串/列表/字典、if/for/while。练：完成若干练习题。验收：能处理常见数据结构与分支循环。", Some("《Python 编程：从入门到实践》第 3–7 章"), 40),
            step_hours("语言核心", "函数、模块与包", "学：函数定义、参数、返回值、模块导入、虚拟环境。练：拆分多文件小项目。验收：能组织可复用模块。", Some("官方 Tutorial · Modules"), 40),
            step_hours("语言核心", "文件、异常与常用标准库", "学：读写文件、异常处理、pathlib/json/datetime。练：日志与配置读写工具。验收：能稳健处理文件与错误。", Some("官方 Library Reference 选读"), 35),
            step_hours("面向对象", "类与面向对象基础", "学：类、实例、继承、魔法方法。练：建模一个业务对象。验收：能用 OOP 表达领域模型。", Some("《流畅的 Python》相关章节或官方 OOP 教程"), 45),
            step_hours("方向进阶", "常用第三方库入门", "学：按目标选学 requests / pandas / 或 Web 框架。练：完成一个小工具。验收：能安装依赖并写出可运行程序。", Some("所选库官方文档"), 50),
            step_hours("方向进阶", "测试与代码规范", "学：pytest 基础、类型注解、代码风格。练：为已有代码补测试。验收：核心函数有测试覆盖。", Some("pytest 文档"), 30),
            step_hours("综合实战", "完整小项目", "学：需求拆解与迭代。练：做一个 CLI/爬虫/数据分析/简易 Web 项目。验收：可演示、有 README、代码可运行。", None, 60),
        ];
    }

    if matches_topic(&context, &["中医", "中医学", "针灸", "中药"]) {
        return vec![
            step_hours("理论基础", "中医基础理论", "学：阴阳五行、藏象经络、病因病机。练：概念卡片与关系图。验收：能口述整体观框架。", Some("《中医基础理论》（规划教材）"), 120),
            step_hours("经典研读", "《黄帝内经》选读", "学：素问/灵枢核心篇章。练：摘录笔记。验收：能解释天人合一与治未病。", Some("《黄帝内经素问》白话导读"), 100),
            step_hours("经典研读", "《伤寒论》或《金匮要略》入门", "学：六经辨证或杂病辨证。练：方证对照笔记。验收：熟悉经典方证思路。", Some("《伤寒论讲义》或《金匮要略》教材"), 100),
            step_hours("诊断技能", "望闻问切四诊", "学：四诊合参与常见证候。练：模拟问诊记录。验收：能做基础辨证。", Some("《中医诊断学》"), 80),
            step_hours("方药体系", "中药学与方剂学", "学：性味归经、君臣佐使、经典方。练：默写常用方组成。验收：掌握核心方药逻辑。", Some("《中药学》《方剂学》"), 120),
            step_hours("临床入门", "常见病症辨证思路", "学：内科常见病辨证。练：案例笔记与思维导图。验收：能分析简单医案。", Some("《中医内科学》选读"), 80),
            step_hours("实践巩固", "跟师/案例复盘", "学：临床观察与反思。练：记录医案复盘。验收：形成个人案例库。", None, 60),
        ];
    }

    if matches_topic(&context, &["哲学", "西方哲学", "哲学史"]) {
        return vec![
            step_hours("古希腊", "前苏格拉底与苏格拉底", "学：本原问题、智者学派、苏格拉底方法。练：概念笔记。验收：能区分主要学派。", Some("《西方哲学史》卷一相关章节"), 40),
            step_hours("古典时期", "柏拉图与亚里士多德", "学：理念论、形而上学、伦理学。练：选读笔记。验收：能比较二人核心主张。", Some("《理想国》选读 + 哲学史教材"), 80),
            step_hours("中世纪", "经院哲学选读", "学：奥古斯丁、阿奎那核心命题。练：问题清单。验收：理解信仰与理性关系。", Some("《西方哲学史》中世纪部分"), 50),
            step_hours("近代", "理性主义与经验主义", "学：笛卡尔、洛克、休谟争论。练：对照表。验收：能说明两条路线差异。", Some("《第一哲学沉思集》选读"), 80),
            step_hours("近代", "康德批判哲学", "学：纯粹理性批判核心论证。练：导读笔记。验收：能复述范畴与物自体要点。", Some("《纯粹理性批判》导读"), 100),
            step_hours("现代", "存在主义或分析哲学选读", "学：择一深入。练：读书报告。验收：完成一篇主题笔记。", None, 60),
        ];
    }

    if matches_topic(&context, &["英语", "外语", "雅思", "托福"]) {
        return vec![
            step_hours("基础巩固", "核心词汇与语法", "学：高频词、时态语态、从句。练：每日词汇+语法题。验收：掌握基础骨架。", Some("体系教材（如《新概念英语》）"), 60),
            step_hours("输入训练", "精读短文", "学：长难句分析。练：每日精读一篇。验收：能拆解复杂句。", None, 40),
            step_hours("输入训练", "泛读扩展", "学：快速获取信息。练：题材泛读。验收：提升阅读流畅度。", None, 40),
            step_hours("输出训练", "写作与口语", "学：段落结构与表达。练：每周写作/口语。验收：能完成限时输出。", None, 60),
            step_hours("模拟冲刺", "真题/模考", "学：题型策略。练：套题限时。验收：错题可归类改进。", Some("目标考试官方真题集"), 40),
        ];
    }

    // 未知领域：仍按「该主题的知识单元」结构生成，避免方法论空话
    let topic = goal_title.trim();
    vec![
        step_hours(
            "入门基础",
            &format!("{topic}：核心概念与术语"),
            "学：该领域最基础的概念、术语与问题域。练：整理术语表。验收：能向他人讲清这门学问研究什么。",
            None,
            30,
        ),
        step_hours(
            "入门基础",
            &format!("{topic}：入门教材通读"),
            "学：选定一本公认入门书/官方入门文档通读。练：每章笔记与习题。验收：完成入门书主体章节。",
            None,
            50,
        ),
        step_hours(
            "核心技能",
            &format!("{topic}：基础技能训练"),
            "学：该领域必备的基础操作/方法。练：完成一组入门练习。验收：能独立完成基础任务。",
            None,
            50,
        ),
        step_hours(
            "核心技能",
            &format!("{topic}：核心知识模块 A"),
            "学：该领域第一块核心知识（按教材目录前半）。练：专项练习。验收：能解答该模块典型问题。",
            None,
            60,
        ),
        step_hours(
            "进阶深入",
            &format!("{topic}：核心知识模块 B"),
            "学：该领域第二块核心知识（按教材目录后半）。练：专项练习。验收：能整合前后模块。",
            None,
            60,
        ),
        step_hours(
            "进阶深入",
            &format!("{topic}：进阶主题选学"),
            "学：选 1 个进阶方向深入。练：专题笔记或小实验。验收：有可展示的专题成果。",
            None,
            50,
        ),
        step_hours(
            "综合实战",
            &format!("{topic}：综合项目/案例"),
            "学：把所学串起来做一件完整事。练：项目或案例分析。验收：成果可演示、可复盘。",
            None,
            60,
        ),
    ]
}

fn step_hours(
    phase: &str,
    title: &str,
    description: &str,
    book_hint: Option<&str>,
    estimated_hours: i64,
) -> RoadmapStep {
    step(phase, title, description, book_hint, estimated_hours * 60)
}

fn step(
    phase: &str,
    title: &str,
    description: &str,
    book_hint: Option<&str>,
    target_minutes: i64,
) -> RoadmapStep {
    RoadmapStep {
        phase: phase.into(),
        title: title.into(),
        description: description.into(),
        book_hint: book_hint.map(str::to_string),
        target_minutes,
    }
}

fn matches_topic(context: &str, keywords: &[&str]) -> bool {
    keywords.iter().any(|kw| context.contains(kw))
}

async fn build_goal_progress(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<LearningGoalWithProgress> {
    let (item_count, done_count) = db::count_plan_items(pool, &goal.id).await?;
    let since_day = period_start_day(&goal.cadence);
    let book_ids = db::list_plan_book_ids(pool, &goal.id).await?;
    let period_actual_seconds =
        db::sum_reading_seconds_for_books_since(pool, &book_ids, &since_day).await?;
    let period_target_seconds = period_target_seconds(goal);

    Ok(LearningGoalWithProgress {
        goal: goal.clone(),
        item_count,
        done_count,
        period_target_seconds,
        period_actual_seconds,
    })
}

pub fn period_start_day(cadence: &str) -> String {
    let today = Utc::now().date_naive();
    let start = match cadence {
        "weekly" => today - Duration::days(6),
        "monthly" => today - Duration::days(29),
        "yearly" => today - Duration::days(364),
        _ => today,
    };
    start.format("%Y-%m-%d").to_string()
}

pub fn period_target_seconds(goal: &LearningGoal) -> i64 {
    let daily = goal.daily_minutes * 60;
    match goal.cadence.as_str() {
        "weekly" => daily * 7,
        "monthly" => daily * 30,
        "yearly" => daily * 365,
        _ => daily,
    }
}

fn normalize_cadence(raw: &str) -> String {
    match raw {
        "weekly" | "monthly" | "yearly" => raw.into(),
        _ => "daily".into(),
    }
}

fn parse_plan_json(raw: &str) -> AppResult<Vec<GeneratedPlanItem>> {
    let trimmed = raw.trim();
    let json_text = if let Some(start) = trimmed.find('[') {
        if let Some(end) = trimmed.rfind(']') {
            &trimmed[start..=end]
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    serde_json::from_str(json_text)
        .map_err(|err| AppError::ParseError(format!("学习计划 JSON 解析失败: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LearningGoal;

    #[test]
    fn period_target_scales_by_cadence() {
        let goal = LearningGoal {
            id: "g1".into(),
            title: "测试".into(),
            description: None,
            target_date: None,
            cadence: "weekly".into(),
            daily_minutes: 30,
            status: "active".into(),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        assert_eq!(period_target_seconds(&goal), 30 * 60 * 7);
    }

    #[test]
    fn parses_plan_json_array() {
        let raw = r#"```json
[{"phase":"基础","title":"读第一章","book_title":"测试书","target_minutes":20}]
```"#;
        let items = parse_plan_json(raw).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "读第一章");
        assert_eq!(items[0].phase.as_deref(), Some("基础"));
    }

    #[test]
    fn frontend_roadmap_has_phases() {
        let steps = build_template_roadmap("系统学习前端开发", None);
        assert!(steps.len() >= 6);
        assert!(steps.iter().any(|s| s.title.contains("HTML")));
        assert!(steps.iter().any(|s| s.title.contains("JavaScript")));
    }

    #[test]
    fn python_roadmap_is_progressive_knowledge_units() {
        let steps = build_template_roadmap("学习 python", None);
        assert!(steps.len() >= 6);
        assert!(steps.iter().any(|s| s.title.contains("基础语法")));
        assert!(steps.iter().any(|s| s.title.contains("面向对象") || s.title.contains("函数")));
        assert!(steps.iter().any(|s| s.title.contains("项目")));
        // 不应再出现方法论空话
        assert!(!steps.iter().any(|s| s.title.contains("梳理学习范围")));
        assert!(!steps.iter().any(|s| s.title.contains("精读与笔记")));
    }

    #[test]
    fn rejects_generic_meta_roadmap() {
        let generic = vec![
            GeneratedPlanItem {
                phase: Some("规划准备".into()),
                title: "梳理学习范围与验收标准".into(),
                description: Some("明确知识模块".into()),
                book_title: None,
                target_minutes: Some(600),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("基础阶段".into()),
                title: "建立核心概念框架".into(),
                description: Some("通读第一本入门材料".into()),
                book_title: None,
                target_minutes: Some(2400),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("基础阶段".into()),
                title: "精读与笔记".into(),
                description: Some("整理疑问清单".into()),
                book_title: None,
                target_minutes: Some(3600),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("实践阶段".into()),
                title: "输出驱动学习".into(),
                description: Some("写文章做项目".into()),
                book_title: None,
                target_minutes: Some(3600),
                due_date: None,
            },
        ];
        assert!(is_generic_roadmap(&generic));

        let concrete = vec![
            GeneratedPlanItem {
                phase: Some("环境入门".into()),
                title: "Python 环境与基础语法".into(),
                description: Some("安装与变量".into()),
                book_title: Some("《Python 编程》".into()),
                target_minutes: Some(1500),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("环境入门".into()),
                title: "数据类型与控制流".into(),
                description: Some("列表字典循环".into()),
                book_title: Some("《Python 编程》".into()),
                target_minutes: Some(2400),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("语言核心".into()),
                title: "函数、模块与包".into(),
                description: Some("函数与模块".into()),
                book_title: Some("官方 Tutorial".into()),
                target_minutes: Some(2400),
                due_date: None,
            },
            GeneratedPlanItem {
                phase: Some("综合实战".into()),
                title: "完整小项目".into(),
                description: Some("做一个 CLI".into()),
                book_title: None,
                target_minutes: Some(3600),
                due_date: None,
            },
        ];
        assert!(!is_generic_roadmap(&concrete));
    }

    #[test]
    fn tcm_roadmap_has_realistic_duration() {
        let steps = build_template_roadmap("中医", None);
        let theory = steps.iter().find(|s| s.title.contains("中医基础理论")).unwrap();
        assert!(theory.target_minutes >= 60 * 80, "基础理论应至少数十小时");
        assert!(theory.book_hint.is_some());
    }

    #[test]
    fn normalize_study_minutes_allows_long_modules() {
        assert_eq!(normalize_study_minutes(Some(7200)), 7200);
        assert_eq!(normalize_study_minutes(Some(10)), 60);
    }
}
