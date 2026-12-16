import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async () => { await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });

it('saves four separate framed nodes with their labels and directed relationships', () => {
  const raw = 'flowchart TB\nA -->|复核| B\nA@{ shape: lined-process, label: "审批&#44; 正式" }\nB@{ shape: div-proc, label: "批次<br/>确认" }\nB --> C@{ shape: window-pane, label: "内部存储" }\nC --> D@{ shape: tagged-rectangle, label: "记录" }';
  const original = flowchartAstToGraph(JSON.parse(parse_dsl(raw)) as FlowchartAst);
  expect(original.nodes.map(n => n.shape)).toEqual(['lined_process','divided_process','window_pane','tagged_process']);
  expect(flowchartAstToGraph(JSON.parse(parse_dsl(serializeFlowchart(original))) as FlowchartAst)).toEqual(original);
});
