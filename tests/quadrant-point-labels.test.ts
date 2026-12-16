
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const source = [
 'quadrantChart','title Reach and engagement of campaigns',
 'x-axis Low Reach --> High Reach','y-axis Low Engagement --> High Engagement',
 'quadrant-1 We should expand','quadrant-2 Need to promote','quadrant-3 Re-evaluate','quadrant-4 May be improved',
 'Campaign A: [0.9, 0.0] radius: 12',
 'Campaign B:::class1: [0.8, 0.1] color: #ff3300, radius: 10',
 'Campaign C: [0.7, 0.2] radius: 25, color: #00ff33, stroke-color: #10f0f0',
 'Campaign D: [0.6, 0.3] radius: 15, stroke-color: #00ff0f, stroke-width: 5px ,color: #ff33f0',
 'Campaign E:::class2: [0.5, 0.4]',
 'Campaign F:::class3: [0.4, 0.5] color: #0000ff',
 'classDef class1 color: #109060',
 'classDef class2 color: #908342, radius : 10, stroke-color: #310085, stroke-width: 10px',
 'classDef class3 color: #f00fff, radius : 10',
].join('\n');
const bytes=readFileSync('pkg/xmermaid_wasm_bg.wasm');
const render=async (dsl:string)=>new XMermaid({container:document.body}).renderToSVGElement(dsl,{theme:LIGHT_THEME,wasm:{wasmUrl:'https://127.0.0.1/wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}})}});
it('keeps the official point coordinates and binds a distinct label to each styled circle', async ()=>{
 const {svg}=await render(source);
 const points=[...svg.querySelectorAll('.quadrant-point')];
 expect(points).toHaveLength(6);
 expect(points.map(p=>[
  Number(p.getAttribute('cx')),Number(p.getAttribute('cy')),p.getAttribute('r'),p.querySelector('title')?.textContent,
 ])).toEqual([
  [418,444,'12','Campaign A'],[384,410,'10','Campaign B'],[350,376,'25','Campaign C'],
  [316,342,'15','Campaign D'],[282,308,'10','Campaign E'],[248,274,'10','Campaign F'],
 ]);
 const labels=[...svg.querySelectorAll('.quadrant-point-label')];
 expect(labels.map(x=>x.textContent)).toEqual(points.map(p=>p.querySelector('title')?.textContent));
 expect(labels.map(x=>x.getAttribute('data-point-index'))).toEqual(points.map((_,i)=>String(i)));
 const compact=labels.slice(3,5).map(x=>({x:Number(x.getAttribute('x')),y:Number(x.getAttribute('y'))}));
 expect(Math.abs(compact[0]!.x-compact[1]!.x)>=68||Math.abs(compact[0]!.y-compact[1]!.y)>=12).toBe(true);
});
it('does not place a physically oversized point label over another dot or clip it silently',async()=>{
 const long='A very long sample '.repeat(7).trim();
 const {svg}=await render('quadrantChart\n'+long+': [0.95, 0.95]\nClose by: [0.951, 0.951]');
 const label=svg.querySelector('.quadrant-point-label[data-point-index="0"]')!;
 expect(label.textContent).toContain(long);
 expect(label.closest('.quadrant-label-legend')).not.toBeNull();
 expect(label.getAttribute('data-point-index')).toBe('0');
 const dot=svg.querySelector('.quadrant-point');
 expect(dot?.getAttribute('cx')).toBe('435');
});

