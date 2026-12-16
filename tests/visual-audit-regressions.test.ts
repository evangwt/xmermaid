// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { SVGRenderer } from '../src/renderer/svg';
import { LIGHT_THEME } from '../src/types/theme';
import type { LayoutResult } from '../src/types/layout';
import { XMermaid } from '../src/xmermaid';

const wasmBytes = readFileSync('pkg/xmermaid_wasm_bg.wasm');
const wasmOption = {
  wasmUrl: 'https://127.0.0.1/local.wasm',
  fetch: async () => new Response(wasmBytes, { headers: { 'content-type': 'application/wasm' } }),
};

function boxOverlaps(
  a: { x: number; y: number; width: number; height: number },
  b: { x: number; y: number; width: number; height: number },
): boolean {
  return a.x + 1 < b.x + b.width && b.x + 1 < a.x + a.width && a.y + 1 < b.y + b.height && b.y + 1 < a.y + a.height;
}

describe('Visual audit regressions (batch 1: xychart & treemap)', () => {
  it('separates xychart title vertically from the y-axis title when no legend is present', () => {
    const layout: LayoutResult = {
      nodes: [],
      edges: [],
      dimensions: { width: 700, height: 424 },
      xy_chart: {
        title: 'Weekly active editors',
        plot: { x: 104, y: 108, width: 528, height: 216 },
        x_labels: ['W1', 'W2'],
        y_min: 0,
        y_max: 900,
        horizontal: false,
        x_title: 'Week',
        y_title: 'Active editors',
        series: [{ kind: 'bar', bars: [], points: [] }],
      },
    };
    const svg = new SVGRenderer(LIGHT_THEME).render(layout, 'xychart');
    const texts = Array.from(svg.querySelectorAll('text'));
    const chartTitle = texts.find(node => node.textContent === 'Weekly active editors');
    const axisTitle = texts.find(node => node.textContent === 'Active editors');
    expect(chartTitle).toBeDefined();
    expect(axisTitle).toBeDefined();
    const titleY = Number(chartTitle!.getAttribute('y'));
    const axisY = Number(axisTitle!.getAttribute('y'));
    expect(axisY - titleY).toBeGreaterThanOrEqual(18);
  });

  it('fits unformatted treemap leaf labels inside narrow tiles without overflowing', () => {
    const layout: LayoutResult = {
      nodes: [],
      edges: [],
      dimensions: { width: 640, height: 360 },
      treemap: {
        nodes: [
          { label: 'Platform', value: 31, is_leaf: false, bounds: { x: 480, y: 40, width: 120, height: 280 } },
          { label: 'Export pipeline', value: 16, is_leaf: true, bounds: { x: 484, y: 66, width: 112, height: 140 } },
          { label: 'Minimap', value: 6, is_leaf: true, bounds: { x: 200, y: 66, width: 59, height: 50 } },
        ],
      },
    };
    const svg = new SVGRenderer(LIGHT_THEME).render(layout, 'treemap');
    const leaves = Array.from(svg.querySelectorAll('g.treemap-leaf'));
    expect(leaves).toHaveLength(2);
    for (const leaf of leaves) {
      const rect = leaf.querySelector('rect')!;
      const width = Number(rect.getAttribute('width'));
      const text = leaf.querySelector('text.treemap-leaf-label');
      expect(text).not.toBeNull();
      const fontSize = Number(text!.getAttribute('font-size'));
      const lines = Array.from(text!.querySelectorAll('tspan')).map(span => span.textContent ?? '');
      const rendered = lines.length ? lines : [text!.textContent ?? ''];
      const maxChars = Math.max(...rendered.map(line => line.length));
      // Conservative glyph width check: rendered text must fit inside tile width
      expect(maxChars * fontSize * 0.6).toBeLessThanOrEqual(width - 4);
    }
  });

  it('gives styled treemap groups an opaque header band so explicit white text stays readable on light themes', () => {
    const layout: LayoutResult = {
      nodes: [],
      edges: [],
      dimensions: { width: 480, height: 320 },
      treemap: {
        nodes: [
          {
            label: 'Cloud',
            value: 700,
            is_leaf: false,
            bounds: { x: 40, y: 40, width: 400, height: 220 },
            style: { fill: '#1d4ed8', color: '#ffffff', stroke: '#1e3a8a' },
          },
          {
            label: 'Compute',
            value: 420,
            is_leaf: true,
            bounds: { x: 48, y: 68, width: 220, height: 184 },
          },
        ],
      },
    };
    const svg = new SVGRenderer(LIGHT_THEME).render(layout, 'treemap');
    const group = svg.querySelector('g.treemap-group')!;
    const headerBand = group.querySelector('rect.treemap-group-header');
    expect(headerBand).not.toBeNull();
    expect(headerBand!.getAttribute('fill')).toBe('#1d4ed8');
    expect(Number(headerBand!.getAttribute('fill-opacity') ?? '1')).toBeGreaterThanOrEqual(0.85);
  });
});

describe('Visual audit regressions (batch 2: state symbols & C4 edge labels)', () => {
  it('keeps C4 BiRel caption clear of endpoint nodes in real C4Container render', async () => {
    const source = `C4Container
  title Streaming platform - container view
  Person(subscriber, "Subscriber", "Watches content")
  System_Ext(identity, "Identity provider", "OIDC login")
  System_Boundary(platform, "Streaming platform")
  Container(web, "Web app", "TypeScript")
  Container(mobile, "Mobile app", "Kotlin")
  Container(api, "Public API", "Go")
  ContainerDb(catalog, "Catalog DB", "Postgres")
  Container(recs, "Recommender", "Python")
  Deployment_Node(edge, "Edge cluster")
  ContainerDb(cache, "Edge cache", "Redis")
  Rel(subscriber, web, "Watch and search")
  Rel(subscriber, mobile, "Watch on the go")
  Rel_Back(web, identity, "Authenticate via")
  Rel(api, identity, "Validate tokens")
  Rel(web, api, "GraphQL queries")
  Rel(mobile, api, "REST calls")
  Rel(api, catalog, "Read and write")
  Rel(recs, catalog, "Read titles")
  Rel_Right(recs, api, "Serve ranked lists")
  BiRel(web, mobile, "Continue-watching sync")`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const edge = svg.querySelector('g.edge[data-from="web"][data-to="mobile"]')!;
    const labelBg = edge.querySelector('rect')!;
    const labelBox = {
      x: Number(labelBg.getAttribute('x')),
      y: Number(labelBg.getAttribute('y')),
      width: Number(labelBg.getAttribute('width')),
      height: Number(labelBg.getAttribute('height')),
    };
    for (const nodeId of ['web', 'mobile', 'api', 'catalog']) {
      const rect = svg.querySelector(`#node-${nodeId} rect`);
      if (!rect) continue;
      const nodeBox = {
        x: Number(rect.getAttribute('x')),
        y: Number(rect.getAttribute('y')),
        width: Number(rect.getAttribute('width')),
        height: Number(rect.getAttribute('height')),
      };
      expect(boxOverlaps(labelBox, nodeBox), `label ${JSON.stringify(labelBox)} overlaps ${nodeId} ${JSON.stringify(nodeBox)}`).toBe(false);
    }
    const chartTitle = svg.querySelector('text.chart-title')!;
    expect(chartTitle).not.toBeNull();
    const titleText = chartTitle.textContent ?? '';
    const titleFontSize = Number(chartTitle.getAttribute('font-size') ?? 14);
    const titleX = Number(chartTitle.getAttribute('x'));
    const titleY = Number(chartTitle.getAttribute('y'));
    const titleWidth = titleText.length * titleFontSize * 0.6;
    const titleBox = {
      x: titleX - titleWidth / 2,
      y: titleY - titleFontSize,
      width: titleWidth,
      height: titleFontSize + 4,
    };
    for (const edgeGroup of Array.from(svg.querySelectorAll('g.edge'))) {
      const rect = edgeGroup.querySelector(':scope > rect');
      if (!rect) continue;
      const edgeLabelBox = {
        x: Number(rect.getAttribute('x')),
        y: Number(rect.getAttribute('y')),
        width: Number(rect.getAttribute('width')),
        height: Number(rect.getAttribute('height')),
      };
      expect(
        boxOverlaps(edgeLabelBox, titleBox),
        `edge ${edgeGroup.getAttribute('data-from')}->${edgeGroup.getAttribute('data-to')} label ${JSON.stringify(edgeLabelBox)} overlaps chart title ${JSON.stringify(titleBox)}`,
      ).toBe(false);
    }
  });
});

describe('Visual audit regressions (batch 3: cynefin & gitgraph)', () => {
  it('clips cynefin transitions to domain edges, avoids confusion ellipse on diagonals, and separates labels with pills', () => {
    const layout: LayoutResult = {
      nodes: [],
      edges: [],
      dimensions: { width: 940, height: 660 },
      cynefin: {
        title: 'Incident response playbook',
        domains: [
          {
            id: 'complex',
            label: 'Complex',
            bounds: { x: 40, y: 92, width: 406, height: 226 },
            items: [{ label: 'Run safe-to-fail probes' }, { label: 'Convene swarm call' }],
          },
          {
            id: 'complicated',
            label: 'Complicated',
            bounds: { x: 494, y: 92, width: 406, height: 226 },
            items: [{ label: 'Page the domain expert' }, { label: 'Analyze dashboards' }],
          },
          {
            id: 'chaotic',
            label: 'Chaotic',
            bounds: { x: 40, y: 384, width: 406, height: 226 },
            items: [{ label: 'Roll back immediately' }, { label: 'Page incident commander' }],
          },
          {
            id: 'clear',
            label: 'Clear',
            bounds: { x: 494, y: 384, width: 406, height: 226 },
            items: [{ label: 'Follow the runbook' }, { label: 'Rotate the failing node' }],
          },
          {
            id: 'confusion',
            label: 'Confusion',
            bounds: { x: 372, y: 280, width: 196, height: 100 },
            items: [{ label: 'Gather first responders' }],
          },
        ],
        transitions: [
          { from: 'complex', to: 'clear', label: 'Patterns stabilized' },
          { from: 'complicated', to: 'clear', label: 'Cause identified' },
          { from: 'chaotic', to: 'complicated', label: 'Service restored' },
          { from: 'confusion', to: 'complex', label: 'Signal detected' },
        ],
      },
    };
    const svg = new SVGRenderer(LIGHT_THEME).render(layout, 'cynefin');
    const paths = Array.from(svg.querySelectorAll('path.cynefin-transition'));
    expect(paths).toHaveLength(4);
    // Straight center-to-center starts at complex center (243, 205); clipped edge must not start at center
    const complexToClear = paths[0]!.getAttribute('d')!;
    expect(complexToClear).not.toMatch(/^M 243(\.0+)? 205(\.0+)? /);
    expect(complexToClear).toContain('Q ');
    const labelBgs = Array.from(svg.querySelectorAll('rect.cynefin-transition-label-bg'));
    expect(labelBgs).toHaveLength(4);
    const boxes = labelBgs.map(rect => ({
      x: Number(rect.getAttribute('x')),
      y: Number(rect.getAttribute('y')),
      width: Number(rect.getAttribute('width')),
      height: Number(rect.getAttribute('height')),
    }));
    for (let i = 0; i < boxes.length; i++) {
      for (let j = i + 1; j < boxes.length; j++) {
        expect(boxOverlaps(boxes[i]!, boxes[j]!), `cynefin transition labels ${i} & ${j} overlap`).toBe(false);
      }
    }
  });

  it('keeps hyphenated gitGraph commit names readable without single-character orphan wraps', async () => {
    const source = `gitGraph
  commit id: "base" tag: "v0.9.0"
  branch develop
  checkout develop
  commit id: "layout-fix"
  branch feature/theme
  checkout feature/theme
  commit id: "dark-mode"
  checkout develop
  merge feature/theme id: "integrate-theme"
  commit id: "implement-very-long-feature-flag-name"
`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const labels = Array.from(svg.querySelectorAll('text.git-commit-label')).map(t => t.textContent ?? '');
    expect(labels).toContain('integrate-theme');
    expect(labels.some(line => line === 'integrate-them' || line === 'e')).toBe(false);
    // Long hyphenated commit name must break cleanly at a hyphen rather than leaving a 1-2 char orphan
    expect(labels.every(line => line.length >= 3)).toBe(true);
  });
});

describe('Visual audit regressions (batch 4: requirement ports, block containers & venn wrapping)', () => {
  it('keeps requirement contains start-marker port separate from incoming arrow tips on the same node', () => {
    const layout: LayoutResult = {
      nodes: [
        {
          id: 'kms',
          label: 'Element\nkms',
          label_lines: ['Element', 'kms'],
          center: { x: 100, y: 120 },
          bounds: { x: 40, y: 80, width: 120, height: 80 },
          shape: 'RoundedRect',
        },
        {
          id: 'sec_req',
          label: 'Requirement\nsec_req',
          label_lines: ['Requirement', 'sec_req'],
          center: { x: 260, y: 120 },
          bounds: { x: 200, y: 80, width: 120, height: 80 },
          shape: 'Rectangle',
        },
        {
          id: 'audit_req',
          label: 'Requirement\naudit_req',
          label_lines: ['Requirement', 'audit_req'],
          center: { x: 420, y: 120 },
          bounds: { x: 360, y: 80, width: 120, height: 80 },
          shape: 'Rectangle',
        },
      ],
      edges: [
        {
          from: 'kms',
          to: 'sec_req',
          label: 'satisfies',
          style: 'dotted',
          waypoints: [{ x: 160, y: 120 }, { x: 200, y: 120 }],
          geometry_version: 2,
          end_marker: 'requirement_arrow',
        },
        {
          from: 'kms',
          to: 'audit_req',
          label: 'satisfies',
          style: 'dotted',
          waypoints: [{ x: 160, y: 120 }, { x: 360, y: 120 }],
          geometry_version: 2,
          end_marker: 'requirement_arrow',
        },
        {
          from: 'sec_req',
          to: 'audit_req',
          label: 'contains',
          style: 'line',
          waypoints: [{ x: 320, y: 120 }, { x: 360, y: 120 }],
          geometry_version: 2,
          start_marker: 'requirement_contains',
        },
      ],
      dimensions: { width: 520, height: 240 },
    };
    const svg = new SVGRenderer(LIGHT_THEME).render(layout, 'requirement');
    const incoming = svg.querySelector('g.edge[data-from="kms"][data-to="sec_req"] > path')!;
    const contains = svg.querySelector('g.edge[data-from="sec_req"][data-to="audit_req"] > path')!;
    const coords = (d: string) => (d.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
    const inPts = coords(incoming.getAttribute('d')!);
    const outPts = coords(contains.getAttribute('d')!);
    // Parse actual path endpoints (handling H/V commands as well)
    const endpointsOf = (d: string) => {
      const tokens = d.split(/\s+/);
      const pts: { x: number; y: number }[] = [];
      let idx = 0;
      while (idx < tokens.length) {
        const cmd = tokens[idx++];
        if (cmd === 'M' || cmd === 'L') pts.push({ x: Number(tokens[idx++]), y: Number(tokens[idx++]) });
        else if (cmd === 'H') pts.push({ x: Number(tokens[idx++]), y: pts.at(-1)!.y });
        else if (cmd === 'V') pts.push({ x: pts.at(-1)!.x, y: Number(tokens[idx++]) });
        else if (cmd === 'Q') { idx += 2; pts.push({ x: Number(tokens[idx++]), y: Number(tokens[idx++]) }); }
        else if (cmd === 'C') { idx += 4; pts.push({ x: Number(tokens[idx++]), y: Number(tokens[idx++]) }); }
      }
      return { start: pts[0]!, end: pts.at(-1)! };
    };
    const inEnd = endpointsOf(incoming.getAttribute('d')!).end;
    const outStart = endpointsOf(contains.getAttribute('d')!).start;
    const dist = Math.hypot(inEnd.x - outStart.x, inEnd.y - outStart.y);
    expect(dist, `incoming arrow end ${JSON.stringify(inEnd)} collides with contains start ${JSON.stringify(outStart)}`).toBeGreaterThanOrEqual(14);
  });

  it('routes cross-row block edge around unrelated composite container instead of cutting through it', async () => {
    const source = `block
  columns 3
  block:frontend["Frontend"]:2
    columns 2
    UI("Web App")
    Mobile(["Mobile"])
  end
  Auth[("Auth DB")]
  Gateway{{"API Gateway"}}:2
  Queue("Job Queue")
  UI -- "HTTPS" --> Gateway
  Mobile -- "REST" --> Gateway
  Gateway -- "verify" --> Auth
  Gateway -- "enqueue" --> Queue
`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const frontendRect = svg.querySelector('#block-frontend rect, g.block-container rect')!;
    const containerBox = {
      x: Number(frontendRect.getAttribute('x')),
      y: Number(frontendRect.getAttribute('y')),
      width: Number(frontendRect.getAttribute('width')),
      height: Number(frontendRect.getAttribute('height')),
    };
    const verifyPath = svg.querySelector('g.block-relationship[data-from="Gateway"][data-to="Auth"] > path')!;
    const d = verifyPath.getAttribute('d')!;
    // Parse orthogonal/fillet coordinates and check no interior point lies inside Frontend container
    const tokens = d.split(/\s+/);
    const pts: { x: number; y: number }[] = [];
    let i = 0;
    while (i < tokens.length) {
      const cmd = tokens[i++];
      if (cmd === 'M' || cmd === 'L') pts.push({ x: Number(tokens[i++]), y: Number(tokens[i++]) });
      else if (cmd === 'H') pts.push({ x: Number(tokens[i++]), y: pts.at(-1)!.y });
      else if (cmd === 'V') pts.push({ x: pts.at(-1)!.x, y: Number(tokens[i++]) });
      else if (cmd === 'Q') { i += 2; pts.push({ x: Number(tokens[i++]), y: Number(tokens[i++]) }); }
      else if (cmd === 'C') { i += 4; pts.push({ x: Number(tokens[i++]), y: Number(tokens[i++]) }); }
    }
    let cutsContainer = false;
    for (let k = 1; k < pts.length; k++) {
      const a = pts[k - 1]!, b = pts[k]!;
      for (let s = 1; s < 10; s++) {
        const px = a.x + (b.x - a.x) * (s / 10);
        const py = a.y + (b.y - a.y) * (s / 10);
        if (
          px > containerBox.x + 2
          && px < containerBox.x + containerBox.width - 2
          && py > containerBox.y + 2
          && py < containerBox.y + containerBox.height - 2
        ) {
          cutsContainer = true;
        }
      }
    }
    expect(cutsContainer, `Gateway->Auth path (${d}) cuts through Frontend container ${JSON.stringify(containerBox)}`).toBe(false);
  });

  it('wraps multi-word 4-set venn intersection title into 2 lines so it fits inside the overlap region', async () => {
    const source = `venn-beta
  title Skill overlap in the platform team
  set Frontend
  set Backend
  set Infra["Infrastructure"]
  set Design
  union Frontend,Backend["Full-stack"]
  union Backend,Infra["SRE craft"]
  union Frontend,Design["Design engineering"]
  union Design,Infra["Tooling UX"]
`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const label = Array.from(svg.querySelectorAll('text.venn-union-label'))
      .find(el => (el.textContent ?? '').includes('Design'));
    expect(label).toBeDefined();
    expect(label!.closest('.venn-legend'), 'Design engineering should fit inside the overlap when wrapped').toBeNull();
  });

  it('keeps bidirectional composite state edge labels non-overlapping', async () => {
    const source = `stateDiagram-v2
  [*] --> Draft
  Draft --> Reviewing : submit
  Reviewing --> Draft : request changes
  state Reviewing {
    [*] --> Pending
    Pending --> InReview : assign reviewer
    InReview --> Pending : reassign
    InReview --> [*] : finish
  }
  state check << choice >>
  Reviewing --> check : verdict
  check --> Approved : approve
  check --> Draft : reject
  state fork_stage << fork >>
  state join_stage << join >>
  Approved --> fork_stage : publish prep
  fork_stage --> BuildAssets
  fork_stage --> RunChecks
  BuildAssets --> join_stage
  RunChecks --> join_stage
  join_stage --> Published
  Published --> Archived : retire
  Archived --> [*]
  note right of InReview
    Requires two reviewers
    before finishing
  end note
  note left of check : Default is reject
`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const submitRect = svg.querySelector('g.edge[data-from="Draft"][data-to="Reviewing"] > rect')!;
    const rejectRect = svg.querySelector('g.edge[data-from="Reviewing"][data-to="Draft"] > rect')!;
    expect(submitRect).not.toBeNull();
    expect(rejectRect).not.toBeNull();
    const boxOf = (rect: Element) => ({
      x: Number(rect.getAttribute('x')),
      y: Number(rect.getAttribute('y')),
      w: Number(rect.getAttribute('width')),
      h: Number(rect.getAttribute('height')),
    });
    const a = boxOf(submitRect);
    const b = boxOf(rejectRect);
    const overlapX = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x);
    const overlapY = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y);
    expect(
      overlapX > 0 && overlapY > 0,
      `submit (${JSON.stringify(a)}) overlaps request changes (${JSON.stringify(b)})`,
    ).toBe(false);
  });

  it('separates dense cynefin transition labels from each other and from other transition paths', async () => {
    const source = `cynefin-beta
title Crisis response transitions
complex
"Probe latency spikes"
"Run canary cohort"
"Correlate traces"
complicated
"Consult DB architect"
"Review query plans"
clear
"Apply standard runbook"
"Scale read replicas"
chaotic
"Enable circuit breaker"
"Shed non-critical traffic"
confusion
"Assemble triage leads"
complex --> clear : "Known pattern"
clear --> complex : "Novel failure"
chaotic --> complicated : "Bleeding stopped"
complicated --> clear : "Root cause fixed"
confusion --> chaotic : "Immediate outage"
confusion --> complex : "Ambiguous signal"
`;
    const xm = new XMermaid({ container: document.body });
    const { svg } = await xm.renderToSVGElement(source, { theme: LIGHT_THEME, wasm: wasmOption });
    const pills = Array.from(svg.querySelectorAll('rect.cynefin-transition-label-bg')).map(rect => ({
      x: Number(rect.getAttribute('x')),
      y: Number(rect.getAttribute('y')),
      w: Number(rect.getAttribute('width')),
      h: Number(rect.getAttribute('height')),
    }));
    expect(pills).toHaveLength(6);
    for (let i = 0; i < pills.length; i++) {
      for (let j = i + 1; j < pills.length; j++) {
        const a = pills[i]!;
        const b = pills[j]!;
        const gapX = Math.max(b.x - (a.x + a.w), a.x - (b.x + b.w));
        const gapY = Math.max(b.y - (a.y + a.h), a.y - (b.y + b.h));
        const clearDist = Math.max(gapX, gapY);
        expect(clearDist, `cynefin pills ${i} (${JSON.stringify(a)}) and ${j} (${JSON.stringify(b)}) too close`).toBeGreaterThanOrEqual(8);
      }
    }
    const paths = Array.from(svg.querySelectorAll('path.cynefin-transition')).map(el => el.getAttribute('d')!);
    expect(paths).toHaveLength(6);
    const sampleCurve = (d: string) => {
      const nums = (d.match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number);
      const pts: { x: number; y: number }[] = [];
      if (d.includes(' Q ') && nums.length >= 6) {
        const [x0, y0, cx, cy, x2, y2] = nums;
        for (let s = 1; s < 20; s++) {
          const t = s / 20;
          const u = 1 - t;
          pts.push({
            x: u * u * x0! + 2 * u * t * cx! + t * t * x2!,
            y: u * u * y0! + 2 * u * t * cy! + t * t * y2!,
          });
        }
      } else if (nums.length >= 4) {
        const [x0, y0, x1, y1] = nums;
        for (let s = 1; s < 20; s++) {
          const t = s / 20;
          pts.push({ x: x0! + (x1! - x0!) * t, y: y0! + (y1! - y0!) * t });
        }
      }
      return pts;
    };
    let foreignHits = 0;
    for (let i = 0; i < pills.length; i++) {
      const pill = pills[i]!;
      for (let j = 0; j < paths.length; j++) {
        if (i === j) continue;
        const pts = sampleCurve(paths[j]!);
        if (pts.some(pt => pt.x >= pill.x - 1 && pt.x <= pill.x + pill.w + 1 && pt.y >= pill.y - 1 && pt.y <= pill.y + pill.h + 1)) {
          foreignHits += 1;
        }
      }
    }
    expect(foreignHits, 'cynefin transition labels should avoid crossing unrelated transition paths').toBe(0);
  });
});
