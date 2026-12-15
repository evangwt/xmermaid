import { beforeAll, describe, expect, it } from 'vitest';
import { SVGRenderer } from '../src/renderer/svg';
import { DEFAULT_THEME, LIGHT_THEME, DARK_THEME, MINIMAL_THEME } from '../src/types/theme';
import type { LayoutEdge, LayoutResult } from '../src/types/layout';

beforeAll(() => {
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', { configurable: true, value: () => null });
});

function pair(vertical: boolean, reverse: boolean, opposite: boolean): LayoutResult {
  const cells = ['A', 'B'].map((id, i) => ({
    id, label: id, span: 1,
    bounds: { x: 20 + (vertical ? 0 : 152 * i), y: 20 + (vertical ? i * 92 : 0), width: 132, height: 72 },
  }));
  const link = (back: boolean): LayoutEdge => {
    const ends = back ? [cells[1], cells[0]] : cells;
    return {
      from: ends[0].id, to: ends[1].id, style: 'arrow',
      waypoints: ends.map(({bounds: b}) => ({ x: b.x + b.width / 2, y: b.y + b.height / 2 })),
    };
  };
  return {
    nodes: [], dimensions: { width: 352, height: 224 },
    block_diagram: { columns: vertical ? 1 : 2, blocks: cells },
    edges: [link(reverse), link(reverse !== opposite)],
  };
}

const paths = (layout: LayoutResult, theme = LIGHT_THEME) =>
  Array.from(new SVGRenderer(theme).render(layout).querySelectorAll('.block-relationship > path'),
    p => p.getAttribute('d')!.match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/ig)!.map(Number));

describe('short block links', () => {
  for (const theme of [DEFAULT_THEME, LIGHT_THEME, DARK_THEME, MINIMAL_THEME]) {
    for (const vertical of [false, true]) for (const reverse of [false, true]) for (const opposite of [false, true]) {
      it(theme.name + ' ' + (vertical ? 'column' : 'row') + (reverse ? ' reverse' : ' forward') + (opposite ? ' opposing' : ' parallel'), () => {
        const layout = pair(vertical, reverse, opposite);
        const original = structuredClone(layout);
        const all = paths(layout, theme);
        expect(all).toHaveLength(2);
        const axis = vertical ? 1 : 0;
        for (const [i, pts] of all.entries()) {
          const direction = layout.edges[i].from === 'A' ? 1 : -1;
          expect(direction * (pts[pts.length - 2 + axis] - pts[axis])).toBeGreaterThan(3);
        }
        expect(Math.abs(all[0][1 - axis] - all[1][1 - axis])).toBeGreaterThan(theme.arrowSize);
        expect(layout).toEqual(original);
      });
    }
  }

  it('keeps valid single links and non-adjacent, explicit or labeled links unchanged', () => {
    for (const change of ['long', 'labeled', 'explicit', 'single', 'many']) {
      const layout = pair(false, false, true);
      const edge = layout.edges[1];
      if (change === 'long') {
        layout.block_diagram!.blocks[1].bounds.x += 12;
        layout.edges[0].waypoints[1].x += 12;
        edge.waypoints[0].x += 12;
      }
      if (change === 'labeled') edge.label = 'retain';
      if (change === 'explicit') edge.waypoints.splice(1, 0, {x: 158, y: 38});
      if (change === 'single') layout.edges.pop();
      if (change === 'many') layout.edges.push(structuredClone(edge));
      const original = structuredClone(layout);
      original.edges = [original.edges[0]];
      const first = paths(layout)[0];
      expect(first).toEqual(paths(original)[0]);
      expect(first[1]).toBe(56);
    }
  });

  it('keeps an individual default arrow shaft pointing towards its neighbor', () => {
    const layout = pair(true, true, false);
    layout.edges.pop();
    const p = paths(layout, DEFAULT_THEME)[0];
    expect(p[1] - p[p.length - 1]).toBeGreaterThan(3);
  });
});
