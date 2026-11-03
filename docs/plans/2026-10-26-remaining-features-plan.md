# 剩余功能与设计债收尾方案

日期：2026-10-26 ｜ 前置：br 全图族闭环（docs/br-label-fix-plan.md §9）、便签轮、ZenUML 轮均已落地并验证。

## 0. 基线（当前真实状态）

- 扫描语料 268 探针：**renders 238 / throws 19 / security-blocked 11 / silent-drop 0 / literal-markup 0 / security-leak 0**。
- 19 个 throws 全部是有意拒绝：11 个安全类（`url()`/`<script>`/`<img onerror>` 注入载荷）、4 个正确性守卫（sankey 环检测、非数值权重、未闭合标签、```js 围栏）、**4 个真功能缺口**（block 嵌套、kanban 元数据、architecture align、wardley evolve）+ sankey config 守卫性拒绝。
- 另有 ZenUML 门禁自身拦截的 create/destroy 与多箭头（`->>`/`-->>`）形态。
- 未提交面：渲染器 25 个修改 + 3 个新测试文件；应用 5 个修改。版本已备 0.4.3（未发布）。

**结论**：内容静默丢失类缺陷已清零；剩余工作是"明确说不"的功能补齐 + 三项设计债 + 发布。

---

## 阶段 0 —— 基线固化（需你确认，先做）

后续每一轮都在同一工作区叠加，回归定位成本在上升；且 `file:vendor` 依赖在发布前对克隆者不可复现。**先提交、再开工。**

按 Lore 协议拆成逻辑提交（建议 5 个）：

1. `feat(parser): close the <br/> label fidelity gap across all 16 remaining families`（本轮 br 批 2/3/4 + 几何门禁）
2. `fix(renderer): self-review fixes — cynefin pitch, quadrant empty label, venn id, gantt title, sankey dy`（review 修复轮）
3. `feat(diagram): render class notes and wrap sequence notes on explicit breaks`
4. `feat(zenuml): lower onto the sequence layout with if/else/loop control blocks`
5. `release: prepare xmermaid 0.4.3`（版本/锁文件）

发布节奏二选一：**A（推荐）**——先 `npm publish` 0.4.3（含已完成的四轮价值），应用翻回 registry 引用，后续批次留给 0.4.4；**B**——继续攒功能到 0.4.3 一次性发。发布是对外动作，等你拍板。

---

## 阶段 1 —— 小功能批（每项独立可发布，预估合计 1 轮完成）

按 **AI 频率 × 实现成本** 排序，全部复用既有管线：

### 1a. ZenUML `create`/`destroy` + 多箭头（成本：极小）

- **依据**：zenuml 已降级 sequence，`SequenceEvent::Create/Destroy` 事件已存在（ast.rs），sequence 渲染已支持生命周期与生命线终止——纯接线。
- **改动**：`parser.rs parse_zenuml`（`create X`/`destroy X` 行 → 事件；箭头表加 `->>` 实心箭头、`-->>` 虚线箭头）；`support.ts` 门禁正则收窄（去掉 create/destroy 与 `--?>{2,}`，保留 sequence 式关键字 alt/opt/par/end）；语料 +2 探针。
- **验收**：Rust 解析测试、real-WASM 布局断言（事件序）、渲染层断言（生命线终止/虚线）、corpus expect: renders、矩阵条目。

### 1b. Sankey `config` 块（成本：小）

- **依据**：现直接抛 "Sankey configuration directives are not supported yet"；AI 写 sankey 常带 `config: { showValues: true }`。
- **改动**：`parse_sankey` 解析带引号键值的 `config:` 块（接受的键：`showValues`，其余键 → 警告非报错）；`SankeyAst` 增 `config`（serde default）；渲染器在 `showValues` 时于连线中点画数值标签；TS 门禁放行 config 块。
- **验收**：同 1a 模式 + 一条"未知 config 键 → 警告不阻断"用例。

### 1c. Wardley `evolve`（成本：中小）

- **依据**：evolve 是 Wardley 图核心语法（AI 写 wardley 几乎必带）；现抛错。
- **改动**：`parse_wardley` 增 `evolve X 0.85 [label]`（目标须已声明，进化值 0–1）；`WardleyAst` 增 evolutions；`wardley.rs` 布局算进化箭头几何（组件 y 不变，从当前 x 到进化 x 的虚线箭头）；svg 渲染器画箭头 + 标签；TS 门禁放行 evolve。
- **验收**：语料 wardley-evolve 探针翻转为 renders + 新增带标签探针；几何断言（箭头起点=组件中心、终点 x=进化值映射、不越 plot 边界——沿用本轮建立的几何门禁风格）。

### 1d. Kanban 元数据扩展（成本：小中）

- **依据**：现 "metadata beyond `ticket`" 直接抛错；AI 常写 `@{ priority: high }`。
- **改动**：`split_kanban_metadata` 接受已知外观键（`priority`/`assigned`）渲染为卡片副文本；未知键降级为**警告**而非报错（与"render-with-degradation 优于 hard-fail"的既定原则一致）；卡片高度按副文本行数增长（吸取 cynefin 教训：高度与间距同改）。
- **验收**：已知键渲染断言、未知键警告断言、卡片不重叠几何断言。

---

## 阶段 2 —— block-beta 嵌套（成本：中大，单独一轮）

- **依据**：唯一需要动布局结构的项——现 block 是平铺网格（`columns N` + 行内 cell），嵌套需要递归子网格。
- **方案**：`parse_block` 支持 `blocks { … }` 子块（或行内 `A[...]` 内嵌）；布局改为递归网格：子块占父网格一个 cell，内部独立列宽计算；渲染复用 block-node。
- **风险**：布局重写引入几何回归——靠本轮建立的 viewBox/不重叠几何门禁 + 全量 real-WASM 契约测试兜底。
- **决策点**：若实现中发现网格布局需整体重构（超预算），按仓库惯例文档化顺延，不硬上。

---

## 阶段 3 —— 设计债（刻薄 review 立项的三项）

### 3a. `cloneEntry` 注入显式化（成本：极小，随阶段 1 顺手做）

把 `HTML_LABEL_LINE_BREAKS` 从 `cloneEntry` 运行时注入改为在各 `partial*()` 构造点显式声明（或统一 entries 组装函数），恢复**字面量=发布矩阵**的可读性。新增一个"矩阵字面量与 getSupportMatrix() 一致"的断言测试。

### 3b. 合并两个多行绘制器（成本：小中）

`appendLabelLines`（读属性、自算行高、要求调用顺序）与 `setTextLines`（center+fontSize 显式参数）统一为一个显式参数化 painter（锚点模式 + fontSize 入参），删除读属性反契约。纯 `svg.ts` 内部重构，行为不变，靠 21 项 br 渲染测试 + 几何门禁护航。

### 3c. `Label` newtype 封死 bug 类（成本：大，单独一轮，放在功能之后）

- **现状**：`sanitize_label_text` 是"每个字段必须记得调用"的约定——本轮 16 个洞与上轮 12 个洞是同一类病。扫描门禁（LITERAL_MARKUP_CEILING=0 + 30 探针）只能护栏已有图族，新图族裸奔。
- **方案**：`struct Label(String)` + `serde(transparent)`（JSON 形状不变，real-WASM 契约测试零改动）；AST 全部 label/title/note 字段 String→Label；唯一构造函数 `Label::sanitize(&str)`——未清洗字符串类型层面到不了 AST；layout/renderer 经 `as_str()` 消费。
- **改动面**：约 40 个字段、parser 全部标签调用点、layout 读取点。机械但宽。
- **为何放最后**：若先行，阶段 1 新增字段（kanban 副文本、wardley evolve 标签、sankey config）直接建在 newtype 上；但 newtype 是最大单点风险，先交付可见功能价值、以扫描门禁护住空窗，再一次性迁移——新字段到时的二次迁移成本仅几个字段，可接受。这是明确的取舍，不是疏忽。

---

## 阶段 4（可选）—— architecture 余项

`align` 指令、junction、图标字形。AI 频率低于上述各项，若阶段 1–3 完成且预算允许再做；否则维持文档化拒绝。

---

## 每阶段统一验收门禁

- 新能力五件套：Rust 解析测试 + real-WASM 布局断言 + 渲染层断言 + corpus 探针（`expect: 'renders'`）+ 矩阵条目（带 `SUPPORT_RENDER_SAMPLES` 样例）。
- 门禁只进不退：`RENDERS_FLOOR` 递增、`THROWS_CEILING` 递减、`SILENT_DROP_CEILING=0`、`LITERAL_MARKUP_CEILING=0`、`security-leak=0` 硬断言保持。
- 几何断言随新形状补充（tspan 在 viewBox 内、相邻元素不重叠——沿用 cynefin/gantt 建立的模式）。
- README 双语 + CodeStable changelog + `verify:release` 7/7 + repack + 应用哈希一致同步 + 应用全链路（单测 + Playwright）。
- 安全不变量永不放行：`click` 回调、`url()` 样式、危险协议照旧拦截，每轮跑 security 套件。

## 明确不做

- zenuml 里的 sequence 式关键字（alt/opt/par）——非该方言语法，维持拒绝。
- 安全类 11 个 throws 的任何"支持"。
- Label newtype 不与功能轮混做（宽改动不叠功能，可回滚性优先）。
- block 嵌套超预算则文档化顺延，不降质量硬上。
