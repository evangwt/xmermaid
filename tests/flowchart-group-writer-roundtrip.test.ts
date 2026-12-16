import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import init, { parse_dsl, render_with_config } from '../pkg/xmermaid_wasm.js';
import {
  analyzeFlowchartForVisualEdit, applyVisualEdit, flowchartAstToGraph,
  serializeFlowchart, validateVisualEditResult,
} from '../src/editor/flowchart';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async () => { await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });
const ast = (source: string) => JSON.parse(parse_dsl(source)) as FlowchartAst;
const options = { parseDsl: parse_dsl, renderDsl: (source: string) => render_with_config(source, null) };

it('preserves a compact declared group ID and the original global edge order through rename', async () => {
  const source = 'flowchart LR\nS[前站] -->|进框| R -->|出框| T[后站]\nsubgraph R[审核步骤]\nA[录入] --> B[复核]\nend';
  const analysis = await analyzeFlowchartForVisualEdit(source, options);
  expect(analysis.capability).toBe('editable');
  expect(analysis.model!.subgraphs[0]).toMatchObject({ id: 'R', title: '审核步骤' });
  const expected = applyVisualEdit(analysis.model!, { type: 'rename-node', nodeId: 'A', label: '录入新值' });
  const written = serializeFlowchart(expected);
  const result = await validateVisualEditResult(written, options, expected);
  expect(result.status).toBe('applied');
  expect(ast(written).subgraphs[0]).toMatchObject({ id: 'R', title: '审核步骤', nodes: ['A', 'B'] });
  expect(ast(written).nodes.map(n => n.id)).not.toContain('R');
  expect(ast(written).edges.map(e => [e.from, e.to, e.label])).toEqual(ast(source).edges.map(e => [e.from, e.to, e.label]));
});

it('keeps each nested relationship once in its authored scope, even when an outside edge connects two group members', async () => {
  const source = [
    'flowchart LR','S --> OUT',
    'subgraph OUT[父]', 'X --> Y','subgraph INNER[同标题]',
    'A -->|原始一| B','A -->|原始二| B','end','Y --> INNER','end',
    'B -->|刻意在组外声明| A','OUT --> NEXT',
    'subgraph NEXT[同标题]','D --> E','end','NEXT --> Z',
  ].join('\n');
  const start = ast(source);
  const edited = applyVisualEdit(flowchartAstToGraph(start), { type: 'rename-node', nodeId:'B', label:'新名称' });
  const written = serializeFlowchart(edited), end = ast(written);
  expect(end.subgraphs).toEqual(start.subgraphs);
  expect(end.edges).toEqual(start.edges);
  expect(end.nodes.find(n => n.id === 'B')?.label).toBe('新名称');
  expect((await validateVisualEditResult(written, options, edited)).status).toBe('applied');
  expect(ast(serializeFlowchart(flowchartAstToGraph(end))).edges).toEqual(start.edges);
});

it('does not let an accepted writeback silently change one ID when all displayed titles and ordinary nodes match', async () => {
  const source = 'flowchart TB\nsubgraph One[重复标题]\nA --> B\nend\nsubgraph Two[重复标题]\nC --> D\nend';
  const expected = flowchartAstToGraph(ast(source));
  const wrong = source.replace('subgraph One[','subgraph FalseOwner[');
  const result = await validateVisualEditResult(wrong, options, expected);
  expect(result).toMatchObject({ status:'blocked', model:null, diagnostics:[expect.objectContaining({code:'visual_roundtrip_failed'})] });
});

it('keeps group title characters and ownership through repeated node and edge edits', async () => {
  const source = 'flowchart TB\nS --> R\nsubgraph R[审核 &#91;A&#93; &#38; &#34;B&#34;]\nA --> B\nend\nR --> T';
  const model = flowchartAstToGraph(ast(source));
  const extended = applyVisualEdit(model, { type:'add-edge', from:'S', to:'T', label:'旁路' });
  const first = serializeFlowchart(extended);
  expect(ast(first).subgraphs[0]).toMatchObject({ id:'R', title:'审核 [A] & "B"', nodes:['A','B'] });
  expect((await validateVisualEditResult(first, options, extended)).status).toBe('applied');
  const reread = flowchartAstToGraph(ast(first));
  const pruned = applyVisualEdit(reread, { type:'remove-node', nodeId:'B' });
  const second = serializeFlowchart(pruned);
  expect(ast(second).subgraphs[0]).toMatchObject({ id:'R', title:'审核 [A] & "B"', nodes:['A'] });
  expect(ast(second).edges.map(e=>[e.from,e.to,e.label])).toEqual([
    ['S','R',null],['R','T',null],['S','T','旁路'],
  ]);
  expect((await validateVisualEditResult(second, options, pruned)).status).toBe('applied');
});

it('blocks changing where an edge is authored even when node sets and directional relations are identical', async () => {
  const source = 'flowchart LR\nsubgraph R[审查]\nA --> B\nend';
  const tampered = 'flowchart LR\nsubgraph R[审查]\nA\nB\nend\nA --> B';
  const a = ast(source), b = ast(tampered);
  expect(a.nodes).toEqual(b.nodes);
  expect(a.edges).toEqual(b.edges);
  expect(a.subgraphs[0]?.nodes).toEqual(b.subgraphs[0]?.nodes);
  expect((await validateVisualEditResult(tampered, options, flowchartAstToGraph(a))).status).toBe('blocked');
});
