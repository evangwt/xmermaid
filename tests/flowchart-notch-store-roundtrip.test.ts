import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});
it('roundtrips the notch and rails with original captions and relationship',()=>{
  const src='flowchart TB\nA@{ shape: odd, label: "前置&#44; &#34;审核&#34;" }\nB@{ shape: data-store, label: "报表<br/>存档" }\nA -->|提交| B';
  const first=flowchartAstToGraph(JSON.parse(parse_dsl(src)) as FlowchartAst);
  expect(first.nodes.map(n=>[n.shape,n.label])).toEqual([
    ['left_notched_rectangle','前置, "审核"'],['data_store','报表\n存档'],
  ]);
  expect(flowchartAstToGraph(JSON.parse(parse_dsl(serializeFlowchart(first))) as FlowchartAst)).toEqual(first);
});
