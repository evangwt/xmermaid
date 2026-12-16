
import { readFileSync } from 'node:fs';
import { XMermaid } from '../src/xmermaid';
import { expect, it } from 'vitest';

const bin=readFileSync('pkg/xmermaid_wasm_bg.wasm');
const svgFor=(input:string)=>new XMermaid({container:document.body}).renderToSVGElement(input,{
  wasm:{wasmUrl:'https://127.0.0.1/local.wasm',fetch: async()=>new Response(bin,{headers:{'content-type':'application/wasm'}})},
});
const er='---\nconfig:\n  layout: grid\n  grid:\n   columnGap: 150\n   rowGap: 100\n   placements:\n    CUSTOMER: { row: 1, column: 1 }\n    ORDER: { row: 1, column: 2 }\n    PAYMENT: { row: 2, column: 2 }\n    LINE_ITEM: { row: 1, column: 3 }\n---\nerDiagram\n  CUSTOMER ||--o{ ORDER : places\n  ORDER ||--|{ LINE_ITEM : contains\n  ORDER ||--o| PAYMENT : has';
const box=(svg:SVGSVGElement,id:string)=>{
  const r=svg.querySelector('#node-'+id+' rect')!;
  const a=Object.fromEntries(['x','y','width','height'].map(key=>[key,Number(r.getAttribute(key))]));
  return {x:a.x!,y:a.y!,w:a.width!,h:a.height!};
};
it('places the four authored ER entities in requested rows/columns without losing cardinality or edge labels',async()=>{
 const {svg}=await svgFor(er), old=(await svgFor('erDiagram'+er.split('erDiagram')[1])).svg;
 expect(svg.getAttribute('data-xmermaid-layout')).toBe('grid');
 const c=box(svg,'CUSTOMER'),o=box(svg,'ORDER'),pay=box(svg,'PAYMENT'),line=box(svg,'LINE_ITEM');
 expect(c.y).toBe(o.y);expect(o.y).toBe(line.y);expect(pay.x).toBe(o.x);
 expect(o.x-(c.x+c.w)).toBeGreaterThanOrEqual(150);expect(line.x-(o.x+o.w)).toBeGreaterThanOrEqual(150);
 expect(pay.y-o.y-o.h).toBeGreaterThanOrEqual(100);
 const semantic=(el:SVGSVGElement)=>[...el.querySelectorAll('g.edge')].map(x=>[x.getAttribute('data-from'),x.getAttribute('data-to'),x.textContent,[...x.querySelectorAll('polygon,circle,path,line,polyline')].map(m=>m.getAttribute('class')).filter(Boolean)]);
 expect(semantic(svg)).toEqual(semantic(old));
 expect(svg.outerHTML).not.toBe(old.outerHTML);
});
it('denies unsupported grid requests clearly instead of returning an ordinary graph as a successful layout',async()=>{
 const unresolved=er.replace('    PAYMENT: { row: 2, column: 2 }\n','');
 await expect(svgFor(unresolved)).rejects.toMatchObject({diagnostics:[expect.objectContaining({featureId:'grid.layout',severity:'error'})]});
 const nested='---\nconfig:\n  layout: grid\n  grid:\n    placements:\n      G: { row: 1, column: 1 }\n      A: { row: 2, column: 1 }\n      B: { row: 2, column: 2 }\n---\nflowchart TB\n  subgraph G\n    A --> B\n  end';
 await expect(svgFor(nested)).rejects.toMatchObject({diagnostics:[expect.objectContaining({featureId:'grid.layout'})]});
});
it('does not mistake ordinary labels for grid config and honors explicit sparse signed tracks',async()=>{
 const plain='flowchart LR\n  A["layout: grid"] --> B["layout: grid"]';
 expect((await svgFor(plain)).svg.getAttribute('data-xmermaid-layout')).toBeNull();
 const diagram=(coordinates:string)=>'---\nconfig:\n  layout: grid\n  grid:\n    placements:\n'+coordinates+'\n---\nflowchart TB\n  A --> B';
 const s=(await svgFor(diagram('      A: { row: -6, column: 0 }\n      B: { row: 100, column: 0 }'))).svg;
 const n=(await svgFor(diagram('      A: { row: 1, column: 1 }\n      B: { row: 2, column: 1 }'))).svg;
 expect(box(s,'A')).toEqual(box(n,'A'));expect(box(s,'B')).toEqual(box(n,'B'));expect(box(s,'A').x).toBe(box(s,'B').x);
});

