import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import init, { parse_dsl, render_with_config } from '../pkg/xmermaid_wasm.js';
import {
  analyzeFlowchartForVisualEdit, applyVisualEdit, flowchartAstToGraph,
  serializeFlowchart, validateVisualEditResult,
} from '../src/editor/flowchart';
import type { FlowchartAst } from '../src/types/ast';

beforeAll(async () => { await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') }); });
const parse = (source: string) => JSON.parse(parse_dsl(source)) as FlowchartAst;
const options = { parseDsl: parse_dsl, renderDsl: (source: string) => render_with_config(source, null) };

it.each([
  ['<-->', 'arrow', 1, 'arrow', 'arrow'],
  ['o--o', 'line', 1, 'circle', 'circle'],
  ['x--x', 'line', 1, 'cross', 'cross'],
  ['o----x', 'line', 3, 'circle', 'cross'],
  ['--o', 'line', 1, undefined, 'circle'],
  ['x--', 'line', 1, 'cross', undefined],
  ['x--->', 'arrow', 2, 'cross', undefined],
  ['<--o', 'line', 1, 'arrow', 'circle'],
  ['<--', 'line', 1, 'arrow', 'arrow'],
  ['---->', 'arrow', 3, undefined, undefined],
  ['-----', 'line', 4, undefined, undefined],
  ['===>', 'thick', 2, undefined, 'arrow'],
  ['===', 'thick', 2, undefined, undefined],
  ['o===x', 'thick', 2, 'circle', 'cross'],
  ['-..-->', 'dotted', 2, undefined, 'arrow'],
  ['-..-', 'dotted', 1, undefined, undefined],
  ['<-.->', 'dotted', 1, 'arrow', 'arrow'],
  ['~~~', 'invisible', 1, undefined, undefined],
  ['-->', 'arrow', 1, undefined, undefined],
] as const)('writes %s after a real rename without dropping edge semantics', async (operator, style, min, start, end) => {
  const source = ['flowchart LR', 'subgraph Review[审查]', 'A[原始] '+operator+'|交接| B[收件]', 'end'].join('\n');
  const before = parse(source);
  const edge = before.edges[0];
  expect([edge.style, edge.min_length, edge.start_marker, edge.end_marker]).toEqual([style, min, start, end]);
  const analysis = await analyzeFlowchartForVisualEdit(source, options);
  expect(analysis.capability).toBe('editable');
  const edited = applyVisualEdit(analysis.model!, { type:'rename-node', nodeId:'A', label:'完成审核' });
  const saved = serializeFlowchart(edited);
  expect(parse(saved).edges).toEqual(before.edges);
  expect(parse(saved).subgraphs).toEqual(before.subgraphs);
  expect(parse(saved).nodes[0].label).toBe('完成审核');
  expect((await validateVisualEditResult(saved, options, edited)).status).toBe('applied');
});

it.each([
  ['A <--> B', 'A --> B'],
  ['A o--x B', 'A x--o B'],
  ['A --o B', 'A o-- B'],
  ['A -.-> B', 'A -.- B'],
  ['A ==> B', 'A == B'],
  ['A ----> B', 'A --> B'],
])('rejects save of %s if it has been rewritten as %s', async (valid, tampered) => {
  const source = 'flowchart LR\n'+valid;
  const original = flowchartAstToGraph(parse(source));
  const result = await validateVisualEditResult('flowchart LR\n'+tampered, options, original);
  expect(result).toMatchObject({ status:'blocked', model:null, diagnostics:[expect.objectContaining({code:'visual_roundtrip_failed'})] });
});

it('does not reinterpret a bare o/x destination, whitespace or a circle/cross inside a caption', async () => {
  const source = 'flowchart LR\nA -->|choose o or x| o\nA --- x\nx o--o A\nA -.- o B\nA ~~~ x B';
  const original = parse(source);
  expect(original.edges.map(e => [e.from,e.to,e.label,e.start_marker,e.end_marker])).toEqual([
    ['A','o','choose o or x',undefined,undefined], ['A','x',null,undefined,undefined],
    ['x','A',null,'circle','circle'], ['A','B',null,undefined,'circle'], ['A','B',null,undefined,'cross'],
  ]);
  const model = flowchartAstToGraph(original);
  const saved = serializeFlowchart(applyVisualEdit(model, {type:'rename-node',nodeId:'A',label:'保持两端'}));
  expect(parse(saved).edges).toEqual(original.edges);
});

it('keeps one ordered mixed-marker chain, internal and group-external edges after two edits', async () => {
  const source = 'flowchart LR\nS <--> REVIEW\nsubgraph REVIEW[审核]\nA[草稿] o--x|交接| B[检查] ----> C -.-> D\nend\nB x--o|来自组外| A\nREVIEW ==> T';
  const original = parse(source);
  let edited = applyVisualEdit(flowchartAstToGraph(original), {type:'rename-node',nodeId:'B',label:'已检查'});
  let saved = serializeFlowchart(edited);
  expect(parse(saved).edges).toEqual(original.edges);
  expect(parse(saved).subgraphs).toEqual(original.subgraphs);
  expect((await validateVisualEditResult(saved, options, edited)).status).toBe('applied');
  edited = applyVisualEdit(flowchartAstToGraph(parse(saved)), {type:'set-direction',direction:'RL'});
  saved = serializeFlowchart(edited);
  expect(parse(saved).edges).toEqual(original.edges);
  expect(parse(saved).direction).toBe('RL');
  expect((await validateVisualEditResult(saved, options, edited)).status).toBe('applied');
});
