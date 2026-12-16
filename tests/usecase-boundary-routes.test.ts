import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import initWasmPackage, * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME, type CurveStyle } from '../src/types/theme';
import type { Point } from '../src/types/layout';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true, value: () => null,
  });
});

const source = `usecase-beta
direction LR
actor Visitor
actor Staff
systemBoundary Entry
 Visit("Check in")
 Confirm("Confirm booking")
end
systemBoundary Service
 Review("Review booking")
end
Visitor --> Visit
Visit ..> : include Confirm
Visitor --> Review
Staff --> Review`;

function points(path: string) {
  const tokens = path.trim().split(/\s+/);
  const out: Point[] = [];
  const mix = (a: Point, b: Point, t: number) => ({ x: a.x + (b.x-a.x)*t, y: a.y+(b.y-a.y)*t });
  let i = 0;
  const point = () => ({ x: Number(tokens[i++]), y: Number(tokens[i++]) });
  while (i < tokens.length) {
    const prev = out.at(-1)!;
    const cmd = tokens[i++];
    if (cmd === 'M' || cmd === 'L') out.push(point());
    else if (cmd === 'H') out.push({ ...prev, x: Number(tokens[i++]) });
    else if (cmd === 'V') out.push({ ...prev, y: Number(tokens[i++]) });
    else if (cmd === 'C' || cmd === 'Q') {
      const a = point(), b = point(), c = cmd === 'C' ? point() : undefined;
      for (let j=1; j<=64; j++) {
        const t=j/64;
        const p=mix(mix(prev,a,t),mix(a,b,t),t);
        out.push(c ? mix(p,mix(mix(a,b,t),mix(b,c,t),t),t) : p);
      }
    } else throw new Error('Unexpected SVG command: ' + cmd);
  }
  return out.flatMap((b,index) => {
    if (!index) return [b];
    const a=out[index-1], count=Math.max(1,Math.ceil(Math.hypot(b.x-a.x,b.y-a.y)));
    return Array.from({length:count},(_,i)=>mix(a,b,(i+1)/count));
  });
}

function inside(p: Point, frame: Element, inset = 2) {
  const [x,y,w,h]=['x','y','width','height'].map(name=>Number(frame.getAttribute(name)));
  return p.x > x+inset && p.x < x+w-inset && p.y > y+inset && p.y < y+h-inset;
}

async function render(curveStyle: CurveStyle, md=source) {
  return (await new XMermaid({ container: document.createElement('div') })
    .renderToSVGElement(md, { theme: { ...LIGHT_THEME, curveStyle } })).svg;
}

it.each(['bezier','straight','step'] as const)('never routes Visitor → Review through the unrelated Entry system (%s)', async style => {
  const svg=await render(style);
  const entry=svg.querySelector('[data-usecase-boundary="Entry"]')!;
  const service=svg.querySelector('[data-usecase-boundary="Service"]')!;
  const edge=(from: string,to: string)=>svg.querySelector(`g.edge[data-from="${from}"][data-to="${to}"]`)!;
  const shaft=(from: string,to: string)=>points(edge(from,to).querySelector('path')!.getAttribute('d')!);
  const crossing=shaft('Visitor','Review');
  expect(crossing.filter(p=>inside(p,entry)), 'A nonparticipant system cannot be traversed').toHaveLength(0);
  expect(crossing.some(p=>inside(p,service)), 'The relationship must still enter its destination system').toBe(true);
  expect(shaft('Visitor','Visit').some(p=>inside(p,entry)), 'Owned system boundary is traversable').toBe(true);
  expect(edge('Visitor','Review').querySelector('polygon')).not.toBeNull();
  if (style === 'bezier') {
    const staff = svg.querySelector('[id="node-Staff"] [data-usecase-actor-glyph] > rect')!;
    expect(shaft('Staff','Review')[0].x).toBe(Number(staff.getAttribute('x')) + Number(staff.getAttribute('width')));
  }
  expect(edge('Visit','Confirm').querySelector('[data-usecase-dependency-arrow] line')).not.toBeNull();
  expect(edge('Visit','Confirm').textContent).toContain('«include»');
});
