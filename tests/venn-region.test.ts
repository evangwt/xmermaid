
import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import initWasm, { render_with_config } from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const source = 'venn-beta\n  title What makes a good feature\n  set Desirable\n  set Feasible\n  set Viable\n  union Desirable,Feasible["Buildable"]\n  union Feasible,Viable["Sustainable"]\n  union Desirable,Viable["Marketable"]\n  union Desirable,Feasible,Viable["Ship it"]';
const truth: Record<string, string[]> = {
 Desirable: ['Desirable'], Feasible: ['Feasible'], Viable: ['Viable'],
 Buildable: ['Desirable','Feasible'], Sustainable: ['Feasible','Viable'],
 Marketable: ['Desirable','Viable'],'Ship it': ['Desirable','Feasible','Viable'],
};
const wasmBytes = readFileSync('pkg/xmermaid_wasm_bg.wasm');
beforeAll(async () => {
 await initWasm({module_or_path: wasmBytes});
});

it('preserves union identity across the Rust, Wasm, and TypeScript boundary', () => {
 const layout = render_with_config(source,null) as {venn:{unions:{label:string,member_ids:string[]}[]}};
 expect(layout.venn.unions.map(u=>u.member_ids)).toEqual([truth.Buildable,truth.Sustainable,truth.Marketable,truth['Ship it']]);
});

const draw = async (dsl:string) => {
 const x = new XMermaid({container:document.body});
 return (await x.renderToSVGElement(dsl,{theme:LIGHT_THEME,wasm:{wasmUrl:'https://127.0.0.1/mock.wasm', fetch:async()=>new Response(wasmBytes,{headers:{'content-type':'application/wasm'}})}})).svg;
};
it('anchors all seven official labels within their named circle regions instead of moving unrelated labels',async()=>{
 const svg=await draw(source), circles=[...svg.querySelectorAll('.venn-set circle')];
 const labels=[...svg.querySelectorAll('.venn-set-label,.venn-union-label')];
 const ids=['Desirable','Feasible','Viable'];
 expect(labels.map(l=>l.textContent)).toEqual(Object.keys(truth));
 for(const s of labels){
  const x=Number(s.getAttribute('x')),y=Number(s.getAttribute('y'));
  const members=circles.flatMap((c,i)=>{
   const cx=Number(c.getAttribute('cx')),cy=Number(c.getAttribute('cy')),r=Number(c.getAttribute('r'));
   return Math.hypot(x-cx,y-cy) < r ? [ids[i]!] : [];
  });
  expect(members,s.textContent??'').toEqual(truth[s.textContent??'']);
 }
});

it('does not paint a physically oversized label over an unrelated intersection',async()=>{
 const long = 'Long by design — '+('Long phrase '.repeat(17)).trim();
 const svg=await draw('venn-beta\nset A["Alpha"]\nset B["Beta"]\nunion A,B["'+long+'"]');
 const label=[...svg.querySelectorAll('.venn-union-label')][0];
 expect(label).not.toBeUndefined();
 expect(label?.closest('.venn-legend')).not.toBeNull();
 expect(label?.textContent).toContain(long);
 expect(label?.getAttribute('data-member-ids')).toBe('A B');
});

