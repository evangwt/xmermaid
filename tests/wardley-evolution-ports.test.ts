import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

describe('native Wardley evolution tracks', () => {
  beforeAll(async () => {
    __setWasmModuleLoaderForTests(async () => {
      const module = await import('../pkg/xmermaid_wasm.js');
      await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
      return module;
    });
  });

  async function render(body: string) {
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement('wardley-beta\n'+body);
    const plot = svg.querySelector('.wardley-plot')!;
    return { svg, x: Number(plot.getAttribute('x')), w: Number(plot.getAttribute('width')) };
  }
  const coord = (node: Element, attr: string) => Number(node.getAttribute(attr));

  it.each([
    ['component', .3, .8, 48],
    ['component', .7, .2, 48],
    ['anchor', .3, .8, 8],
    ['anchor', .7, .2, 8],
  ])('starts %s at its near boundary from %f toward %f', async (kind, position, target, pad) => {
    const { svg, x, w } = await render(kind+' A [.58, '+position+']\nevolve A '+target+' [Next stage]');
    const track = svg.querySelector('.wardley-evolution')!;
    const center = x + position*w;
    expect(coord(track, 'x1')).toBeCloseTo(center+Math.sign(target-position)*pad,6);
    expect(coord(track, 'x2')).toBeCloseTo(x+target*w,6);
    expect(coord(track, 'y1')).toBe(coord(track, 'y2'));
    expect(track.closest('[data-wardley-evolution-source]')?.getAttribute('data-wardley-evolution-source')).toBe('A');
    expect(track.getAttribute('marker-end')).toBe('url(#wardley-arrow)');
  });

  it('lifts both directions of short evolution out of the label while preserving true X', async () => {
    const { svg, x, w } = await render('component A [.35, .5]\nevolve A .52 [Soon]\nevolve A .48 [Back]');
    const c = svg.querySelector('.wardley-component > rect')!;
    const bottom = coord(c, 'y')+coord(c, 'height');
    const rows = Array.from(svg.querySelectorAll('.wardley-evolution'));
    expect(rows).toHaveLength(2);
    for(const [i,target] of [.52,.48].entries()) {
      const track=rows[i]!;
      expect(coord(track, 'x1')).toBeCloseTo(x+.5*w,6);
      expect(coord(track, 'x2')).toBeCloseTo(x+target*w,6);
      expect(coord(track, 'y1')).toBeGreaterThan(bottom+10);
      expect(coord(track, 'y2')).toBe(coord(track, 'y1'));
      const stem = track.parentElement?.querySelector('.wardley-evolution-guide');
      expect(stem).not.toBeNull();
      expect(coord(stem!, 'y1')).toBe(bottom);
      expect(coord(stem!, 'y2')).toBe(coord(track,'y1'));
    }
  });

  it('uses a marker without a directional arrow when evolution is unchanged', async () => {
    const { svg, x, w } = await render('component A [.7, .5]\nevolve A .5 [Same stage]');
    expect(svg.querySelector('line.wardley-evolution')).toBeNull();
    const point = svg.querySelector('circle.wardley-evolution-position')!;
    expect(coord(point, 'cx')).toBeCloseTo(x+.5*w,6);
    expect(point.hasAttribute('marker-end')).toBe(false);
    expect(point.parentElement?.querySelector('title')?.textContent).toContain('Same stage');
  });

  it('uses declared ownership for coincident anchors and components', async () => {
    const { svg, x, w } = await render('anchor User [.6, .5]\ncomponent Service [.6, .5]\nevolve Service .8\nevolve User .2');
    const rows = Array.from(svg.querySelectorAll('.wardley-evolution'));
    expect(rows).toHaveLength(2);
    expect(coord(rows[0]!, 'x1')).toBeCloseTo(x+.5*w+48,6);
    expect(coord(rows[1]!, 'x1')).toBeCloseTo(x+.5*w-8,6);
  });

  it('keeps a compact guide clear of an anchor label near the bottom boundary', async () => {
    const { svg, x, w } = await render('anchor Partner [.01, .5]\nevolve Partner .504');
    const marker = svg.querySelector('.wardley-anchor > circle')!;
    const track = svg.querySelector('.wardley-evolution')!;
    expect(coord(track, 'x2')).toBeCloseTo(x+.504*w,6);
    expect(coord(track, 'y1')).toBeLessThan(coord(marker,'cy')-30);
    const guide = track.parentElement?.querySelector('.wardley-evolution-guide');
    expect(coord(guide!, 'y1')).toBeLessThan(coord(marker,'cy')-25);
  });
});
