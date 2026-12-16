import { expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const bytes = readFileSync('pkg/xmermaid_wasm_bg.wasm');
const fixture = ['erDiagram', '  DEPOT ||--o{ CART : stores', '  CART }o--|| BRANCH : is assigned to', '  BRANCH |o..|{ OPERATOR : 接受临时调度请求', '  OPERATOR }|..o| VEHICLE : may drive'].join('\n');
const render=async(code:string)=>(await new XMermaid({container:document.body}).renderToSVGElement(code, {
  theme:LIGHT_THEME,wasm:{wasmUrl:'https://127.0.0.1/local.wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}})},
})).svg;
function range(box:Element) {
  const [x,y,w,h]=['x','y','width','height'].map(k=>Number(box.getAttribute(k)));
  return [x,y,x!+w!,y!+h!] as const;
}
it('keeps the DEPOT–CART minimum and maximum physically visible without changing any relation', async()=>{
  const svg=await render(fixture);
  const edge=svg.querySelector('.edge[data-from="DEPOT"][data-to="CART"]')!;
  const circle=edge.querySelector('circle')!;
  const cx=Number(circle.getAttribute('cx')),cy=Number(circle.getAttribute('cy')),r=Number(circle.getAttribute('r'));
  const [x,y,x2,y2]=range(edge.querySelector(':scope > rect')!);
  expect(x2<cx-r||x>cx+r||y2<cy-r||y>cy+r).toBe(true);
  expect(edge.querySelector(':scope > text')?.textContent).toBe('stores');
  expect(edge.querySelector('[data-er-caption-leader]')).not.toBeNull();
  expect(svg.querySelectorAll('g.edge')).toHaveLength(4);
});
it('leaves a wide unambiguous inline Grid caption unchanged',async()=>{
  const svg=await render('---\nconfig:\n layout: grid\n grid:\n  columnGap: 160\n  placements:\n    DEPOT: { row: 1, column: 1 }\n    CART: { row: 1, column: 2 }\n---\nerDiagram\n DEPOT ||--o{ CART : stores');
  expect(svg.querySelector('[data-er-caption-leader]')).toBeNull();
  expect(svg.querySelector('g.edge text')?.textContent).toBe('stores');
});
it('preserves the whole relationship and reports when an oversized caption cannot move safely', async()=>{
  const long = '同一关系超长标签'.repeat(36);
  const source='erDiagram\n DEPOT ||--o{ CART : '+long;
  const x = new XMermaid({container:document.body});
  const r = await x.renderToSVGElement(source, {
    theme:LIGHT_THEME,wasm:{wasmUrl:'https://127.0.0.1/local.wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}})},
  });
  expect(r.svg.querySelector('g.edge text')?.textContent).toBe(long);
  expect(r.svg.querySelector('[data-er-caption-leader]')).toBeNull();
  expect(r.diagnostics).toContainEqual(expect.objectContaining({featureId:'er.caption-occlusion',severity:'warning'}));
});
