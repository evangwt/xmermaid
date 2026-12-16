import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';
import { flowOutlinePort, truncateAtBounds } from '../src/renderer/edge';

beforeAll(async () => { await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });

it('roundtrips text and all card aliases with their captions, nodes and links', () => {
  for (const alias of ['notch-rect', 'card', 'notched-rectangle']) {
    const source = 'flowchart BT\nA --> B\nA@{ shape: text, label: "原始派发&#44; &#34;审核&#34;" }\nB@{ shape: '+alias+', label: "专用<br/>工单" }\nB -->|接收| Z';
    const original = flowchartAstToGraph(JSON.parse(parse_dsl(source)) as FlowchartAst);
    expect(original.nodes.map(n => [n.shape, n.label])).toEqual([
      ['text_block', '原始派发, "审核"'], ['card', '专用\n工单'], ['rect', 'Z'],
    ]);
    const saved = serializeFlowchart(original);
    expect(flowchartAstToGraph(JSON.parse(parse_dsl(saved)) as FlowchartAst)).toEqual(original);
  }
});

it('uses the painted diagonal, not the missing square corner, as a port', () => {
  const bounds = { x: 10, y: 20, width: 80, height: 80 };
  const cutCorner = { x: 10, y: 20 };
  const center = { x: 50, y: 60 };
  const cutPort = { x: 16, y: 26 };
  expect(flowOutlinePort(bounds, 'Card', cutCorner)).toEqual(cutPort);
  expect(truncateAtBounds(cutCorner, center, bounds, 0, 'Card')).toEqual(cutPort);
  expect(truncateAtBounds(cutCorner, center, bounds, 0, 'TextBlock')).toEqual(cutCorner);
});
