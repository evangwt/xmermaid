import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')});});
it('preserves marker kinds, labels and fork/merge topology in editor roundtrip',()=>{
  const source=[
    'flowchart RL',
    'S@{ shape: small-circle, label: "开始<br/>说明" }',
    'F@{ shape: fork, label: "分叉" }',
    'J@{ shape: junction, label: "汇流" }',
    'K@{ shape: crossed-circle, label: "汇总" }',
    'T@{ shape: stop, label: "结束" }',
    'S --> F','F --> A & B','A & B --> J','J --> K --> T',
  ].join('\n');
  const graph=(code:string)=>flowchartAstToGraph(JSON.parse(parse_dsl(code)) as FlowchartAst);
  const initial=graph(source);
  expect(initial.nodes.slice(0,5).map(n=>[n.shape,n.label])).toEqual([
    ['small_start','开始\n说明'],['flow_fork_join','分叉'],['filled_junction','汇流'],
    ['crossed_summary','汇总'],['framed_stop','结束'],
  ]);
  const reparsed=graph(serializeFlowchart(initial));
  const byId=(nodes: typeof initial.nodes)=>Object.fromEntries(nodes.map(n=>[n.id,n]));
  expect(byId(reparsed.nodes)).toEqual(byId(initial.nodes));
  expect(reparsed.direction).toBe(initial.direction);
  expect(reparsed.edges).toEqual(initial.edges);
  expect(reparsed.subgraphs).toEqual(initial.subgraphs);
});

