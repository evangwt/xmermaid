
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const bytes=readFileSync('pkg/xmermaid_wasm_bg.wasm');
const svgFor=async(ds:string)=>(await new XMermaid({container:document.body}).renderToSVGElement(ds,{
  theme:LIGHT_THEME,wasm:{wasmUrl:'https://127.0.0.1/local.wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}})},
})).svg;
const cases=[
 ['||--o{','1','0..*',['bar','bar'],['circle','fork']],
 ['}o--||','0..*','1',['circle','fork'],['bar','bar']],
 ['|o..|{','0..1','1..*',['circle','bar'],['bar','fork']],
 ['}|..o|','1..*','0..1',['bar','fork'],['circle','bar']],
] as const;
const directions = { LR: [[1, 1], [1, 2]], RL: [[1, 2], [1, 1]], TB: [[1, 1], [2, 1]], BT: [[2, 1], [1, 1]] } as const;
function fixture(direction: keyof typeof directions | 'default', edgeSpec: string): string {
  const edge = 'erDiagram\n  DEPOT ' + edgeSpec + ' CART : stores';
  if (direction === 'default') return edge;
  const [[r1,c1],[r2,c2]] = directions[direction];
  return ['---','config:', '  layout: grid', '  grid:', '    placements:',
    '      DEPOT: { row: '+r1+', column: '+c1+' }',
    '      CART: { row: '+r2+', column: '+c2+' }', '---', edge].join('\n');
}
for (const direction of ['default','LR','RL','TB','BT'] as const) {
 it('draws both actual crow foot glyphs by entity ID in '+direction,async()=>{
  for(const [edgeSpec,left,right,leftSymbols,rightSymbols] of cases){
   const svg=await svgFor(fixture(direction, edgeSpec));
   const edge=svg.querySelector('g.edge')!;
   expect(edge.getAttribute('data-from')).toBe('DEPOT');expect(edge.getAttribute('data-to')).toBe('CART');
   expect(edge.querySelector('text')?.textContent).toBe('stores');
   const source=edge.querySelector('g[data-er-end="source"]')!,target=edge.querySelector('g[data-er-end="target"]')!;
   expect(source?.getAttribute('data-er-cardinality')).toBe(left);
   expect(target?.getAttribute('data-er-cardinality')).toBe(right);
   const read=(g:Element)=>[...g.children].map(n=>n.getAttribute('data-er-symbol')).sort();
   expect(read(source)).toEqual([...leftSymbols].sort());expect(read(target)).toEqual([...rightSymbols].sort());
   for (const [g,name] of [[source,'DEPOT'],[target,'CART']] as const) {
    const [ax,ay]=[Number(g.getAttribute('data-center-x')),Number(g.getAttribute('data-center-y'))];
    const card=(kind:string)=>svg.querySelector('#node-'+kind+' rect')!;
    const pt=(el:Element)=>[Number(el.getAttribute('x'))+Number(el.getAttribute('width'))/2,Number(el.getAttribute('y'))+Number(el.getAttribute('height'))/2];
    const a=pt(card(name)), b=pt(card(name==='DEPOT'?'CART':'DEPOT'));
    expect(Math.hypot(a[0]!-ax,a[1]!-ay)).toBeLessThan(Math.hypot(b[0]!-ax,b[1]!-ay));
   }
   if(edgeSpec.includes('..'))expect(edge.querySelector('path')?.getAttribute('stroke-dasharray')).toBeTruthy();
  }
 });
}
it('does not inject cardinality glyphs into ordinary dependency or flowchart arrows', async()=>{
 const svg=await svgFor('flowchart LR\nA --> B');
 expect(svg.querySelector('[data-er-end]')).toBeNull();
});

