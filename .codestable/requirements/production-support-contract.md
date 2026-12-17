---
doc_type: requirement
slug: production-support-contract
pitch: 让用户在安装前就知道 xmermaid 当前支持什么、不支持什么
status: current
last_reviewed: 2026-12-17
implemented_by:
  - ARCHITECTURE
  - 2026-06-02-release-support-matrix
  - 2026-06-02-pack-install-render-smoke
  - 2026-06-02-render-svg-api
  - 2026-06-02-support-analyzer-v1
  - 2026-06-02-structured-diagnostics-v1
  - 2026-06-02-security-policy-v1
  - 2026-06-02-production-docs-release-checklist
  - 2026-06-07-visual-flowchart-ast-contract
  - 2026-06-07-visual-edit-safety-gate
  - 2026-06-07-visual-roundtrip-contract-tests
  - 2026-07-29-sequence-advanced
tags: [production, support, release]
---

# 公开说明当前支持范围

## 用户故事

- 作为准备在文档站里安装 xmermaid 的开发者，我希望先知道哪些 Mermaid 图能跑，而不是装完才发现 sequence diagram 不能渲染。
- 作为维护发布包的人，我希望 README、package 描述和代码里的支持范围一致，而不是每次发布都靠人工记忆修文案。
- 作为遇到不支持语法的用户，我希望系统明确告诉我这是当前不支持，而不是把它包装成普通解析失败。
- 作为遇到不支持语法的用户，我希望系统指出具体不支持的是哪个 feature，并尽量告诉我在哪一行，而不是只说“partial support”。
- 作为 live editor 用户，我希望即使图还能渲染，也能看到当前 partial support 下不支持语法的 warning，而不是看到“没有诊断”。
- 作为 live editor 可视化编辑用户，我希望系统保留 Rust parser 已支持的 flowchart shape、edge style、label、direction 和 subgraph 语义，而不是因为 visual editor 自己的简化 parser 静默丢失这些内容。
- 作为 live editor 可视化编辑用户，我希望遇到当前明确 unsupported 的语法时系统阻断 visual rewrite 并告诉我原因，而不是把不认识的语法悄悄删掉。
- 作为 live editor 可视化编辑用户，我希望编辑后的源码在提交前通过 parse 和 render/layout validation，而不是 parse 过了但渲染炸了才污染文档。
- 作为维护者，我希望 visual edit 的回归测试使用真实 Rust/WASM parse/render 证明源码能闭环，而不是只相信 mock AST helper。
- 作为把 Mermaid 输入嵌入同源应用的开发者，我希望默认安全策略把 click callback 和危险 URL 明确阻断，HTML label 被清洗成纯文本，而不是默认信任输入。
- 作为发布维护者，我希望 release gate 用真实 packed tarball 证明安装、类型解析、WASM 加载和浏览器最小渲染路径能跑，而不是只相信仓库内测试。
- 作为发布维护者，我希望 README、package 描述、support matrix、安全说明和 release checklist 不同步时发布失败，而不是靠人工记忆发现漂移。
- 作为 SDK 使用者，我希望能拿到 SVG element 或 SVG string，而不是必须把渲染结果写进某个 DOM container 后再反查。

## 为什么需要

生产发布最怕承诺比实现大。xmermaid 现在能稳定覆盖一部分 flowchart，但项目描述容易让人以为它是完整 Mermaid 替代品。用户一旦按这个预期安装，第一张不支持的图就会变成信任损失。

## 怎么解决

把当前支持范围做成公开合同：README 讲清楚，package 描述不夸大，代码提供可查询的支持矩阵。用户可以在渲染前判断一个图大概属于支持、部分支持还是不支持。Flowchart 的 `classDef` / `class` / `style` 支持 `fill`、`stroke`、`color` 安全颜色值加 `stroke-width`、`stroke-dasharray`，`font-size` 等常见外观属性校验后接受并忽略（暂不渲染），按字段级最后赋值覆盖；视觉编辑在尚不能无损重写这类声明前必须只读。HTML 标签与 Markdown 字符串标签在 parser 层清洗为纯文本和换行，永远不作为可信 HTML 渲染。发布前还必须跑真实消费者 smoke：packed tarball 安装进临时项目，消费者 TypeScript 解析 root public API，浏览器加载 installed package 的 ESM bundle 与 WASM asset 并渲染最小 flowchart。SDK 同时提供容器替换 API、SVG element API 和 SVG string API，方便应用层选择自己的挂载、序列化或存储方式。支持分析器提供 `detectUnsupportedFeatures(source)`，把 unsupported diagram family 和已知 unsupported flowchart syntax 转成 feature id + range；render API 会把这些结果转为结构化 diagnostics，unsupported diagram 预先失败，unsupported flowchart syntax 作为 warning 随成功 SVG 返回，live editor 也消费同一诊断合同。安全策略默认 strict，在调用 WASM 前用 `security_blocked_*` diagnostics 阻断 click 和危险 URL；HTML label 不做 security gating；loose 只放宽 click 的 security blocking，不放开危险 URL。发布门禁包含 docs support matrix sync，README、package 描述、release checklist 和关键生产事实不同步时直接失败。

## 边界

- 它不新增任何图表渲染能力，只说明当前能力。
- support analyzer 是轻量扫描器，不替代完整 parser；v1 只覆盖当前 support matrix 声明的 unsupported diagram family 和常见 flowchart syntax。HTML/Markdown 标签清洗、边 ID 丢弃和实体解码发生在 parser 层，不在 analyzer 报告范围。
- structured diagnostics 不替代 Rust parser 的完整错误定位；当前 parser 未输出结构化 offset/column 时，WASM parse error 的 range 保持 `null`。
- security policy v1 只做 source-level diagnostics，不执行 click callback、不渲染 HTML label、不实现 sanitizer/CSP/sandbox。
- consumer smoke 只承诺 browser SDK 最小路径；root ESM 可被 Node/SSR/构建工具解析，但不承诺 Node DOM 渲染。
- SVG string API 不代表 PNG、Canvas、Blob 或服务端渲染能力。

## 变更日志

- 2026-06-02：backfill 当前生产支持合同能力，覆盖 support matrix、README 和 package 描述同步。
- 2026-06-02：新增真实 packed consumer smoke release gate，覆盖 tarball 文件校验、消费者 typecheck、Node ESM import 和 Chrome/WASM 最小渲染。
- 2026-06-02：新增公开 SVG 输出 API，覆盖 `renderToSVGElement()`、`renderToSVGString()`、`RenderResult` 和 packed consumer typecheck。
- 2026-06-02：新增 support analyzer v1，覆盖 `detectUnsupportedFeatures()`、unsupported feature id 和 source range 输出。
- 2026-06-02：新增 structured diagnostics v1，覆盖 `XMermaidDiagnosticCode`、`SourceRange`、render preflight diagnostics、`XMermaidError.diagnostics` 和 live editor diagnostics 消费。
- 2026-06-02：新增 security policy v1，覆盖默认 strict、有限 loose、URL allowlist、`security_blocked_*` diagnostics 和 packed consumer typecheck。
- 2026-06-02：新增 production docs / release checklist，覆盖 README 生产用法、`docs/production-release-checklist.md` 和 `docs-support-matrix-sync` release gate。
- 2026-06-07：新增 visual flowchart AST contract，live editor visual graph model 改由 Rust/WASM flowchart AST 派生，保留当前支持的 shape、edge style、edge label、direction、min_length 和 subgraph 语义。
- 2026-06-07：新增 visual edit safety gate，visual rewrite 对 support analyzer 命中的 unsupported syntax fail-closed，并把 direction toolbar 拆成 preview-only layout override 与显式 source direction edit。
- 2026-06-07：新增 visual roundtrip contract tests，使用真实 `pkg/xmermaid_wasm.js` + WASM bytes 证明 supported visual edit 输出可重新 parse/render，blocked unsupported syntax 不产生 rewrite；runtime `validateVisualEditResult()` 同步补齐 render/layout validation gate。
- 2026-06-08：补齐 entity-code / FontAwesome label 的 support analyzer diagnostics 和 README docs-sync gate；它们仍按 unsupported syntax 暴露，不新增图标或实体渲染能力。
- 2026-06-08：补齐 edges to subgraph ids 的 support analyzer error diagnostics 和 README docs-sync gate；当前只承诺 partial subgraph parse，不承诺 Mermaid compound edge 语义。
- 2026-06-08：补齐 quoted label 的 support analyzer diagnostics 和 README docs-sync gate；当前 parser 会保留引号字面量，不承诺 Mermaid quoted label 语义。
- 2026-06-08：补齐 hyphenated node ids 的 support analyzer error diagnostics 和 README docs-sync gate；当前 parser 会把 `my-node` 拆成错误节点，不承诺该 id 语义。
- 2026-07-29：`sequenceDiagram` 新增原生 timeline 路径，支持 activation/deactivation（含消息 `+` / `-`）、单行 note 和嵌套 control block；support analyzer 继续 fail-closed `create` / `destroy`、`box`、link 等未实现语法。
- 2026-07-29：以 live browser 文档复现为输入，补齐 bare `autonumber`、已校验的 `rect rgb(red, green, blue)` frame 与虚线 `--x` 交叉终止；advanced autonumber 或 rect 形式仍 fail-closed。
- 2026-09-21：AI 高频语法从阻断改为支持——HTML/Markdown 标签由 parser 清洗为纯文本与换行，边 ID 解析后丢弃，引号内联边标签保留空格，flowchart 样式与 classDef 的常见外观属性校验后接受并忽略，class diagram 新增 classDef/class 赋值着色（cssClass/click 为无操作）；security policy 移除 HTML label gating，strict 只阻断 click 与危险 URL，`security_blocked_html` 保留为预留 diagnostic code。
- 2026-09-27：AI 高频语法的剩余阻断项修复——修复 linkStyle 索引正则的模板字面量转义 bug（`\d` 塌缩成字母 `d`，此前所有 linkStyle 都被误判为不安全并阻断整图）与 `stroke-width`/`stroke-dasharray` 的 `px?` 误匹配（拒绝无单位数值与虚线数组）；sequenceDiagram 补齐 Mermaid 全部箭头（`->` `-->` `-x` 双向 `<<->>`/`<<-->>`，无头消息经新增 `None` 端点渲染为空头线段）；classDiagram 支持 `direction` 并接入布局，`note` 接受并跳过；quadrantChart 接受点间连线；mindmap 支持 `::icon(...)` 与标签同行。新增 `tests/ai-emitted-real-wasm.test.ts` 以真实 WASM 覆盖这些路径。
- 2026-10-25：`<br/>` 标签换行全图族闭环（docs/br-label-fix-plan.md 批 2/3/4）——swimlanes、gantt、pie、quadrant、sankey、xychart、block、packet、kanban、radar、event-modeling、treemap、venn、ishikawa、wardley、cynefin 十六族的标签全部接入 `sanitize_label_text`；渲染器新增 `appendLabelLines` 把换行拆成 tspan 真实多行（cynefin 条目同时按最长行测宽、按行数增高），gantt/swimlanes/event-modeling 布局的 `label_lines` 按换行切分。支持矩阵新增跨族能力 `labels.htmlSanitized`（30 族各带真实渲染样例，宣称=行为）。扫描门禁 `LITERAL_MARKUP_CEILING` 16→0、`RENDERS_FLOOR` 219→235；新增 `tests/parser_label_line_breaks_test.rs`（16）与 `tests/br-line-breaks-render.test.ts`（16）。
- 2026-10-26：自查修复——cynefin 条目间距改为按真实行高推进（修复 confusion 域多行条目 8.5px 重叠及单行既有 2px 重叠）；quadrant 标签非空校验移到清洗之后（`<br/>` 纯标签 label 不再渲染成无文字孤点）；venn 裸名 id 取清洗后首行（`union` 引用与可见名一致）；gantt `title` 经 `pie_title` 槽位真正渲染（布局本就预留标题带，此前从不绘制，矩阵新增 `gantt.title` 条目）；`appendLabelLines` 拆行时剥离父级 `dy`；br 测试新增几何门禁（cynefin 条目不重叠、全部 tspan 落在 viewBox 内）。
- 2026-10-26（二）：便签闭环——classDiagram 的 `note for X "t"` / `note left of X` / `note right of X` / 浮动 `note "t"` 不再接受后静默丢弃，解析为 `ClassAst::notes`（目标类事后校验、未知目标报错、文本经 sanitize 支持 `<br>` 换行），布局降级为便签盒节点并以虚线连到目标类（浮动便签挂到首个类；left/right 摆放提示解析但不生效，静态布局自动摆放）；sequenceDiagram 便签的 `wrap_text` 修复为尊重显式换行（此前 `\n` 被折进同一行，断行在 SVG 中不可见），宽度折行仍逐段生效。扫描语料 +2 探针（class-note 转 renders、新增 br-sequence-note），267 探针：renders 236 / silent-drop **0**（归零）/ throws 20；矩阵 `class.notes` 转支持、`sequence.advanced` 收窄为仅 invalid rect colors；README 双语同步。
- 2026-10-26（三）：ZenUML 控制块与 sequence 化——zenuml 从 flowchart 降级切换到 sequence 降级（本就是 sequence 方言，call 实线 / return 虚线语义在生命线上保留）；`if` / `else` / `else if` / `loop` / `for` / `foreach` / `while` 控制块解析为 sequence 事件流（`if` 为 alt 帧、`} else {` 单行连写是同一帧内的 Else 分隔而非关帧、循环类为带关键字标签的 loop 帧、嵌套按深度跟踪、花括号不平衡 fail-closed）；TS 门禁收窄为仅拦 create/destroy、sequence 式块关键字与多箭头形态（花括号改由 parser 兜底报错）。语料 zenuml-if-block 翻转为 renders 并新增 if/else/loop 探针：268 探针 renders 238 / throws 19；矩阵新增 `zenuml.blocks`；README 双语同步；新增 `tests/zenuml_control_blocks_test.rs`（6 用例，其中嵌套/分隔符语义用例在合入前拦下 if 误映射为 loop 帧的实现 bug）。
- 2026-11-03：阶段 1 小功能批——zenuml `create`/`destroy`（复用 sequence 生命周期事件，destroy 未声明参与者 fail-closed）与 sequence 风格 `->>`/`-->>` 箭头（作为 call/return 别名，ZenUML 同步调用本就带箭头故渲染不变）；sankey `config:` 块与 `---` YAML 围栏接受、`showValues` 在连线中点画数值、未知键以 warning 忽略（新 diagnostic `sankey.config-ignored`，围栏在任意配置态下均正确闭合）；wardley `evolve X 0.85 [Label]` 以虚线进化箭头渲染（目标 [0,1] 校验、组件存在性校验、可见度不变）；kanban `@{ assigned }`/`@{ priority }` 合成卡片副文本（卡片按真实高度推进防重叠，cynefin 同规则），未知键以 warning 忽略（新 diagnostic `kanban.metadata-ignored`）。`labels.htmlSanitized` 从 cloneEntry 运行时注入改为每个非 planned 条目显式声明（矩阵字面量=发布契约）。扫描语料 268→275（renders 245 / throws 19 / silent-drop 0 / literal-markup 0）；矩阵新增 `zenuml.lifecycle`、`sankey.config`、`wardley.evolution`、`kanban.metadata`。
- 2026-11-12：阶段 2 `block-beta` 嵌套——具名 `block:id[:span]` / `block:id["Label"][:span]` 与匿名 `block ... end` 复合块解析为递归 AST（`Block.children` / `Block.columns`，叶子保持原 JSON 形状）；布局改为递归网格：父网格保持固定 cell 宽，复合块占一格并按自身 `columns` 在容器内均分宽度，行高按子树测量并预留标题带，渲染为带标签的容器框（子节点绘制在容器框与边之上）；关系可指向任意嵌套层级的叶子或容器 id，重复 id / 未闭合 / 空容器 / 行超出声明列数一律 fail-closed。`columns` 缺省时由最宽行推导（此前多 cell 首行直接报错）。扫描语料 274→275（嵌套探针 throws→renders、新增带标签跨度探针），renders 249 / throws 15 / silent-drop 0 / literal-markup 0；矩阵新增 `block.nested`；README 双语同步；新增 parser `block_nesting_test.rs`（11）、layout `block_nesting_layout_test.rs`（7）、`tests/block-nesting-render.test.ts`（3）与 real-WASM 嵌套断言。
- 2026-11-12（二）：阶段 3b 设计债——`appendLabelLines` 与 `setTextLines` 合并为显式参数化 painter `paintLabelLines(text, label, anchor, fontSize, vertical)`：锚点、字号全部显式传入，删除"先设属性再调用"的读属性反契约；30 个调用点改为显式 anchor 并删除冗余的 x/y/font-size 属性写入。顺带修复被该反契约掩盖的真实缺陷：kanban 卡片副文本从未设置 y 锚点，旧 painter 单行分支静默落回 y=0（副文本被画在 viewBox 之外、不可见），现按卡片下半区居中并新增几何断言。等价性验证：275 条扫描语料在重构前后各渲染一次并做归一化 DOM 对比，差异仅剩"多行 text 元素补上显式 y 锚点"（无视觉变化）与副文本 y 的修复本身。
- 2026-11-12（三）：gantt section 标签清洗补漏——布局把 `section` 与任务标签拼成同一可见文本（`section · label`），但 parser 的 gantt `section` 分支是唯一未走 `sanitize_label_text` 的 gantt 标签入口，`<br/>`/标签会以字面量漏进渲染文本（扫描语料的 br-gantt 只覆盖任务名，故此前未暴露）；现 section 与 title/task 同管线清洗，br-gantt 探针扩展到 section 标签，渲染层用例同步覆盖（存在性泄漏 → 真实换行）。语料 275、门禁 249 renders / 15 throws 不变；这是 3c Label newtype 立项的实测依据。
- 2026-11-12（四）：阶段 3c 设计债——`Label(String)` newtype 封死"未清洗文本进 AST"的 bug 类：`serde(transparent)`（real-WASM JSON 形状不变），唯一构造函数 `Label::sanitize`；已有标签合成走 `Label::join`（只接受 Label，避免二次清洗破坏 `&lt;b&gt;`→字面 `<b>` 的实体解码结果）。AST/layout 的 label、title、text、section、period、description、effect、display_label、subtitle、events、坐标轴标题/标签等字段全部改为 Label，parser 的 `sanitize_label_text` 调用点收敛为 `Label::sanitize`，layout 侧 gantt `section · label`、C4 `label\ndescription`、journey `score/5`、timeline `period\nevents`、kanban ticket 后缀改用 `Label::join` 组装。迁移顺带补掉约定遗漏的入口：sequence participant/control/box 标签、wardley 组件名、class/ER 基数文本、display 用 id fallback 现在都过清洗；ER 关系创建的实体名此前被清洗两次，修正为一次。等价性审计：275 条语料在 f81ef57 与 3c 下各渲染一次做归一化 DOM 对比，仅 `sec-zenuml-declaration-html` 一条变化（participant 标签 `<script>alert(1)</script>` 由字面文本变为 `alert(1)`，即本次要封的类）；其余逐字节一致。Rust workspace 477 测试、real-WASM 698、tsc、verify:release 7/7；扫描语料 275 / 门禁 249 renders、15 throws 不变。
- 2026-12-02：阶段 4 architecture 余项——`align row|column <ids...>` 解析进 `ArchitectureAst.alignments`（成员可后置声明，最终校验必须指向已声明的 service/junction/group；空成员列表按上游语法保留）；因布局仍委托 flowchart 引擎、无法强制行列分组，TS 门禁改为 warning（新 diagnostic `architecture.align-ignored`）而非整图报错，矩阵 `architecture.align` 明示「记录但不强制」；`junction <id> in <group>` 支持组内连接点（父组必须已声明且确实是 group，否则 fail-closed），布局把组内 junction 一并纳入 subgraph 容器。扫描语料 275→276（align 探针 throws→renders、新增组内 junction 探针），renders 251 / throws 14；README 双语与矩阵同步；新增 `crates/xmermaid-parser/tests/architecture_align_test.rs`（8 用例）与 real-WASM 组内 junction/align 断言。图标字形与嵌套 group 仍为文档化拒绝。
- 2026-12-08：architecture 图标/嵌套分组与 block 行内复合块——语法以 Mermaid 自带解析器（`@mermaid-js/parser` 1.2.0 的 architecture langium 文法、11.16 的 block jison 文法）逐项探针核对为准。(1) architecture parser 对齐文法：`service id (icon | "icon text")? [title]? (in <group>)?`（图标、图标文本、标题、分组全部可选，此前要求必须有图标或图标文本）、`group id (icon)? [title]? (in <parent>)?`（父组先声明）、id 允许 `--`（`[\w]([-\w]*\w)?`）；关系改为从左端按 token 读取（`id ({group})? :port (<)? (-- | -[title]-) (>)? port: id ({group})?`，token 之间可空白、`--` 两横必须相连），新增边标题 `-[title]->`、`{group}` 修饰符与 `<--`；`title <text>` 记入 `ArchitectureAst.title`（元数据，不绘制），`accTitle:` / `accDescr:` 走共享无障碍通道（此前 TS 门禁把它们误报为不支持）。(2) 布局：图标是 layout 拥有的几何——28px 图标瓦片（`LayoutIcon`，glyph / text 两种 kind，文本超宽由 `Label::shortened` 在 Rust 侧截断加省略号），无标题服务节点高 48、单行标题 72，caption 在瓦片与节点下边之间垂直居中；分组经 flowchart subgraph 容器嵌套（父框在外、子框在内，全部落在 viewBox 内），空分组降级为虚线节点以保持可连边，分组框标题栏带 16px 图标；容器尺寸改为按框计算，修复嵌套每层底边溢出 viewBox 10px 的既有缺陷。边标题降为 flowchart 边标签；`{group}` 端点由渲染器沿连线推到分组边框（`LayoutEdge.source_group` / `target_group`）。(3) 渲染器：图标瓦片（五种内置图标映射 Font Awesome 4 字形，其余画 `?`，与 Mermaid 一致）；顺带修复三处 Font Awesome 标签既有缺陷（176/214 个未声明尺寸的图标用了 16 单位的 viewBox、多行标签把 `fa:fa-` 字面量画了出来、137 个别名被当作未知图标）；修复「起点标记画在终点」的既有缺陷（`computeExplicitEdgePath` 不返回 `pathStart` / `startAngle`，ER 左端基数与 architecture `<--` 都被画到了右端）。(4) block：按词读取，复合块可在行内开合（`block:g A B end`、`A block:g B end C`、`end B`、`end end`、行内嵌套），关系可与后续单元同行，`columns auto` 等同缺省；行模型保持「一个源行一行」（Mermaid 自身忽略换行、仅在 `columns` 处换行，README 明示这一差异）；TS 门禁改为按词校验并跟踪复合块深度，游离的 `end`、未闭合的复合块、迟到或重复的 `columns` 都在 WASM 前报出。(5) block 嵌套宽度模型（真实浏览器目视检查发现，既有缺陷）：复合块内的嵌套格子此前没有最小宽度，三个单元挤进一列时每个只有 22px，嵌套的复合块还会把子块画到父框之外并压住兄弟节点（多行写法同样如此，行内语法只是让它更容易出现）。现改为：嵌套格子最小 44px（两个正好填满一个默认格），复合块按其嵌套网格所需占宽，所在网格的每个格子同步变宽（`grid_cell_width`）；一列里放两个单元的既有外观不变。扫描语料 276→294（architecture +9、Font Awesome +4、block +5），renders 269 / throws 14 / silent-drop 0 / literal-markup 0；矩阵 architecture 条目改写（新增 `acc.accessibility`，`architecture.advanced` 收窄为配置、五种之外的图标包、端口方向）、block 条目改写；README 双语同步；新增 `crates/xmermaid-parser/tests/architecture_icons_groups_test.rs`（26）、`crates/xmermaid-layout/tests/architecture_icon_layout_test.rs`（18）、`tests/icon-render.test.ts`（17）、`tests/edge-end-markers.test.ts`（2）、`tests/block-inline.test.ts`（3），`architecture-real-wasm.test.ts` 扩到 16，`block_nesting_test.rs` / `block_nesting_layout_test.rs` 各 +6 / +3。真实 Chrome 目视检查：图标瓦片、嵌套分组、`<--` / `<-->` 箭头落点、`{group}` 端点接分组边框、ER 两端基数、Font Awesome 别名与多行图标标签、行内与嵌套复合块均与预期一致。已知未修的既有限制：不属于某分组的节点可能落进该分组包围盒的范围（与分组边框相叠），区块图长距离关系是从中心到中心的直线、会穿过中间单元并被其填充遮住。明确未做并如实记入 README：`align` 强制对齐（委托的 flowchart 布局无法施加行列约束，维持 warning）、按端口字母强制连线附着面、五种内置之外的图标包。
- 2026-12-17：线上 32 图表族、90 个复杂度用例的真实浏览器审计发现两处渲染缺陷并修复。flowchart 边标签中的 `fa:fa-*` 图标此前作为字面文本显示在边线上方，且节点 `<title>` 也泄漏图标 token；渲染器现把已知图标解析为共享边字号的矢量字形，计算含图标与间距的标签背景宽度，多行标签逐行对齐，未知图标降级为普通文本，节点与边标题均不暴露语法 token。ER 关系标签的语法外层引号（如 `"submits"`）此前被原样绘制，属性注释也会被 layout 重新加引号；parser 现去除关系标签的语法定界引号，layout 不再给属性注释补引号，真实浏览器显示 `submits`、`billed by`、`itemizes` 与 `quantity ordered units`。新增 Font Awesome 边标签、ER 引号解析、layout 展示与 real-WASM 回归用例。
