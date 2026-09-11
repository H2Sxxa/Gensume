# Spec

## Goal

为 `Gensume` 后端建立一条可落地、可扩展、可审计的 RAG 摄入与检索链路：
- 以**批次级一次性描述/prompt**驱动 Agent 做“策略决策”；
- 由后端执行**确定性解析 → 切分 → 向量化 → LanceDB 入库**；
- 兼容当前本地 OSS LanceDB，并为未来 remote/enterprise 场景保留可移植边界。

## Problem Statement

当前代码具备 `parse/schema/storage` 基础，但缺少完整闭环和显式使用规范：
- 有解析和 schema，但未形成“批次规划 + 入库 + 检索”完整流水线；
- LanceDB 连接与表操作的使用约束未统一文档化；
- Agent 角色边界不清，存在“是否全量经过 Agent”的决策歧义。

需要一份实现前可执行的计划书，明确“怎么用、怎么做、怎么验收”。

## Context From Memory

- 当前仓库 RAG 更像 L0 摄入骨架：`parse -> schema -> local LanceDB`，检索/生成闭环待补齐。
- 文本优先（txt/md/pdf）在简历场景可作为 L0，图片跳过/OCR 作为后续增强。
- 本仓库目前是本地 OSS LanceDB；未来若切 remote，应坚持可移植查询模式（有界读取）。

## In Scope

- 批次级 Agent 规划抽象（Agent 仅做策略，不直接改写入库文本）。
- 解析策略与切分策略统一（txt/md/pdf；图片按策略跳过或兜底 OCR）。
- LanceDB 表与入库规则（幂等、去重、批次追踪、可回滚）。
- 检索最小闭环与接口契约（有界查询、可过滤、可溯源）。
- 本地 OSS LanceDB 的使用说明与 remote 兼容 guardrails。
- 计划中的验证路径（编译/最小功能测试/行为验收）。

## Out Of Scope

- 前端页面与交互设计。
- 完整 LLM 文案生成质量优化（如提示词工程、风格调优）。
- 远程 LanceDB Enterprise 的实际接入与迁移执行（本计划仅给约束）。
- 大规模离线任务调度系统（如消息队列、分布式工作流）。

## Constraints

- 语言与工程：Rust backend（axum、tokio、lancedb、rig-core、rig-lancedb）。
- 当前模式：本地 OSS LanceDB（非 `db://...` remote）。
- 向量维度：`1024`（与现有 `rag::schema::VECTOR_DIM` 一致）。
- 证据模型：保留 `id/content_hash/source_path/batch_id/ingested_at/text + embedding`。
- Agent 必须输出**结构化决策**（JSON），不直接产出“最终入库文本”。
- 查询必须有界（`limit` + `select` 语义），避免未来 remote 场景踩全表物化坑。

## Assumptions

- 批次输入可由调用方提供：`user_id`、文件列表、一次性批次描述（prompt）。
- 初期 embedding 能力可先以“可替换 provider”抽象占位；后续再接具体模型。
- 当前阶段允许本地文件系统作为用户级数据根目录。
- OCR 不是首发必需能力，可通过策略开关和待处理队列后补。

## Blocking Questions

- 是否已确定首发 embedding provider（本地模型/远程 API/混合）？
- 是否需要在首发就支持“按批次回滚删除 + 重放摄入”？
- 解析失败的容错策略是否要求“部分成功即提交”？

> 若以上不立即决策：计划可先按默认值推进（可插拔 embedding、支持部分成功、支持批次追踪但回滚先留接口）。

## Acceptance Criteria

```gherkin
Scenario: 批次级策略规划
  Given 用户提交一批材料与一次性批次描述
  When 系统调用批次规划器
  Then 返回结构化策略JSON（是否重解析、是否OCR、切分参数、抽取字段、入库策略）
  And 该策略可被后续管线无歧义执行
```

```gherkin
Scenario: 确定性摄入与去重
  Given 一批可解析文档
  When 执行解析、切分、哈希、向量化并写入 LanceDB
  Then 每个 chunk 都有可追踪的 source_path 与 batch_id
  And 相同规范化文本具有稳定 content_hash
  And 非支持类型不会中断整批处理
```

```gherkin
Scenario: 最小检索闭环
  Given 某用户已有已入库证据
  When 发起语义检索请求
  Then 返回有界数量的结果（top-k）
  And 返回字段包含 text/source_path/batch_id（及可选距离）
```

非行为性验收项：
- 计划文档包含本地/远程 LanceDB 使用边界与可移植规则。
- 不使用“全表物化”作为默认读路径。
- 接口与模块命名体现“Agent 决策层”与“确定性执行层”分离。

## Edge Cases

- PDF 抽取为空文本：记录 warning，按策略跳过。
- 图片/扫描件：若策略 `need_ocr=false` 则跳过且计入报告；`true` 则入 OCR 待处理。
- 单文档超长：切分器按配置拆分，禁止超大 chunk 直接入库。
- embedding 失败：按 chunk 级失败收敛并记录；整批是否失败由策略控制。
- 向量维度不匹配：立即失败并标记配置错误（防止脏数据入库）。
- 同批次重复内容：由 `content_hash` 去重（可选仅保留首条）。
- 用户数据隔离：不同 `user_id` 必须写入独立目录/命名空间。
- 未来 remote 迁移：禁止默认写法依赖 local-only 辅助能力。

## Validation Plan

- 静态检查：`cargo check -p gensume-backend`。
- 单元测试（建议新增）：
  - `parse_file` 支持/跳过行为；
  - `chunking` 输出上限与稳定性；
  - `content_hash` 稳定性；
  - 策略 JSON 反序列化校验。
- 集成测试（最小）：
  - 构造批次 -> 执行摄入 -> 查询 top-k -> 验证字段完整。
- LanceDB 使用守则检查：
  - 不引入全表 materialization 默认路径；
  - 查询链路明确 limit/select 语义。

## Execution Plan

1. **模块抽象与契约定义**
   - 新增 `planner` 抽象（批次策略输入/输出结构体）。
   - 明确策略字段：`need_reparse`、`need_ocr`、`chunk_size`、`overlap`、`extract_fields`、`ingest_policy`。

2. **批次规划器实现（L0）**
   - 先实现 rule-based planner（读取批次描述和文件元信息）。
   - 预留 Agent provider trait：后续可替换为真实 LLM 调用。

3. **解析与切分执行层**
   - 复用现有 `rag::parse`；新增 `rag::chunk`（`text-splitter`）。
   - 将 chunk 与 `content_hash`、`source_path`、`batch_id` 绑定。

4. **存储与入库层**
   - 封装 LanceDB repository：
     - `ensure_evidence_table`（不存在则建表）；
     - `add_chunks`（append + 可选去重）；
     - `search`（nearest + limit + 字段投影）。
   - 明确本地目录根与未来 remote 配置位。

5. **路由与服务编排**
   - 新增摄入路由：`POST /rag/ingest-batch`。
   - 新增检索路由：`POST /rag/search`。
   - 输出包含批次报告：成功数/跳过数/失败数及原因。

6. **可观测与错误语义**
   - 统一错误码与 message（解析失败、向量失败、存储失败）。
   - 对跳过行为打 warning，对失败行为打 error。

7. **验证与收敛**
   - 完成最小测试样例；
   - 跑 `cargo check` + 关键路径手测；
   - 文档补充“如何使用批次描述 prompt”。

## LanceDB Usage Guide（依据 lancedb skill）

### 当前（local OSS）

- 连接：`lancedb::connect(path).execute().await`
- 建表：`connection.create_table(name, record_batch).execute().await`
- 开表：`connection.open_table(name).execute().await`
- 写入：`table.add(record_batch).execute().await`
- 查询：`table.query().nearest_to(&query_vec)?.limit(k)`（并按需选择返回列）

### 可移植规则（为 future remote 保底）

- 查询必须有界：显式 `limit`；避免无界/全表读取。
- 业务读路径优先 `query/search builder`，不要依赖 local-only 快捷物化。
- 若未来切 `db://...`：遵守 remote 约束，不在同名表上做 drop-then-reuse。

## Open Questions

- 批次策略 JSON 是否需要落库（便于审计与复现）？
- 是否在首发引入“按 source_path + hash 的硬去重索引”？
- 是否需要在入库后自动触发 index/optimize（仅 local 适用）？

## Self-Check

- Status: Planning only
- Blocking Questions: 有（embedding provider、回滚语义）
- Safe To Implement: Yes（按默认假设可先做 L0）
- Notes: 本文为实现前规格，不改变既有对外 API；实现时需先补最小可运行路径再迭代增强。
