import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});
it('roundtrips the device roles and long captions without using the older database shape',()=>{
  const source=[
    'flowchart BT','A@{ shape: half-rounded-rectangle, label: "等待&#44; &#34;信号&#34;" }',
    'B@{ shape: das, label: "读取<br/>复盘" }','C@{ shape: disk, label: "磁盘" }',
    'D@{ shape: display, label: "显示" }','A -->|确认| B --> C --> D',
  ].join('\n');
  const graph=(s:string)=>flowchartAstToGraph(JSON.parse(parse_dsl(s)) as FlowchartAst);
  const initial=graph(source);
  expect(initial.nodes.map(n=>[n.shape,n.label])).toEqual([
    ['delay_cap','等待, "信号"'],['direct_storage','读取\n复盘'],['lined_disk','磁盘'],['curved_display','显示'],
  ]);
  expect(graph(serializeFlowchart(initial))).toEqual(initial);
});

