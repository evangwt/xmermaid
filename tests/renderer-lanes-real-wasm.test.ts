import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import type { LayoutResult } from '../src/types/layout';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true, value: () => null,
  });
});

const layout = (source: string) => wasmPkg.render_with_config(source, null) as LayoutResult;
const draw = (source: string, curveStyle: 'step' | 'straight' | 'bezier' = 'step') =>
  new XMermaid({ container: document.createElement('div') }).renderToSVGElement(source,
    { theme: { ...LIGHT_THEME, curveStyle } });

describe('rendered lane geometry / WASM', () => {
  it.each(['step', 'straight', 'bezier'] as const)('keeps three labelled edges distinct in %s', async style => {
    const source = 'flowchart TD\n A -->|通过| B\n A -.->|驳回| B\n A ==>|人工审核| B';
    const { svg } = await draw(source, style);
    const groups = Array.from(svg.querySelectorAll('g.edge'));
    expect(groups.map(g => g.getAttribute('data-to'))).toEqual(['B', 'B', 'B']);
    const paths = groups.map(g => g.querySelector('path')!.getAttribute('d')!);
    expect(new Set(paths).size).toBe(3);
    if (style === 'step') expect(paths.join(' ')).not.toMatch(/[QLC]/);
    if (style === 'bezier') expect(paths.join(' ')).toContain('Q');
    const centers = groups.map(g => Number(g.querySelector('text')!.getAttribute('x')));
    expect(new Set(centers).size).toBe(3);
    expect(groups[2].querySelector('path')!.getAttribute('stroke-width')).toBe('3');
    expect(groups[1].querySelector('path')!.hasAttribute('stroke-dasharray')).toBe(true);
  });

  it('draws a retry loop outside its node and includes it in dimensions', async () => {
    const source = 'flowchart TD\n A -->|retry after timeout| A\n A --> B';
    const { svg, dimensions } = await draw(source);
    const r = svg.querySelector('g.edge rect')!;
    const x = Number(r.getAttribute('x')), y = Number(r.getAttribute('y'));
    const w = Number(r.getAttribute('width')), h = Number(r.getAttribute('height'));
    const b = layout(source).nodes[0].bounds;
    expect(x + w < b.x || x > b.x + b.width || y + h < b.y || y > b.y + b.height).toBe(true);
    const [left, top, width, height] = svg.getAttribute('viewBox')!.split(' ').map(Number);
    expect(dimensions).toEqual({ width, height });
    expect(x).toBeGreaterThanOrEqual(left);
    expect(y).toBeGreaterThanOrEqual(top);
    expect(x + w).toBeLessThanOrEqual(left + width);
    expect(y + h).toBeLessThanOrEqual(top + height);
  });

  it('preserves explicit link colour and width through arrow rendering', async () => {
    const { svg } = await draw('flowchart LR\n A --> B\n linkStyle 0 stroke:#bb3311,stroke-width:4px');
    expect(svg.querySelector('g.edge path')!.getAttribute('stroke-width')).toBe('4px');
    expect(svg.querySelector('g.edge polygon')!.getAttribute('fill')).toBe('#bb3311');
  });

  it('includes every nested C4 boundary and rejects a reused child identifier', () => {
    const source = 'C4Container\nSystem_Boundary(a, "Outer")\nContainer_Boundary(b, "Inner")\nDeployment_Node(c, "Rack")\nContainer(db, "Cache", "Redis")';
    const result = layout(source);
    const leaf = result.nodes[0];
    expect(result.subgraph_boxes).toHaveLength(3);
    for (const { bounds: box } of result.subgraph_boxes!) {
      expect(leaf.bounds.x).toBeGreaterThanOrEqual(box.x);
      expect(leaf.bounds.y).toBeGreaterThanOrEqual(box.y);
      expect(leaf.bounds.x + leaf.bounds.width).toBeLessThanOrEqual(box.x + box.width);
      expect(leaf.bounds.y + leaf.bounds.height).toBeLessThanOrEqual(box.y + box.height);
    }
    expect(() => layout(source + '\nContainer(b, "Duplicate")')).toThrow();
  });

  it('keeps tree child rows in their own ordered sibling bands', () => {
    const result = layout('tree\n  Parent\n    First\n      A\n      B\n      C\n    Second\n      D');
    const ys = Object.fromEntries(result.nodes.map(n => [n.label, n.center.y]));
    expect(ys.First).toBeCloseTo((ys.A + ys.C) / 2);
    expect(ys.Second).toBe(ys.D);
    expect(ys.C).toBeLessThan(ys.D);
  });

  it('keeps double circles square and preserves long showData legends', async () => {
    const b = layout('flowchart LR\n A --> B(((Merge point)))').nodes[1].bounds;
    expect(b.width).toBe(b.height);
    const source = 'pie showData\n' + Array.from({ length: 16 }, (_, i) => '"Slice' + i + '" : ' + (i + 1)).join('\n');
    const { svg } = await draw(source);
    expect(svg.querySelectorAll('text')).toHaveLength(16);
    expect(svg.querySelectorAll('text')[15].textContent).toContain('Slice15: 16');
  });
  it('keeps sequence groups above their own participants and excludes later actors', () => {
    const source = 'sequenceDiagram\n box Users\n actor A\n end\n box Servers\n participant B\n end\n A->>B: Hi\n B->>C: Notify';
    const seq = layout(source).sequence!;
    const [left, right] = seq.boxes!;
    expect(left.bounds.x + left.bounds.width).toBeLessThan(right.bounds.x);
    expect(right.bounds.x + right.bounds.width).toBeLessThan(seq.participants[2].header.x);
    expect(left.bounds.y + 20).toBeLessThan(seq.participants[0].header.y);
  });
});
