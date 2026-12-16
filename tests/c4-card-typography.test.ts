import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const bytes=readFileSync('pkg/xmermaid_wasm_bg.wasm');
const renderer = new XMermaid({container: document.body});
const render=(code:string)=> renderer.renderToSVGElement(code,{
  theme: LIGHT_THEME,
  wasm: { wasmUrl:'https://127.0.0.1/local.wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}}) },
});

it('keeps complete words and exact full C4 card text as the accessible SVG title',async()=>{
 const r=await render('C4Context\n System(b, "Store", "Provides all of the Internet banking functionality and manages accounts and payments.")\n Person(a, "Staff")\n Rel(a,b,"calls")');
 const node=r.svg.querySelector('#node-b')!;
 const full=node.querySelector(':scope > title')!.textContent!;
 const tspans=Array.from(node.querySelectorAll('tspan')).map(n=>n.textContent);
 expect(tspans.join(' ').match(/[A-Za-z]+/g)).toEqual(full.match(/[A-Za-z]+/g));
 expect(node.hasAttribute('data-c4-node-caption-shortened')).toBe(false);
});

it('reports when a genuinely unfit word must use the full tooltip', async()=>{
 const token='A'.repeat(280);
 const r=await render('C4Context\n System(b, "Store", "'+token+'")\n Person(a, "Staff")\n Rel(a,b,"calls")');
 const node=r.svg.querySelector('#node-b')!;
 expect(node.querySelector(':scope > title')?.textContent).toContain(token);
 expect(node.querySelector(':scope > text')?.textContent).not.toContain(token);
 expect(r.diagnostics).toContainEqual(expect.objectContaining({featureId:'c4.node-caption-overflow',severity:'warning'}));
});
