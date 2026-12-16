import { readFileSync } from 'node:fs';
import { beforeAll, expect, it } from 'vitest';
import init, { parse_dsl, render_with_config } from '../pkg/xmermaid_wasm.js';
import {
  analyzeFlowchartForVisualEdit, applyVisualEdit, flowchartAstToGraph,
  serializeFlowchart, validateVisualEditResult,
} from '../src/editor/flowchart';
import { XMermaid } from '../src/xmermaid';
import type { FlowchartAst } from '../src/types/ast';

const bytes=readFileSync('pkg/xmermaid_wasm_bg.wasm');
beforeAll(async()=>{await init({module_or_path:bytes});});
const parse=(source:string)=>JSON.parse(parse_dsl(source)) as FlowchartAst;
const options={parseDsl:parse_dsl,renderDsl:(source:string)=>render_with_config(source,null)};
const source=[
  'flowchart LR','S[起点] --> OUT','subgraph OUT[同名]',
  'direction TB','A[草稿] --> B[检查]',
  'subgraph INNER[同名]','direction RL','K --> L','end','end',
  'OUT --> NEXT','subgraph NEXT[同名]','direction BT','C --> D','end','NEXT --> T',
].join('\n');

it('retains all declared nested and sibling directions with their group ids on a real visual rename', async() => {
  const before = parse(source);
  const result=await analyzeFlowchartForVisualEdit(source,options);
  expect(result.capability).toBe('editable');
  const expected=applyVisualEdit(result.model!,{type:'rename-node',nodeId:'A',label:'核准'});
  const written=serializeFlowchart(expected);
  expect(written.match(/direction [A-Z]+/g)).toEqual(['direction TB','direction RL','direction BT']);
  const after=parse(written);
  expect(after.subgraphs).toEqual(before.subgraphs);
  expect(after.subgraphs[0]).toMatchObject({id:'OUT',direction:'TB',subgraphs:[{id:'INNER',direction:'RL'}]});
  expect(after.subgraphs[1]).toMatchObject({id:'NEXT',direction:'BT'});
  expect(after.edges).toEqual(before.edges);
  expect((await validateVisualEditResult(written,options,expected)).status).toBe('applied');
});

it.each([
 ['dropped', source.replace('direction TB\n','')],
 ['reversed', source.replace('direction TB','direction BT')],
 ['moved to a same-title group', source.replace('direction RL','direction BT').replace('direction BT\nC','direction RL\nC')],
])('refuses a local direction that was %s with identical nodes and ordinary edges',async (_,changed)=>{
  const original=flowchartAstToGraph(parse(source));
  expect(parse(changed).edges).toEqual(parse(source).edges);
  expect(parse(changed).nodes).toEqual(parse(source).nodes);
  expect(await validateVisualEditResult(changed,options,original)).toMatchObject({
    status:'blocked',model:null,diagnostics:[expect.objectContaining({code:'visual_roundtrip_failed'})],
  });
});

it('retains a local declaration when the outer orientation changes, without inventing one in a sibling',async()=>{
  const dsl='flowchart LR\nsubgraph R[保存]\ndirection TD\nA --> B\nend\nsubgraph NO[默认]\nC --> D\nend';
  const start=flowchartAstToGraph(parse(dsl));
  const edited=applyVisualEdit(start,{type:'set-direction',direction:'RL'});
  const written=serializeFlowchart(edited);
  expect(written).toMatch(/^flowchart RL/);
  expect(written.match(/direction [A-Z]+/g)).toEqual(['direction TD']);
  expect((await validateVisualEditResult(written,options,edited)).status).toBe('applied');
});

it('reports in actual SVG rendering that preserved group directions are not yet applied to layout',async ()=>{
  const x=new XMermaid({container:document.body});
  const opts={wasm:{wasmUrl:'https://127.0.0.1/local.wasm',fetch:async()=>new Response(bytes,{headers:{'content-type':'application/wasm'}})}};
  const result=await x.renderToSVGElement(source,opts);
  expect(result.diagnostics).toContainEqual(expect.objectContaining({
    code:'layout_error',featureId:'flowchart.subgraph-direction',severity:'warning',
    message:expect.stringMatching(/OUT \(TB\).*INNER \(RL\)/),
  }));
  expect(result.diagnostics.find(d=>d.featureId==='flowchart.subgraph-direction')?.message).not.toContain('NEXT (BT)');
  expect(result.svg.querySelector('g.edge[data-from="A"][data-to="B"]')).not.toBeNull();
  const inherited=await x.renderToSVGElement('flowchart LR\nS --> C\nsubgraph NEXT[直接连到成员]\ndirection TB\nC --> D\nend',opts);
  expect(inherited.diagnostics).toContainEqual(expect.objectContaining({
    featureId:'flowchart.subgraph-direction-inherited',severity:'info',message:expect.stringContaining('NEXT (TB)'),
  }));
  const plain=await x.renderToSVGElement('flowchart LR\nsubgraph R[direction TB]\n%% direction TD\nA --> B\nend',opts);
  expect(plain.diagnostics).not.toContainEqual(expect.objectContaining({featureId:'flowchart.subgraph-direction'}));
});
