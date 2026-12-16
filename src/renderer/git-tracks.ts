import type { GitGraphLayout, LayoutEdge, Point } from '../types/layout';
import type { RenderTheme } from '../types/theme';

const NS = 'http://www.w3.org/2000/svg';
const LIGHT = ['#394956', '#6744c0', '#15776c', '#b64b40', '#315dba', '#8a5b15', '#9a387c'];
const DARK = ['#b9c8d6', '#b49aff', '#62d1bd', '#f99587', '#8aafff', '#f0bf70', '#e98dcb'];

function make<K extends keyof SVGElementTagNameMap>(
  tag: K, attrs: Record<string, string | number>,
): SVGElementTagNameMap[K] {
  const node = document.createElementNS(NS, tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  return node;
}

function darkBackground(color: string): boolean {
  const hex = /^#([0-9a-f]{6})$/i.exec(color)?.[1];
  if (!hex) return false;
  const channel = (start: number) => parseInt(hex.slice(start, start + 2), 16);
  return .2126 * channel(0) + .7152 * channel(2) + .0722 * channel(4) < 128;
}

export function renderGitTracks(
  svg: SVGSVGElement, chart: GitGraphLayout, edges: LayoutEdge[], theme: RenderTheme,
  measure: (text: string, size: number, weight: number) => number,
  wrap: (text: string, width: number, measure: (text: string) => number) => string[],
): void {
  const size = Math.max(13, theme.fontSize), gap = size + 3, padding = 24;
  const horizontal = chart.orientation === 'LR';
  const ink = darkBackground(theme.colors.background) ? DARK : LIGHT;
  const color = (branch: number) => ink[branch % ink.length]!;
  const textWidth = (s: string) => Math.max(measure(s, size, 550), Array.from(s).length * size * .52) * 1.08;
  const branchNames = chart.branches.map(s => wrap(s, 126, textWidth));
  const branchWidth = Math.max(72, ...branchNames.flatMap(lines => lines.map(textWidth)));
  const active = [...new Set(chart.commits.map(c=>c.branch))].sort((a, b) => a - b);
  const rows = chart.commits.map((c, i) => {
    const lines = wrap(c.copied ? `pick ${c.copied}` : c.name, horizontal ? 148 : 124, textWidth);
    const flags = c.mainline ? `parent ${c.mainline}` : c.tag;
    const annotation = flags ? wrap(flags, horizontal ? 148 : 124, textWidth) : [];
    return { ...c, lines, annotation, index: i, time: 0, lane: 0 };
  });
  const byId = new Map(rows.map(c=>[c.id,c]));
  const widest = Math.max(74, ...rows.flatMap(c=>[...c.lines,...c.annotation].map(textWidth)));
  const heightLines = Math.max(...rows.map(c=>c.lines.length+c.annotation.length), ...branchNames.map(b=>b.length),1);
  const lanePitch = horizontal ? Math.max(62, heightLines * gap + 36) : Math.max(97, widest + 25, branchWidth + 19);
  const firstLane = horizontal ? padding + (heightLines + 1) * gap : padding + 27;
  const levels = new Map(active.map((branch, i) => [branch, firstLane + i * lanePitch]));
  for (const c of rows) c.lane = levels.get(c.branch)!;
  const forkSpread = new Map<string, number>();
  for (const e of edges) {
    const a=byId.get(e.from),b=byId.get(e.to);
    if(e.geometry_version===3&&a&&b)forkSpread.set(a.id,Math.max(forkSpread.get(a.id)??0,Math.abs(a.lane-b.lane)));
  }
  const firstTime = horizontal ? padding + branchWidth + 22 : padding + Math.max(32, ...branchNames.map(n=>n.length*gap+13));
  let t = firstTime;
  for (const [i,c] of rows.entries()) {
    if (i > 0) {
      const prev=rows[i-1]!;
      const previousWidth = Math.max(...prev.lines.map(textWidth), ...prev.annotation.map(textWidth), 0);
      const currentWidth = Math.max(...c.lines.map(textWidth), ...c.annotation.map(textWidth), 0);
      const normal = horizontal ? Math.max(85, 31 + (previousWidth + currentWidth) / 2) : Math.max(68, heightLines * gap + 18);
      // A deeper fork needs proportionally more time-column run to read as a curve, not a near-vertical elbow.
      const transition = (forkSpread.get(prev.id)??0) * .50 + 33;
      t += Math.max(normal, transition);
    }
    c.time = t;
  }
  const totalTime = Math.ceil(t + padding + (horizontal ? Math.max(35, widest / 2) : 22));
  const totalLane = Math.ceil((levels.get(active.at(-1)!) ?? firstLane) + padding + (horizontal ? 24 : widest + 25));
  const width = horizontal ? totalTime : totalLane;
  const height = horizontal ? totalLane : totalTime;
  const point = (u: number, v: number): Point => horizontal ? {x:u,y:v}
    : {x:v,y:chart.orientation === 'BT' ? totalTime - u : u};
  const xy = (u: number, v: number) => {const p=point(u,v);return `${p.x} ${p.y}`;};
  const forkEnd = (from: (typeof rows)[number], finish: number) => Math.min(finish-3,rows[from.index+1]!.time-19);
  const title = (words: string) => {
    const node = make('title',{}); node.textContent = words; return node;
  };
  const text = (words: string, x: number, y: number, css: string, fill: string, anchor: string, small = false) => {
    const node=make('text',{class:css,x,y,fill,'font-family':theme.fontFamily,'font-weight':small?400:550,
      'font-size':small?Math.max(11,size-2):size,'text-anchor':anchor});
    node.textContent=words;return node;
  };
  const surface=make('g',{class:'git-tracks'});
  const lanes=make('g',{class:'git-lanes'});
  const connections=make('g',{class:'git-connections'});
  const points=make('g',{class:'git-commits'});
  surface.append(lanes,connections,points);

  for (const branch of active) {
    const members=rows.filter(c=>c.branch===branch);
    const first=members[0]!,last=members.at(-1)!;
    const entry=edges.find(e=>e.to===first.id&&e.geometry_version===3);
    const parent=entry&&byId.get(entry.from), start=parent ? forkEnd(parent,first.time-6.6) : first.time-15;
    const line=make('path',{class:'git-lane-guide',d:`M ${xy(start,first.lane)} L ${xy(last.time+15,last.lane)}`,
      fill:'none',stroke:color(branch),opacity:.19,'stroke-width':1.25});
    lanes.append(line);
    let y=horizontal ? first.lane + size*.32 - (branchNames[branch]!.length - 1)*gap*.5
      : chart.orientation==='BT' ? totalTime - firstTime + 32 : padding;
    for(const name of branchNames[branch]!){
      lanes.append(text(name,horizontal?padding:first.lane,y,'git-lane-name',color(branch),'start'));
      y+=gap;
    }
  }

  for (const e of edges) {
    const from = byId.get(e.from), to = byId.get(e.to);
    if (!from || !to) continue;
    const provenance = e.style === 'dotted';
    const fork = !provenance && e.geometry_version === 3;
    const crossesLane = from.branch !== to.branch;
    const role = provenance ? 'provenance' : fork ? 'fork' : crossesLane ? 'merge' : 'history';
    const edge = make('g',{class:'edge','data-from':from.id,'data-to':to.id,'data-git-role':role});
    if(fork)edge.setAttribute('data-gitgraph-fork','');
    if(e.label)edge.append(title(e.label));
    const arrow = to.kind==='merge'||provenance;
    const start=from.time+7.4;
    const tip=to.time-(arrow?9:6.6);
    const finish=tip-(arrow?7:0);
    let d=`M ${xy(start,from.lane)}`;
    if (crossesLane) {
      let bendStart=start,bendEnd=finish;
      if(fork) {
        // All branches of a commit diverge before the next time slot.
        // Sharing horizontal tangents avoids cramming multiple angled ports into the dot.
        bendEnd=forkEnd(from,finish);
      }else if(!provenance){
        // Follow the source branch until just before the merge, then enter the target lane once.
        bendStart=Math.max(start,finish-73,(rows[to.index-1]?.time??start)+12);
        bendStart=Math.min(bendStart,finish-20);
      }
      const span=bendEnd-bendStart;
      if(bendStart>start+.01)d+=` L ${xy(bendStart,from.lane)}`;
      d+=` C ${xy(bendStart+.54*span,from.lane)} ${xy(bendEnd-.54*span,to.lane)} ${xy(bendEnd,to.lane)}`;
      if(finish>bendEnd+.01)d+=` L ${xy(finish,to.lane)}`;
    } else d+=` L ${xy(finish,to.lane)}`;
    const stroke=color(fork?to.branch:from.branch);
    const path=make('path',{d,stroke,fill:'none','stroke-width':provenance?1.5:2.25,'stroke-linecap':'round','stroke-linejoin':'round'});
    if(provenance)path.setAttribute('stroke-dasharray','4.5 4.5');
    edge.append(path);
    if(arrow) {
      const corners=[point(tip,to.lane),point(finish,to.lane-3.2),point(finish,to.lane+3.2)];
      edge.append(make('polygon',{class:'git-arrow',points:corners.map(p=>`${p.x},${p.y}`).join(' '),
        fill:color(to.branch),'data-git-tip':`${corners[0]!.x},${corners[0]!.y}`}));
    }
    connections.append(edge);
  }

  for (const c of rows) {
    const p=point(c.time,c.lane), shade=color(c.branch);
    const node=make('g',{class:'node git-commit',id:`node-${c.id}`,'data-git-kind':c.kind,'data-git-lane':c.branch});
    node.append(title([c.name,chart.branches[c.branch],...(c.tag?[c.tag]:[])].join('\n')));
    if(c.reverse)node.setAttribute('data-git-marker','reverse');
    const cross=c.reverse ? [1,-1].map(side=>make('line',{class:'git-reverse-mark',
      x1:p.x-2.6,y1:p.y-side*2.6,x2:p.x+2.6,y2:p.y+side*2.6,
      stroke:theme.colors.background,'stroke-width':1.35,'stroke-linecap':'round'})) : [];
    const circles=c.reverse
      ? [make('circle',{cx:p.x,cy:p.y,r:c.kind==='merge'?8:5.8,fill:shade}),...cross]
      : c.kind==='merge'
      ? [make('circle',{cx:p.x,cy:p.y,r:8,fill:theme.colors.background,stroke:shade,'stroke-width':2}),
         make('circle',{cx:p.x,cy:p.y,r:3.2,fill:shade})]
      : c.kind==='cherry'
      ? [make('polygon',{class:'git-cherry-mark',points:`${p.x},${p.y-7.2} ${p.x+7.2},${p.y} ${p.x},${p.y+7.2} ${p.x-7.2},${p.y}`,
         fill:theme.colors.background,stroke:shade,'stroke-width':2})]
      : [make('circle',{cx:p.x,cy:p.y,r:5.8,fill:c.kind==='highlight'?'#cf8317':shade})];
    node.append(...circles);
    const words=[...c.lines,...c.annotation];
    const x=horizontal?p.x:p.x+13;
    let y=horizontal?p.y-13-(words.length-1)*gap:p.y+size*.32-(words.length-1)*gap*.5;
    for(const [i,value] of words.entries()){
      const detail=i>=c.lines.length;
      node.append(text(value,x,y,detail?'git-commit-detail':'git-commit-label',
        detail?theme.colors.edgeLabel:theme.colors.nodeText,horizontal?'middle':'start',detail));
      y+=gap;
    }
    points.append(node);
  }
  svg.setAttribute('width',String(width));svg.setAttribute('height',String(height));
  svg.setAttribute('viewBox',`0 0 ${width} ${height}`);
  svg.append(surface);
}
