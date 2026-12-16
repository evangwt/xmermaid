import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async () => { await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });
it('preserves distinct industrial shapes, comments and flow on reparse', () => {
  const source = [
    'flowchart BT',
    'A@{ shape: collate, label: "归并&#44; &#34;校对&#34;" }',
    'B@{ shape: extract, label: "提取<br/>记录" }',
    'C@{ shape: notched-pentagon, label: "控制循环" }',
    'D@{ shape: bow-tie-rectangle, label: "留存" }',
    'A -->|确认| B --> C --> D',
  ].join('\n');
  const graph = (s: string) => flowchartAstToGraph(JSON.parse(parse_dsl(s)) as FlowchartAst);
  const first = graph(source);
  expect(first.nodes.map(n => [n.shape, n.label])).toEqual([
    ['collate_hourglass', '归并, "校对"'], ['extract_triangle', '提取\n记录'], ['loop_limit', '控制循环'], ['stored_data', '留存'],
  ]);
  expect(graph(serializeFlowchart(first))).toEqual(first);
});
