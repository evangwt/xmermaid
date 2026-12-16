// Where endpoint markers are drawn, through the real WASM pipeline.
//
// The layout describes a marker on each end of an edge (`start_marker`,
// `end_marker`); the renderer decides where it sits. A marker on the source
// end used to be anchored on the target's arrow tip, which drew both ER
// cardinalities on the right-hand entity and turned architecture `<--` into
// `-->`. These tests pin every marker to its own end of the line.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, { render_with_config as renderWithConfig } from '../pkg/xmermaid_wasm.js';
import * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
});

interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Layout {
  nodes: (Bounds & { id: string; bounds: Bounds })[];
  edges: { from: string; to: string; start_marker?: string; end_marker?: string }[];
}

const number = (value: string | null): number => Number(value);

async function render(source: string): Promise<SVGSVGElement> {
  const renderer = new XMermaid({ container: document.createElement('div') });
  const result = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });
  return result.svg;
}

/** The right-hand boundary of `id`'s node, and its vertical center. */
function rightEdgeOf(layout: Layout, id: string): { x: number; y: number } {
  const { x, y, width, height } = layout.nodes.find(node => node.id === id)!.bounds;
  return { x: x + width, y: y + height / 2 };
}

function leftEdgeOf(layout: Layout, id: string): { x: number; y: number } {
  const { x, y, height } = layout.nodes.find(node => node.id === id)!.bounds;
  return { x, y: y + height / 2 };
}

describe('edge end markers through the real WASM', () => {
  it('draws each ER cardinality on its own entity', async () => {
    const source = 'erDiagram\n  PERSON ||--o{ CAR : owns';
    const layout = renderWithConfig(source, null) as Layout;
    const svg = await render(source);
    const edge = svg.querySelector('g.edge')!;

    expect(layout.edges[0]).toMatchObject({ from: 'PERSON', to: 'CAR', start_marker: 'crow_one', end_marker: 'crow_many' });
    expect(edge.firstElementChild?.localName).toBe('path');
    const person = rightEdgeOf(layout, 'PERSON');
    const car = leftEdgeOf(layout, 'CAR');
    const sourceGlyph = edge.querySelector('[data-er-end="source"]')!;
    const targetGlyph = edge.querySelector('[data-er-end="target"]')!;
    expect(number(sourceGlyph.getAttribute('data-center-x'))).toBeCloseTo(person.x, 6);
    expect(number(sourceGlyph.getAttribute('data-center-y'))).toBeCloseTo(person.y, 6);
    expect(number(targetGlyph.getAttribute('data-center-x'))).toBeCloseTo(car.x, 6);
    expect(number(targetGlyph.getAttribute('data-center-y'))).toBeCloseTo(car.y, 6);
    const bars = [...sourceGlyph.querySelectorAll('[data-er-symbol="bar"]')];
    expect(bars).toHaveLength(2);
    for (const bar of bars) {
      expect(number(bar.getAttribute('x1'))).toBeGreaterThan(person.x);
      expect(number(bar.getAttribute('x1'))).toBeCloseTo(number(bar.getAttribute('x2')), 6);
      expect(Math.abs(number(bar.getAttribute('y1')) - number(bar.getAttribute('y2')))).toBeGreaterThan(0);
    }
    const circle = targetGlyph.querySelector('circle')!;
    const forks = [...targetGlyph.querySelectorAll('[data-er-symbol="fork"] > line')];
    expect(forks).toHaveLength(3);
    for (const prong of forks) {
      expect(number(prong.getAttribute('x1'))).toBeLessThan(number(prong.getAttribute('x2')));
      expect(number(prong.getAttribute('x2'))).toBeLessThan(car.x);
      expect(number(circle.getAttribute('cx'))).toBeLessThan(number(prong.getAttribute('x1')));
    }
  });

  it('draws the start marker of a flowchart arrow on its source node', async () => {
    const source = 'flowchart LR\n  E <--> F';
    const layout = renderWithConfig(source, null) as Layout;
    const svg = await render(source);
    const edge = svg.querySelector('g.edge')!;

    expect(layout.edges[0]).toMatchObject({ from: 'E', to: 'F', start_marker: 'arrow', end_marker: 'arrow' });
    const [endArrow, startArrow] = [...edge.querySelectorAll('polygon')].map(polygon =>
      (polygon.getAttribute('points') ?? '').split(/[ ,]+/).filter(Boolean).map(Number));
    expect(endArrow).toHaveLength(6);
    expect(startArrow).toHaveLength(6);

    // The start arrowhead points back at E: its tip is the nearest point to
    // E and sits one edge gap outside it.
    const startTip = Math.min(...startArrow!.filter((_, index) => index % 2 === 0));
    expect(startTip).toBeCloseTo(rightEdgeOf(layout, 'E').x + LIGHT_THEME.edgeGap, 6);
    // The arrowhead at the end sits on F.
    const endTip = Math.max(...endArrow!.filter((_, index) => index % 2 === 0));
    expect(endTip).toBeGreaterThan(leftEdgeOf(layout, 'F').x - LIGHT_THEME.arrowSize);
    expect(endTip).toBeLessThan(leftEdgeOf(layout, 'F').x + LIGHT_THEME.arrowSize);
    // The line begins at the start arrowhead's base and runs to F.
    const path = edge.querySelector('path')!.getAttribute('d')!;
    const first = /M (\S+) (\S+)/.exec(path)!;
    expect(number(first[1])).toBeGreaterThan(rightEdgeOf(layout, 'E').x);
    expect(number(first[2])).toBeCloseTo(rightEdgeOf(layout, 'E').y, 6);
  });
});
