import { expect, it } from 'vitest';
import { expandFlowchartFrameTops, type FlowRailFrame } from '../src/renderer/flowchart-rail-inset';
import type { Bounds, LayoutNode, Point } from '../src/types';

const SVG = 'http://www.w3.org/2000/svg';
const frameBounds = { x: 232.64, y: 162, width: 336, height: 108 };
const node = (id: string, x: number, y: number): [string, LayoutNode] => [
  id, { id, shape: 'Rectangle', bounds: { x, y, width: 120, height: 40 }, center: { x: x + 60, y: y + 20 }, label: id },
];
const original = [
  '<rect x="232.64" y="162" width="336" height="108"/><text x="246.64" y="182">内组</text>',
  '<g class="edge" data-from="Y" data-to="R"><path d="M400 134 V159" stroke="navy"/></g>',
  '<g class="edge" data-from="B" data-to="A"><path d="M480 168 H320" stroke="navy"/>',
  '<rect x="364.14" y="160" width="88" height="16"/><title>由组外声明的回边</title>',
  '<text x="408.14" y="171"><tspan x="408.14" y="171">由组外声明的回边</tspan></text></g>',
].join('');

function scenario(options: {members?: string[]; foreign?: boolean; titleWidth?: number; y?: number; forked?: boolean; mark?: Bounds; unmeasurableMarker?: boolean; priorCaption?: boolean; child?: boolean} = {}) {
  const svg = document.createElementNS(SVG, 'svg');
  svg.setAttribute('viewBox', '0 0 1150 346');
  svg.innerHTML = (options.y ? original.replace('y="160"','y="'+options.y+'"') : original)
    + (options.foreign ? '<g class="edge" data-from="X" data-to="Z"><path d="M300 180 H460" stroke="navy"/></g>' : '')
    + (options.priorCaption ? '<g class="edge" data-from="Y" data-to="X"><path d="M340 190 H480" stroke="navy"/><rect x="364" y="179" width="88" height="16"/></g>' : '');
  const rect = svg.querySelector(':scope > rect') as SVGRectElement;
  const heading = svg.querySelector(':scope > text') as SVGTextElement;
  const label = svg.querySelector('[data-from="B"] > rect') as SVGRectElement;
  const caption = svg.querySelector('[data-from="B"] > text') as SVGTextElement;
  const Y = 168;
  const bind = (sel: string, length: number, at: (distance: number) => Point) => {
    const path = svg.querySelector(sel);
    if (path) Object.assign(path,{getTotalLength:()=>length,getPointAtLength:at});
  };
  bind('[data-from="Y"][data-to="R"] > path',24,d=>({x:400,y:134+d}));
  bind('[data-from="B"] > path',160,d=>({x:480-d,y:options.forked?185:Y}));
  bind('[data-from="X"] > path',160,d=>({x:300+d,y:180}));
  bind('[data-from="Y"][data-to="X"] > path',140,d=>({x:340+d,y:190}));
  if (options.mark || options.unmeasurableMarker) {
    const arrow=document.createElementNS(SVG,'polygon');
    Object.assign(arrow,{getBBox:()=>{
      if (options.unmeasurableMarker) throw new Error("marker is not in a paint tree");
      return options.mark;
    }});
    svg.querySelector('[data-from="Y"][data-to="R"]')?.append(arrow);
  }
  const frames: FlowRailFrame[] = [{ box:{id:'R',label:'内组',bounds:frameBounds,member_ids:options.members??['A','B']},
    rect,title:heading,titleWidth:options.titleWidth??66 }];
  if (options.child) {
    const child=document.createElementNS(SVG,'rect');
    for(const [key,value] of Object.entries({x:365,y:180,width:60,height:30})) child.setAttribute(key,String(value));
    svg.prepend(child);
    frames.push({box:{id:'CHILD',label:'旁框',bounds:{x:365,y:180,width:60,height:30},member_ids:['Z']},rect:child});
  }
  const nodes = new Map([node('A',250.64,194), node('B',430.64,194), node('Y',430.64,94),node('X',130,94),node('Z',590,194)]);
  const snapshot = () => ({
    pointers:[...svg.querySelectorAll('g > path, g > polygon')].map(e=>e.outerHTML),
    owner:svg.querySelector('[data-from="B"]')?.getAttribute('data-to'),
    captionText:caption.textContent,
    title:svg.querySelector('[data-from="B"] > title')?.textContent,
    frame:rect.outerHTML,
    frameTitle:heading.outerHTML,
    x:label.getAttribute('x'),
  });
  return { svg, frames, nodes, label, caption, snapshot };
}

it('moves a return caption just inside a frame that has a real incoming port, without moving any wire, frame, or text ownership',()=>{
  const {svg,frames,nodes,label,caption,snapshot}=scenario();
  const original=snapshot();
  expandFlowchartFrameTops(svg,frames,nodes);
  expect(Number(label.getAttribute('y'))).toBe(166);
  expect(Number(caption.getAttribute('y'))).toBe(177);
  expect(caption.querySelector('tspan')?.getAttribute('y')).toBe('177');
  expect(snapshot()).toEqual(original);
});

it.each([
  ['another shaft', {foreign:true}],
  ['another caption', {priorCaption:true}],
  ['the heading', {titleWidth:145}],
  ['a detached shaft', {forked:true}],
  ['a terminal decoration', {mark:{x:400,y:162,width:14,height:8}}],
  ['an unmeasurable terminal decoration', {unmeasurableMarker:true}],
  ['another frame border', {child:true}],
  ['an externally incident edge', {members:['Y','B']}],
  ['a caption that is too far outside for a small correction', {y:151}],
])('leaves every byte unchanged when the move would hit %s',(_,options)=>{
  const {svg,frames,nodes}=scenario(options);
  const before=svg.outerHTML;
  expandFlowchartFrameTops(svg,frames,nodes);
  expect(svg.outerHTML).toBe(before);
});
