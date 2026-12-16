# xmermaid

[English](README.md) | [简体中文](README.zh-CN.md)

[![npm 版本](https://img.shields.io/npm/v/%40evangwt%2Fxmermaid?label=npm&logo=npm)](https://www.npmjs.com/package/@evangwt/xmermaid)
[![npm 下载量](https://img.shields.io/npm/dm/%40evangwt%2Fxmermaid?label=downloads&logo=npm)](https://www.npmjs.com/package/@evangwt/xmermaid)
[![发布状态](https://img.shields.io/github/actions/workflow/status/evangwt/xmermaid/publish-npm.yml?label=release&logo=github)](https://github.com/evangwt/xmermaid/actions/workflows/publish-npm.yml)
[![许可证：MIT](https://img.shields.io/badge/license-MIT-0b7a53.svg)](LICENSE)
[![在线编辑器](https://img.shields.io/badge/try-live%20editor-0b7a53?logo=githubpages)](https://evangwt.github.io/xmermaid-live/)

**AI 负责写 Mermaid,xmermaid 负责渲染 —— 无需人工清洗。** AI 输出里最常见的 `<br>` 标签、Markdown 字符串、边 ID、装饰性样式,在这里被清洗后直接画出;真正渲染不了的,在任何渲染发生**之前**返回结构化诊断,带源码位置,可以直接粘回提示词。

![xmermaid 将 AI 生成的杂乱 Mermaid 源码渲染为干净的 SVG 图表](https://raw.githubusercontent.com/evangwt/xmermaid/main/docs/assets/hero-ai-flowchart.png)

<p>
  <a href="https://evangwt.github.io/xmermaid-live/"><strong>在线体验</strong></a>
  &nbsp;|&nbsp;
  <a href="https://www.npmjs.com/package/@evangwt/xmermaid"><strong>npm 包页面</strong></a>
</p>

## 它闭合的循环

1. 模型输出一张图表。
2. `analyzeSupport()` 在 WASM 运行前回答:能不能渲染、哪段语法不能。
3. 能渲染的直接画出;不能的以稳定错误码加 `行:列` 范围返回。
4. 把诊断粘进下一条提示词 —— 图修好了,不用猜。

## AI 写什么,你得到什么

| 模型写出 | xmermaid 处理 |
| --- | --- |
| `A["line one<br/>line two"]` | 双行标签,真实换行 —— 适用于全部图族:从 flowchart 节点到 gantt 任务名、pie 扇区、kanban 卡片、地图标题 |
| `B["\`**bold** plan\`"]` | Markdown 字符串 → 纯文本 |
| `C e1@--> D` | 边正常渲染,ID 丢弃 |
| `E -- "quoted label" --> F` | 引号按文本保留 |
| `classDef ok fill:#0b7a53,font-size:15px` | 颜色生效;`font-size` 接受 |
| `click A callback` | 警告:静态输出中无效果 |

## 为什么选择 xmermaid?

- **AI 语法宽容。** 看似危险的标签与样式被清洗后渲染 —— 绝不是一块空白画布加一个抛出的异常。
- **Rust,跑在浏览器里。** 解析、布局、渲染编译进单个 WebAssembly 模块,整个 SDK 打包约 1 MB。无服务、无上传、无主线程 JS 图渲染栈。
- **诚实是构造出来的。** 覆盖 Mermaid 11.16.0 目录(30 个图表族)的机器可读支持矩阵可以从代码查询 —— 边界是数据,不是文档。

## 对比 mermaid.js

| | mermaid.js | xmermaid |
| --- | --- | --- |
| 引擎 | 纯 JavaScript，主线程 | Rust → WebAssembly，TypeScript SVG 渲染器 |
| 标签中的 HTML | 默认按活跃标记渲染 | 永不信任 HTML —— 纯文本 + `<br>` 换行 |
| 支持边界 | 渲染时靠失败发现 | `analyzeSupport()` 渲染前给答案 |
| 失败方式 | 抛出错误 | 结构化诊断，稳定错误码 |
| 不受信任输入 | 安全模式需手动开启 | 严格即默认；WASM 运行前拦截 |

mermaid.js 覆盖的语法更多;xmermaid 覆盖一个有文档的子集 —— 并准确告诉你边界在哪条线上。

## 快速开始

```bash
npm install @evangwt/xmermaid
```

```ts
import { XMermaid, analyzeSupport } from '@evangwt/xmermaid';

const source = 'flowchart TD\n  A[Start] --> B{OK?} -->|yes| C[End]';
console.log(analyzeSupport(source).status); // 'partial'

const renderer = new XMermaid({ container: document.getElementById('diagram')! });
await renderer.render(source);
```

面向浏览器的 SDK：ESM 包可被 Node/SSR 工具解析，DOM 渲染需要浏览器环境。

## AI 写什么,就渲染什么

```mermaid
flowchart TD
  A["AI-generated<br>Mermaid source"]
  B["`**sanitized** to plain text`"]
  C{"genuinely unsupported?"}
  D[["✓ clean SVG, in-page"]]
  E[/"actionable diagnostics"/]
  A -- "renders" --> B
  B e1@--> C
  C -- "no" --> D
  C -- "yes" --> E
  classDef ok fill:#0b7a53,font-size:15px
  class D,E ok
```

每种"危险写法"的际遇：

- **HTML 标签** —— 剥除为纯文本，`<br>` 变成真实换行；永不被信任为 HTML。
- **Markdown 字符串标签** —— 清洗为纯文本。
- **带引号的边标签** —— 保留空格。
- **边 ID** —— 解析并丢弃。
- **装饰性 `classDef` / `style`** —— 校验后解析后忽略；不安全取值快速失败。

## 渲染前先知道结果

```ts
const report = analyzeSupport(source);
// { diagramType, status: 'supported' | 'partial' | 'planned' | 'unsupported',
//   message, unsupportedFeatures: [{ id, range, message, severity }] }
```

把 `unsupportedFeatures` 回传给写出这张图的模型，或在 WASM 运行前就展示占位提示。`getSupportMatrix()` 以编程方式暴露完整契约：每个图表族、逐特性语法说明。

## 内嵌在线编辑器

```ts
import { XMermaidLiveEditor } from '@evangwt/xmermaid/editor';

const editor = new XMermaidLiveEditor({
  root: document.getElementById('editor')!,
  initialText: '```mermaid\nflowchart TD\n  A --> B\n```',
});

await editor.mount();
```

从整篇文档提取全部图表（围栏或裸图表）、AST 校验的可视化编辑、分享 hash、SVG 导出。

## SVG API

```ts
const result = await renderer.renderToSVGElement(source);
document.body.appendChild(result.svg); // { diagramType, diagnostics, dimensions, svg }

const svgText = await renderer.renderToSVGString(source);
```

`XMermaid.run()` 扫描页面渲染所有 `.mermaid` 元素，并把结构化错误数据写入失败的元素。`dimensions` 从渲染出的 SVG 的 width/height 读回：viewBox 是最终可见范围的准绳，包括渲染器为边标签与自环扩出的区域。

## 图表主题

```ts
import { DARK_THEME, type RenderTheme } from '@evangwt/xmermaid';

const theme: Partial<RenderTheme> = {
  ...DARK_THEME,
  colors: { ...DARK_THEME.colors, nodeStroke: '#67e8f9' },
  curveStyle: 'step',
};

await renderer.renderToSVGElement(source, { theme });
```

`LIGHT_THEME` / `DARK_THEME` 预设与 `DEFAULT_THEME` 兼容默认值并存。

源码中的 `%%{init: {'theme': 'dark'}}%%` 指令优先于程序传入主题，与 Mermaid 优先级一致（`default`、`dark`、`neutral`、`light`、`forest`、`base`、`minimal`）。

## 当前支持范围

32 个图表族可原生渲染，属于部分 Mermaid 兼容。以 Mermaid 11.16.0 为公开语法基准，原生目录另含用例图。

| 图表族 | 状态 |
| --- | --- |
| `flowchart` / `graph` | **核心。** 原生覆盖最深 —— 见下 |
| `user-journey`、`gantt`、`pie` | 支持核心语法，限制见下 |
| Kanban `@{ }` 元数据 | `ticket` 上卡片，`assigned`/`priority` 作副文本，未知键警告后忽略 |
| `sequenceDiagram`、`classDiagram`、`stateDiagram`、`erDiagram` | 部分支持 —— 各族核心语法深度覆盖 |
| `mindmap`、`timeline`、`gitgraph`、`requirementDiagram`、`quadrantChart`、`zenuml`、`sankey`、`xychart-beta`、`block` / `block-beta`、`packet`、`venn-beta`、`kanban`、`architecture-beta`、`C4*`、`radar-beta`、`treemap`、`swimlane`、`ishikawa`、`event-modeling`、`wardley`、`cynefin`、`treeview`、`usecase` | 部分支持 —— 核心结构原生渲染；高级样式暂不支持 |

`gitGraph` 仍为部分支持：提交沿分支按声明顺序排列，支持 `LR:`、`TB:`、`BT:`。开启 `parallelCommits: true` 会提示，仍按时间轴渲染。

**象限图（部分支持）：** 开头的 `config.quadrantChart.chartWidth` 和 `chartHeight` 可设图幅尺寸（256–2048 的整数）。`config.themeVariables` 下支持四个 `quadrantNTextFill`，仅用不透明十六进制颜色或基本色名设置各自象限标题，不影响轴、点和其他象限。其他主题项不支持。过长的水平轴文字可折行，不改变点位。

**Railroad EBNF（部分支持）：** 引号终结符、规则引用、串联、分岔及分号分隔的多个规则。引用不展开、不执行。支持括号分组与嵌套。元素或整组的后缀 `?`、`+`、`*` 绘制旁路与回环。支持 ISO 方括号可选组与花括号零次或多次组，可和圆括号嵌套。暂不支持排除、特殊序列、ABNF、PEG 与构造器记法。

**Packet（部分支持）：** 支持单个位、正向范围、位宽、标题，以及 `config.packet` 下的位序、位号和每行位数（整数 1–128）。主题只支持 `config.themeVariables.packet.startByteColor`（不透明十六进制色值或基本色名，为保证可读性可能调整明度）；其他样式暂不支持。未配置时保留原来的无位号显示。

`accTitle` / `accDescr` 提供可访问元数据。识别 front matter 不代表支持任意配置键或自定义 CSS。不支持的图表族在 WASM 渲染前被拦截。

**流程图（核心）：**

- 全部四个方向；`&` 组合；管道与内联边标签；延长边
- 完整核心形状集，外加持 `A@{ shape: stadium, label: "..." }` 扩展形状
- **子图容器**渲染为带标签的容器框，边可连接容器 ID
- 安全的 `classDef <名称>` / `class` / `style` / `linkStyle`：仅限**安全颜色值**与数值 `stroke-width` / `stroke-dasharray`；定义可包含 `fill`、`stroke`、`color`（安全颜色值），外观属性校验后解析后忽略
- 实体编码标签解码（`#9829;`）；FontAwesome 4 标签以 SVG 图标嵌入
- 快速失败的边界：无效方向、不安全的样式取值、子图内 `direction`（解析但忽略）、`click`（静态输出无效果）；包含 class 声明的源码在可视化编辑中保持只读

**时序 · 类 · 状态 · ER：**

- `sequenceDiagram` —— 全部 Mermaid 箭头（`->>` `-->>` `->` `-->` `-x` `--x` `-)` `--)` 与双向 `<<->>` / `<->`）、参与者、create/destroy、box 分组、autonumber、激活、备注（含多行）、着色框、嵌套控制块
- `classDiagram` —— 完整关系语法、成员块、namespace、`direction`、`classDef` / `cssClass` 样式、以虚线连接便签盒渲染的 note；`click` 降级为警告
- `stateDiagram` —— choice/fork/join 伪状态、备注、复合状态（扁平化并警告）
- `zenuml` —— 调用、返回、participant/actor 声明、`create`/`destroy` 生命周期、sequence 风格 `->>` / `-->>` 箭头，以及以 sequence 风格帧渲染的 `if` / `else` / `loop` / `for` / `while` 控制块
- `wardley` —— 锚点、组件、依赖、地图标题，以及以虚线进化箭头渲染的 `evolve` 指令；`wardley-beta` 遵循 Mermaid 的 `[可见度, 演化度]` 顺序并支持普通行尾 `%%` 注释，原生 `wardley` 保留 `[演化度, 可见度]`。
- `erDiagram`：鸦脚基数、无引号 ID 可用的文档英文基数、顶层 TB/BT/LR/RL，以及带 PK/FK/UK 的实体属性。

**甘特 · 饼图 · 旅程：** 甘特图支持显式日期或任务依赖、时长、里程碑、工作日排除及日期轴。完整输入日期可按声明顺序使用 YYYY、MM、DD，支持短横线、斜杠、点号或紧凑写法；排除日期也可写成 ISO YYYY-MM-DD。只在启用 `excludes weekends` 时，`weekend friday` 排除周五和周六；`weekend saturday` 与默认设置相同，排除周六和周日。Unix `X` / `x` 时间轴保留毫秒级 UTC 刻度，任务名称不改变条形时长。只写时长时从前一任务实际完成后起算，第一项需要显式起点。`until` 以所引用任务中最早的开始时间为结束锚点。无效公历日期和缺失、歧义或成环的任务依赖会报错，不生成猜测的时间。同日 `HH:mm` 使用不带日历日期和时区的钟表时间；带时长的钟表里程碑画在区间中点，后续任务从实际结束接续。竖标记 `vert` 在开始时刻画线，不占任务行，标题带对应时间。暂不支持跨午夜的纯钟表时间和自定义刻度间隔。饼图支持扇区、标题和 `showData`；旅程支持分区、评分、任务和参与者。

**树状图 · 思维导图：** 同级子树保持源文件顺序，每棵子树各占一个分区。

**区块图：** `block` 按 `columns N` 排列单元、`space` 与复合块，源文件换行不强制换行。跨度在当前行放不下时整体移至下一行，超过 N 则拒绝；不指定 N 时水平延展。`block-beta` 保留原有的逐行布局。具名或匿名复合块可单独指定列数；连接（`--`、`-->`）可指向嵌套单元。相邻且轴向对齐的同级单元之间的两条普通箭头分道显示。标准区块图支持带引号标签的圆角矩形、胶囊、子程序、圆柱、圆、双圆、菱形及六边形，标准 `block` 支持 `A -- "标签" --> B`，其他边标签写法、特殊形状和类样式不在此范围。

**用例图 · 位域图 · C4：** 用例图支持参与者、用例、平级系统边界及可校验关系。位域图保持位宽，放不下的标签改用带编号和起止位的图内说明。C4 的关系标签发生重叠且有安全位置时，可沿自己的连线移动锚点，作者偏移和关系端点不变。

**架构图：** `architecture-beta` —— 服务可带可选图标（`cloud`、`database`、`disk`、`internet`、`server` 绘制字形，其他名称显示 `?`）、可选图标文本与可选标题；分组渲染为带框盒子，标题栏可带图标，并通过 `in <父分组>` 嵌套；连接点（含 `junction j in <分组>`）；关系 `--`、`-->`、`<--`、`<-->` 可带 `-[标题]` 标签，`{group}` 端点接到所在分组的边框；`title`、`accTitle`、`accDescr` 作为元数据保留。端口字母（`T|B|L|R`）会被解析，但连线接在布局路由到的位置；`align row|column` 提示会被解析并记录但不强制，并以非阻断 warning 说明。

这是部分 Mermaid 支持，不是完整的 Mermaid 兼容实现。子集在本文档中说明，并以快速失败方式强制执行。

## 诊断

- 可渲染但不支持的语法 → `unsupported_syntax` 警告
- 无效方向、未知图表族 → 错误级阻止；未知图表族报 `unsupported_diagram_type`
- WASM 失败 → 规范化为 `XMermaidError`，带结构化诊断（Rust 解析错误可能带 `range: null`）

## 安全策略

- 默认 `strict`：渲染前阻止 `click` 回调（`security_blocked_click`）与 `http:` / `https:` / `mailto:` 白名单外的 URL 协议（`security_blocked_url`）
- HTML 标签在任何安全级别下都不会被当作可信 HTML 渲染 —— 解析时即清洗为纯文本
- `sanitizeSvg: true` 遍历输出 SVG，移除 `script`、`foreignObject`、内联事件处理器、危险 `href`
- `loose` 仅解除 click 阻止；`javascript:` 与 `data:` 始终被阻止

## WASM 与打包

发布包含 JS bundle、TypeScript 声明与 `dist/xmermaid_wasm_bg.wasm`，默认从构建后的 JS 入口相邻路径解析。自定义资源基路径时，在第一次初始化 WASM 的那次渲染传入显式 URL：

```ts
await renderer.renderToSVGElement(source, {
  wasm: {
    wasmUrl: new URL('/assets/xmermaid_wasm_bg.wasm', window.location.href),
    fetch: window.fetch.bind(window),
  },
});
```

WASM 初始化进程全局：模块初始化后，后续渲染复用同一实例。请在第一次渲染前而非渲染之间修改 `wasmUrl` / `fetch`。

## 发布验证

- **消费者冒烟** —— 无头 Chrome（CI 中设 `CHROME_BIN`）安装打包 tarball、类型检查公共 API、导入 ESM/CJS、经默认的 bundle 相邻 WASM 资源解析完成渲染
- **在线编辑器工作流冒烟** —— 经 `@evangwt/xmermaid/editor`：多图表选择、可视化重命名、仅预览方向控制、源码方向编辑、不支持的可视化编辑阻止、分享 hash、SVG 导出就绪

维护者入口：[docs/production-release-checklist.md](docs/production-release-checklist.md)。

## 常见问题

- `Chrome executable not found` —— 安装 Chrome/Chromium 或设置 `CHROME_BIN`
- `unsupported_diagram_type` —— 图表族不在当前支持范围内
- `unsupported_syntax` —— 已识别但尚未实现的 Mermaid 语法
- `security_blocked_*` —— 严格策略在渲染前阻止了风险构造
- WASM 资源加载失败 —— 在构建后的 JS bundle 旁提供 `dist/xmermaid_wasm_bg.wasm`

## 许可证

MIT。完整文本见 [LICENSE](LICENSE)。
