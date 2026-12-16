import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{ await init({module_or_path:readFileSync('pkg/xmermaid_wasm_bg.wasm')}); });

it('edits and reparses all annotation roles and the accessible bolt caption without changing edges',()=>{
  const source=[
    'flowchart BT','S --> A -->|复查| B --> C --> D',
    'A@{ shape: comment, label: "审核&#44; 许可" }',
    'B@{ shape: brace-r, label: "收据<br/>签名" }',
    'C@{ shape: braces, label: "原「来源」" }',
    'D@{ shape: lightning-bolt, label: "链路&#34;一&#34;" }',
  ].join('\n');
  const graph=(s:string)=>flowchartAstToGraph(JSON.parse(parse_dsl(s)) as FlowchartAst);
  const g=graph(source);
  expect(g.nodes.map(n=>[n.shape,n.label])).toEqual([
    ['rect','S'],['brace_left','审核, 许可'],['brace_right','收据\n签名'],
    ['brace_pair','原「来源」'],['lightning_bolt','链路"一"'],
  ]);
  const changed={...g,nodes:g.nodes.map(n=>n.id==='C'?{...n,label:'原文\n补充 {范围}'}:n)};
  const saved=serializeFlowchart(changed);
  expect(saved).toContain('shape: braces');
  expect(saved).toContain('shape: bolt');
  expect(graph(saved)).toEqual(changed);
});
