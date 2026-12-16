import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import init, { parse_dsl, render } from '../pkg/xmermaid_wasm.js';
import type { LayoutNode } from '../src/types/layout';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});
it('exposes use-case adornments as browser-readable records in the real WASM render API',()=>{
  const source='usecase-beta\nactor A("Broker")@{ type: hollow, business: true } <<Staff>>\nB("Quote")@{ business: true } <<Core>>\nA --> B';
  const original=JSON.parse(parse_dsl(source));
  const result=render(source);
  const nodes=result.nodes as LayoutNode[];
  expect(nodes[0].usecase).not.toBeInstanceOf(Map);
  expect(nodes[0].usecase).toEqual({hollow:true,business:true,stereotype:'Staff',stereotype_lines:['«Staff»']});
  expect(nodes[1].usecase?.stereotype_lines).toEqual(['«Core»']);
  expect(nodes.map(n=>[n.id,n.label])).toEqual(original.nodes.map((n:{id:string;label:string})=>[n.id,n.label]));
  expect(result.edges.map((e:{from:string;to:string})=>[e.from,e.to])).toEqual([['A','B']]);
});
