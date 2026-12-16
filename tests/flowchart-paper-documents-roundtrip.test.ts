import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});

it('preserves paper shape kinds, labels, and edge ownership through the flowchart editor',()=>{
  const source=[
    'flowchart BT',
    'A@{ shape: document, label: "申请&#44; &#34;工单&#34;" }',
    'A -->|附上| B@{ shape: lined-document, label: "签发<br/>备案" }',
    'C@{ shape: st-doc, label: "附录" }',
    'D@{ shape: tagged-document, label: "归档" }',
    'B --> C --> D',
  ].join('\n');
  const graph=(code:string)=>flowchartAstToGraph(JSON.parse(parse_dsl(code)) as FlowchartAst);
  const initial=graph(source);
  expect(initial.nodes.map(n=>[n.shape,n.label])).toEqual([
    ['document','申请, "工单"'],['lined_document','签发\n备案'],['stacked_document','附录'],['tagged_document','归档'],
  ]);
  expect(graph(serializeFlowchart(initial))).toEqual(initial);
});

