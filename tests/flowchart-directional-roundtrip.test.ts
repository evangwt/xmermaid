import { readFileSync } from 'node:fs';
import { beforeAll, it, expect } from 'vitest';
import init, { parse_dsl } from '../pkg/xmermaid_wasm.js';
import { flowchartAstToGraph, serializeFlowchart } from '../src/index';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async()=>{ await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });
it('roundtrips both directional shapes without dropping their labels or roles', () => {
  const source = 'flowchart LR\nA --> B\nA@{ shape: lean-l, label: "Left&#44; &#34;A&#34;" }\nB@{ shape: trap-t, label: "人工复核<br/>保留" }';
  const model = flowchartAstToGraph(JSON.parse(parse_dsl(source)) as FlowchartAst);
  expect(model.nodes.map(node=>[node.shape,node.label])).toEqual([
    ['parallelogram_left','Left, "A"'],['trapezoid_top','人工复核\n保留'],
  ]);
  const text = serializeFlowchart(model);
  const again = flowchartAstToGraph(JSON.parse(parse_dsl(text)) as FlowchartAst);
  expect(again).toEqual(model);
});
