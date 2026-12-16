# xmermaid

[English](README.md) | [Chinese](README.zh-CN.md)

[![npm version](https://img.shields.io/npm/v/%40evangwt%2Fxmermaid?label=npm&logo=npm)](https://www.npmjs.com/package/@evangwt/xmermaid)
[![npm downloads](https://img.shields.io/npm/dm/%40evangwt%2Fxmermaid?label=downloads&logo=npm)](https://www.npmjs.com/package/@evangwt/xmermaid)
[![Publish to npm](https://img.shields.io/github/actions/workflow/status/evangwt/xmermaid/publish-npm.yml?label=release&logo=github)](https://github.com/evangwt/xmermaid/actions/workflows/publish-npm.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-0b7a53.svg)](LICENSE)
[![Live editor](https://img.shields.io/badge/try-live%20editor-0b7a53?logo=githubpages)](https://evangwt.github.io/xmermaid-live/)

**Your AI writes Mermaid. xmermaid renders it — no cleanup pass required.** The syntax AI output is full of — `<br>` labels, Markdown strings, edge ids, cosmetic styles — gets sanitized and drawn in your browser. What genuinely cannot render comes back *before* any rendering, as a structured diagnostic with a source range you can paste straight back into the prompt.

![xmermaid rendering messy AI-written Mermaid source into a clean SVG diagram](https://raw.githubusercontent.com/evangwt/xmermaid/main/docs/assets/hero-ai-flowchart.png)

<p>
  <a href="https://evangwt.github.io/xmermaid-live/"><strong>Try the live editor</strong></a>
  &nbsp;|&nbsp;
  <a href="https://www.npmjs.com/package/@evangwt/xmermaid"><strong>View on npm</strong></a>
</p>

## The loop it closes

1. The model emits a diagram.
2. `analyzeSupport()` answers before WASM runs: it renders, and exactly which syntax doesn't.
3. What renders, draws. What doesn't returns structured diagnostics with stable codes and `line:column` ranges.
4. Paste the diagnostic into your next prompt — fixed diagram, zero guesswork.

## What AI writes vs. what you get

| The model writes | xmermaid does |
| --- | --- |
| `A["line one<br/>line two"]` | Two-line label with real breaks — in every diagram family, from flowchart nodes to gantt task names, pie slices, kanban cards, and map titles |
| `B["\`**bold** plan\`"]` | Markdown string → plain text |
| `C e1@--> D` | Edge renders, id dropped |
| `E -- "quoted label" --> F` | Quoting kept as text |
| `classDef ok fill:#0b7a53,font-size:15px` | Color applied; `font-size` accepted |
| `click A callback` | Warning: no-op in static SVG |

## Why xmermaid

- **AI-syntax tolerant.** Hazardous-looking labels and styles are sanitized and rendered — never a blank canvas with a thrown error.
- **Rust, in the browser.** Parse, layout, and render compile to one WebAssembly module; the whole SDK ships in a ~1 MB tarball. No server, no upload, no main-thread JS graph stack.
- **Honest by construction.** A machine-readable support matrix covers the Mermaid 11.16.0 catalog (30 families) and is queryable from code — the boundary is data, not documentation.

## xmermaid vs. mermaid.js

| | mermaid.js | xmermaid |
| --- | --- | --- |
| Engine | JavaScript on the main thread | Rust → WebAssembly, TypeScript SVG renderer |
| HTML in labels | Rendered as live markup by default | Never trusted HTML — plain text + `<br>` breaks |
| Support boundary | Discovered at render time, by failing | `analyzeSupport()` answers before you render |
| Failure mode | Thrown errors | Structured diagnostics with stable codes and ranges |
| Untrusted input | Safe mode is opt-in | Strict is the default; blocks before WASM runs |

mermaid.js covers more syntax. xmermaid covers a documented subset — and tells you exactly where the line is.

## Quick start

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

Browser SDK: the ESM bundle parses under Node/SSR tooling, but DOM rendering needs a browser.

## What your AI writes, rendered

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

## Know before you render

```ts
const report = analyzeSupport(source);
// { diagramType, status: 'supported' | 'partial' | 'planned' | 'unsupported',
//   message, unsupportedFeatures: [{ id, range, message, severity }] }
```

`unsupportedFeatures` carries a `range` per finding — show a placeholder, disable export, or feed the list back to the model that wrote the diagram. `getSupportMatrix()` exposes the full contract programmatically: every family, per-feature syntax notes.

## Embed the live editor

```ts
import { XMermaidLiveEditor } from '@evangwt/xmermaid/editor';

const editor = new XMermaidLiveEditor({
  root: document.getElementById('editor')!,
  initialText: '```mermaid\nflowchart TD\n  A --> B\n```',
});

await editor.mount();
```

Extracts every diagram from a whole document (fenced or bare), AST-backed visual editing, share hash, SVG export.

## SVG API

```ts
const result = await renderer.renderToSVGElement(source);
document.body.appendChild(result.svg); // { diagramType, diagnostics, dimensions, svg }

const svgText = await renderer.renderToSVGString(source);
```

`XMermaid.run()` scans a page and renders every `.mermaid` element, writing structured error data into the ones that fail. `dimensions` is read from the rendered SVG's width and height: the viewBox is the authoritative visible area and includes the room the renderer adds for edge labels and loops.

## Themes

```ts
import { DARK_THEME, type RenderTheme } from '@evangwt/xmermaid';

const theme: Partial<RenderTheme> = {
  ...DARK_THEME,
  colors: { ...DARK_THEME.colors, nodeStroke: '#67e8f9' },
  curveStyle: 'step',
};

await renderer.renderToSVGElement(source, { theme });
```

`LIGHT_THEME` / `DARK_THEME` presets ship beside the `DEFAULT_THEME` compatibility default.

A `%%{init: {'theme': 'dark'}}%%` directive in the source overrides the programmatic theme, matching Mermaid precedence (`default`, `dark`, `neutral`, `light`, `forest`, `base`, `minimal`).

## What renders today

32 native diagram families with partial Mermaid compatibility. The published syntax reference is Mermaid 11.16.0; the native catalog also includes usecase.

| Family | Status |
| --- | --- |
| `flowchart` / `graph` | **The core.** Deep native coverage — below |
| `user-journey`, `gantt`, `pie` | Core syntax supported; see the limits below |
| Kanban `@{ }` metadata | `ticket` on the card, `assigned`/`priority` as a subtitle, unknown keys ignored with a warning |
| `sequenceDiagram`, `classDiagram`, `stateDiagram`, `erDiagram` | Partial — deep coverage of each core grammar |
| `mindmap`, `timeline`, `gitgraph`, `requirementDiagram`, `quadrantChart`, `zenuml`, `sankey`, `xychart-beta`, `block` / `block-beta`, `packet`, `venn-beta`, `kanban`, `architecture-beta`, `C4*`, `radar-beta`, `treemap`, `swimlane`, `ishikawa`, `event-modeling`, `wardley`, `cynefin`, `treeview`, `usecase` | Partial — core structure renders; advanced styling does not |

**Quadrant Chart (partial):** leading `config.quadrantChart.chartWidth` and `chartHeight` set chart dimensions (integer 256–2048). Under `config.themeVariables`, the four `quadrantNTextFill` keys accept opaque hex or basic color names and apply only to the corresponding quadrant heading. Other theme variables are not supported. Long horizontal axis headings can wrap without moving points.

**Railroad EBNF (partial):** quoted terminals, rule references, concatenation, alternatives, and multiple semicolon-delimited rules. References remain visual references, not expanded or executed. Parenthesized choices and sequences can nest. Postfix `?`, `+` and `*` on a term or whole group have explicit bypass and return tracks. ISO `[ … ]` and `{ … }` give optional and zero-or-more groups, including mixed parenthesized nesting. Exceptions, special sequences, ABNF, PEG, and constructor notation are not supported yet.

**Packet (partial):** single bits, forward ranges and widths, title, and `config.packet` bit numbering, orientation, and integer bits per row (1–128). The only theme variable is `config.themeVariables.packet.startByteColor` (opaque hex or a basic color name; adjusted when needed for readability). Other styles remain unsupported. Input with no Packet config retains the prior unnumbered presentation.

`accTitle` / `accDescr` provide accessibility metadata. Front matter does not imply that arbitrary configuration keys or custom CSS are supported. Unsupported families are rejected before WASM renders.

**Flowcharts (the core):**

- All four directions; `&`-chaining; pipe and inline edge labels; extended edges
- Full core shape set, plus `A@{ shape: stadium, label: "..." }` expanded shapes
- **Subgraph containers** render as labeled boxes; edges can target container ids
- Safe `classDef <name>` / `class` / `style` / `linkStyle` with **safe color values** and numeric `stroke-width` / `stroke-dasharray`; cosmetic properties are accepted-and-ignored
- Decoded entity-code labels (`#9829;`); FontAwesome 4 labels embed as SVG icons
- Fail-closed limits: invalid directions, unsafe style values, subgraph `direction` (parsed, ignored), `click` (no-op in static output). **Visual editing is read-only** for class-styled sources

**Sequence · class · state · ER:**

- `gitGraph` (partial) — chronological commits on branch lanes in `LR:`, `TB:`, or `BT:`; `parallelCommits: true` warns and does not override the time axis.
- `sequenceDiagram` — every Mermaid arrow (`->>` `-->>` `->` `-->` `-x` `--x` `-)` `--)` and bidirectional `<<->>` / `<->`), participants, create/destroy, boxes, autonumber, activation, notes (multi-line included), colored frames, nested control blocks
- `classDiagram` — full relation grammar, member blocks, namespaces, `direction`, `classDef` / `cssClass` styles, notes rendered as dashed-linked boxes; `click` downgraded to a warning
- `stateDiagram` — choice/fork/join pseudostates, notes, composite states (flattened, warned)
- `zenuml` — calls, returns, participant/actor declarations, `create`/`destroy` lifecycle, sequence-style `->>` / `-->>` arrows, and `if` / `else` / `loop` / `for` / `while` control blocks rendered as sequence-style frames
- `wardley` — anchors, components, dependencies, map titles, and `evolve` directives drawn as dashed evolution arrows. Mermaid `wardley-beta` follows `[visibility, evolution]` and accepts plain trailing `%%` comments; native `wardley` retains `[evolution, visibility]`.
- `erDiagram` — crow’s-foot endpoints, documented written cardinalities for unquoted IDs, top-level TB/BT/LR/RL, and PK/FK/UK attributes.

**Gantt · pie · journey:** Gantt includes explicit dates or dependencies, durations, milestones, working-day exclusions and civil-date axes. A full input date uses YYYY, MM, and DD in the declared order with hyphens, slashes, dots, or no separator; holidays can also be ISO YYYY-MM-DD. With `excludes weekends`, `weekend friday` skips Friday and Saturday, while `weekend saturday` uses the default Saturday and Sunday. Unix `X` and `x` charts preserve a single UTC time scale down to milliseconds; task captions never set bar length. A duration-only task follows the preceding task; the first task needs an explicit anchor. `until` ends a task at the earliest start among the referenced task IDs. Invalid civil dates and missing, ambiguous or cyclic dependencies are rejected instead of inventing dates. Same-day `HH:mm` charts use a wall clock, without a date or time zone; clock milestones with a duration are drawn at their interval midpoint and dependent tasks still wait for the finish. A vertical `vert` marker draws a line at its start without consuming a task row; associated captions retain their timestamp. Overnight clock schedules and custom tick spacing are not yet supported. Pie supports slices, titles and `showData`; journey supports sections and tasks with scores and actors.

**Treeview · mindmap:** sibling subtrees keep the source order and each subtree occupies its own band.

**Block grids:** In `block`, source newlines do not force a new row. Cells, `space` and composites flow into `columns N`, wrapping before a span would overrun the row. A span wider than N is invalid. Without N the grid grows horizontally. Existing `block-beta` documents keep one row per source line. Named and anonymous composites may have their own columns; links (`--`, `-->`) may target nested IDs. Two plain arrows between adjacent, aligned sibling cells get separate lanes. Canonical grids also accept quoted rounded, stadium, subroutine, cylinder, circle, double circle, diamond and hexagon cells. Canonical `block` also accepts `A -- "label" --> B`. Other link-label forms, advanced shapes and class styling remain outside this subset.

**Usecase · Packet · C4:** Usecase supports actors, use cases, flat system boundaries and validated relationships. Packet keeps exact bit widths and uses keyed in-diagram notes when a full label cannot fit in its field. C4 can move one colliding relation label’s base along its own route when a safe position exists, keeping the authored offset and relation endpoints.

**Architecture:** `architecture-beta` — services with an optional icon (`cloud`, `database`, `disk`, `internet`, `server` draw their glyph; other names show `?`), optional icon text, and optional title; groups as labeled boxes with an optional title icon, nested through `in <parent>`; junctions (including `junction j in <group>`); relationships `--`, `-->`, `<--`, `<-->` with an optional `-[title]` label and `{group}` ends that attach to the enclosing group's border; `title`, `accTitle`, and `accDescr` kept as metadata. The port letters (`T|B|L|R`) are parsed, but lines attach where the layout routes them; `align row|column` hints are parsed and recorded without being enforced and reported as a non-blocking warning.

This is partial Mermaid support, not full Mermaid compatibility. The subset is documented here and enforced fail-closed.

## Diagnostics

- Renderable-but-unsupported syntax → `unsupported_syntax` warnings
- Invalid directions, unknown families → error-severity blocks; unknown families report `unsupported_diagram_type`
- WASM failures → normalized `XMermaidError` with structured diagnostics (Rust parser errors may carry `range: null`)

## Security policy

- `strict` by default: blocks `click` callbacks (`security_blocked_click`) and URL protocols outside `http:` / `https:` / `mailto:` (`security_blocked_url`) before rendering
- HTML labels are never rendered as trusted HTML — sanitized to plain text at parse time, at every security level
- `sanitizeSvg: true` walks output SVG and removes `script`, `foreignObject`, inline handlers, dangerous `href`
- `loose` only unblocks `click`; `javascript:` and `data:` stay blocked

## WASM and packaging

The tarball ships JS bundles, TypeScript declarations, and `dist/xmermaid_wasm_bg.wasm`, resolved next to the built JS entry. Custom asset bases pass an explicit URL on the render that first initializes WASM:

```ts
await renderer.renderToSVGElement(source, {
  wasm: {
    wasmUrl: new URL('/assets/xmermaid_wasm_bg.wasm', window.location.href),
    fetch: window.fetch.bind(window),
  },
});
```

WASM init is process-global: after the module is initialized, later renders reuse it. Change `wasmUrl` / `fetch` before the first render, not between renders.

## Release verification

- **Consumer smoke** — headless Chrome (`CHROME_BIN` for CI) installs the packed tarball, typechecks the public API, imports ESM/CJS, and renders through the default bundle-relative WASM asset resolution
- **Live editor workflow smoke** — through `@evangwt/xmermaid/editor`: multi-diagram selection, visual rename, preview-only direction control, source direction edit, unsupported visual edit blocking, share hash, and SVG export readiness

Maintainers: [docs/production-release-checklist.md](docs/production-release-checklist.md).

## Troubleshooting

- `Chrome executable not found` — install Chrome/Chromium or set `CHROME_BIN`
- `unsupported_diagram_type` — family outside the current support contract
- `unsupported_syntax` — known Mermaid syntax not implemented yet
- `security_blocked_*` — strict policy blocked a risky construct before rendering
- WASM asset load failure — serve `dist/xmermaid_wasm_bg.wasm` beside the built JS bundle

## License

MIT. See [LICENSE](LICENSE).
