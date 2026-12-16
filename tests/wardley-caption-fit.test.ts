import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

describe('native Wardley component captions', () => {
  beforeAll(async () => {
    __setWasmModuleLoaderForTests(async () => {
      const module = await import('../pkg/xmermaid_wasm.js');
      await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
      return module;
    });
  });

  async function render(body: string) {
    const engine = new XMermaid({ container: document.createElement('div') });
    const { svg } = await engine.renderToSVGElement('wardley-beta\n'+body);
    const components = Array.from(svg.querySelectorAll('.wardley-component'));
    const plot=svg.querySelector('.wardley-plot')!;
    return { svg, components, plot };
  }
  const coord = (node: Element, attr: string) => Number(node.getAttribute(attr));
  const rect = (group: Element) => group.querySelector('rect')!;
  const title = (group: Element) => group.querySelector('title')!.textContent;
  const caption = (group: Element) => group.querySelector('text')!;
  const center = (shape: Element) => coord(shape,'x')+coord(shape,'width')/2;
  const right = (shape: Element) => coord(shape,'x')+coord(shape,'width');

  it('expands the official long name without moving its coordinates', async () => {
    const { plot, components } = await render('component real-time processing [0.55,0.40]\ncomponent end-user [0.90,0.95]\nend-user -> real-time processing');
    const name = components[0]!, box = rect(name);
    expect(coord(box,'width')).toBeGreaterThan(138);
    expect(center(box)).toBeCloseTo(coord(plot,'x')+.40*coord(plot,'width'),6);
    expect(caption(name).textContent).toBe(title(name));
    expect(coord(rect(components[1]!),'width')).toBe(96);
  });

  it('shares the actual widened outline with incoming, outgoing, and evolution ports', async () => {
    const name='交易系统区域性数据归档主线';
    const { plot, components, svg } = await render([
      'component 起点 [.55,.13]','component '+name+' [.55,.50]','component 终点 [.55,.89]',
      '起点 -> '+name, name+' -> 终点','evolve '+name+' .93',
    ].join('\n'));
    const box = rect(components[1]!);
    const [incoming,outgoing] = Array.from(svg.querySelectorAll('.wardley-dependency'));
    const evolve = svg.querySelector('.wardley-evolution')!;
    expect(coord(box,'width')).toBeGreaterThan(130);
    expect(coord(incoming!,'x2')).toBeCloseTo(coord(box,'x'),6);
    expect(coord(outgoing!,'x1')).toBeCloseTo(right(box),6);
    expect(coord(evolve,'x1')).toBeCloseTo(right(box),6);
    expect(coord(evolve,'x2')).toBeCloseTo(coord(plot,'x')+.93*coord(plot,'width'),6);
  });

  it('wraps near another long name rather than making the two boxes overlap', async () => {
    const { components } = await render('component 产品域紧密耦合治理节点 [.6,.42]\ncomponent 供应服务全域跨区同步 [.6,.57]');
    const [a,b] = components;
    expect(caption(a!).querySelectorAll('tspan').length).toBeGreaterThan(1);
    expect(caption(b!).querySelectorAll('tspan').length).toBeGreaterThan(1);
    expect(right(rect(a!))).toBeLessThan(coord(rect(b!),'x'));
  });

  it('does not ellipsize a label that fits when neighbouring rows prevent growth', async () => {
    const { components } = await render('component Ledger [.30,.20]\ncomponent Tax tables [.22,.12]\ncomponent Card networks [.14,.08]');
    const card = components.at(-1)!;
    expect(coord(rect(card),'width')).toBe(96);
    expect(coord(rect(card),'height')).toBe(32);
    expect(caption(card).textContent).toBe('Card networks');
    expect(card.hasAttribute('aria-label')).toBe(false);
  });

  it('fits a very long name at the right bottom, keeping the full accessible text', async () => {
    const name='供应链重复样例'.repeat(13);
    const { components, svg, plot } = await render('component '+name+' [.02,1]');
    const a = components[0]!, box = rect(a);
    expect(right(box)).toBeLessThan(Number(svg.getAttribute('width')));
    expect(center(box)).toBeCloseTo(coord(plot,'x')+coord(plot,'width'),6);
    expect(caption(a).textContent).toMatch(/…$/);
    expect(title(a)).toBe(name);
    expect(a.getAttribute('aria-label')).toBe(name);
  });

  it('honors pre-authored line breaks and keeps the real near edge for short evolution guides', async () => {
    const name='第一层<br/>第二层<br/>第三层';
    const { components, svg } = await render('component '+name+' [.50,.50]\nevolve '+name+' .51 [确认]');
    const a = components[0]!, shape = rect(a);
    expect(Array.from(caption(a).querySelectorAll('tspan'),row=>row.textContent)).toEqual(['第一层','第二层','第三层']);
    expect(coord(shape,'height')).toBeGreaterThan(32);
    const guide = svg.querySelector('.wardley-evolution-guide')!;
    expect(coord(guide,'y1')).toBeCloseTo(coord(shape,'y')+coord(shape,'height'),6);
  });
});
