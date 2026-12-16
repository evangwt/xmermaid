import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});

it('preserves workshop shape semantics, directional edges and source captions in the visual editor',()=>{
  const source=[
    'flowchart BT',
    'A@{ shape: manual-file, label: "申请&#44; &#34;工单&#34;" }',
    'A -->|附上| B@{ shape: manual-input, label: "签发<br/>备案" }',
    'C@{ shape: processes, label: "复审" }',
    'D@{ shape: paper-tape, label: "归档" }',
    'B --> C --> D',
  ].join('\n');
  const graph=(code:string)=>flowchartAstToGraph(JSON.parse(parse_dsl(code)) as FlowchartAst);
  const initial=graph(source);
  expect(initial.nodes.map(n=>[n.shape,n.label])).toEqual([
    ['flipped_triangle','申请, "工单"'],['sloped_rectangle','签发\n备案'],['stacked_process','复审'],['paper_tape','归档'],
  ]);
  expect(graph(serializeFlowchart(initial))).toEqual(initial);
});

