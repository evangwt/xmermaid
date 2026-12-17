import { makeTreemapFormatter, treemapReadableInk } from './treemap-format';
import { avoidErCaptionMasks } from './er-captions';
import { shortBlockPaths } from './block';
import { vennRegionLabel } from './venn-labels';
import { packetInk } from './packet-color';
import { isPaperShape, paperCaption, paperGeometry } from './paper-document';
import { processLayers, tapePath, workshopCaption, workshopPolygon } from './workshop-shapes';
import { deviceCaption, deviceGeometry, isDeviceShape } from './device-shapes';
import { braceCaption, braceStroke, boltOutline } from './annotation-symbols';
import { expandFlowchartFrameTops, type FlowRailFrame } from './flowchart-rail-inset';
import { renderDirectoryTree } from './directory-tree';
import { renderGitTracks } from './git-tracks';
import { renderRailroad } from './railroad';
import { compactWardleyDualArrows, placeWardleyLinkLabel, wardleySegmentIntersects, type WardleySegment } from './wardley-links';
import { placeWardleyNotes } from './wardley-notes';
import { wardleyCaptionIntersects, wardleyCaptionViewport, wardleyOffsetCaption } from './wardley-node-captions';
import type { Bounds, LayoutResult, LayoutNode, LayoutEdge, LayoutIcon, Point, BlockLayout, WardleyComponentLayout, WardleyEvolutionLayout, WardleyNoteLayout } from '../types/layout';
import type { ArrowStyle, RenderTheme } from '../types/theme';
import { EdgeLanes, endpoints, paintedBounds, strokeWidth, type BlockContainerObstacle } from './lanes';
import { DEFAULT_THEME } from '../types/theme';
import {
  computeEdgePath,
  computeArrowPoints,
  flowOutlinePolygon,
  flowOutlinePort,
  leftNotchDepth,
  terminalAngleAtTargetBoundary,
  type EdgePathResult,
} from './edge';
import {
  fontAwesomeBody,
  fontAwesomeViewBox,
  getArchitectureIconGlyph,
  parseFontAwesomeLabel,
  stripUnknownFontAwesomeToken,
  type FontAwesomeIcon,
  type FontAwesomeLabel,
} from './fontawesome';

const SVG_NS = 'http://www.w3.org/2000/svg';

type WardleyPaintedComponent = WardleyComponentLayout & {
  width: number;
  height: number;
  caption: string;
  truncated: boolean;
};

/** Gap between a container's title icon and the title text. */
const SUBGRAPH_TITLE_ICON_GAP = 6;
/** Font size of the text painted inside a text icon tile. */
const ICON_TEXT_FONT_SIZE = 12;

function sameColor(a: string, b: string): boolean {
  return a.trim().toLowerCase() === b.trim().toLowerCase();
}

/**
 * Black or white for a known hex background. A caller can supply the
 * equal-contrast luminance cutoff without changing existing icon styling.
 */
function contrastInk(color: string, cutoff = 0.5): string {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
  if (!match) return '#ffffff';
  const hex = match[1]!;
  const channels = (hex.length === 3
    ? [hex[0]! + hex[0]!, hex[1]! + hex[1]!, hex[2]! + hex[2]!]
    : [hex.slice(0, 2), hex.slice(2, 4), hex.slice(4, 6)])
    .map(channel => parseInt(channel, 16) / 255);
  const linear = channels.map(channel => (channel! <= 0.03928 ? channel! / 12.92 : ((channel! + 0.055) / 1.055) ** 2.4));
  const luminance = 0.2126 * linear[0]! + 0.7152 * linear[1]! + 0.0722 * linear[2]!;
  return luminance > cutoff ? '#000000' : '#ffffff';
}

function frameDecoration(shape: LayoutNode['shape'], { x, y, width, height }: LayoutNode['bounds']) {
  const right = x + width, bottom = y + height;
  const vertical = (at: number) => [{ x: x + at, y }, { x: x + at, y: bottom }];
  const horizontal = (at: number) => [{ x, y: y + at }, { x: right, y: y + at }];
  switch (shape) {
    case 'LinedProcess': return { lines: [vertical(8)], dx: 4, dy: 0 };
    case 'DividedProcess': return { lines: [horizontal(height / 6)], dx: 0, dy: height / 12 };
    case 'WindowPane': return { lines: [vertical(10), horizontal(10)], dx: 5, dy: 5 };
    case 'TaggedProcess': {
      const tag = height * .2;
      return { lines: [[{ x: right - tag, y: bottom }, { x: right, y: bottom - tag }]], dx: -tag / 2, dy: 0 };
    }
    default: return undefined;
  }
}

function sameCoordinate(a: number, b: number): boolean {
  return Math.abs(a - b) < 1e-6;
}

function markerToArrowStyle(marker: string): ArrowStyle {
  // Legacy layouts must not reserve an invisible circular arrowhead before a crow glyph.
  if (marker.startsWith('crow_')) return 'open';
  switch (marker) {
    case 'arrow': return 'filled';
    case 'requirement_arrow':
    case 'usecase_open': return 'open';
    case 'triangle': return 'triangle';
    case 'circle': return 'circle';
    case 'cross': return 'cross';
    default: return 'circle';
  }
}

function isHexColor(value: string | undefined): value is string {
  return typeof value === 'string' && /^#[0-9a-f]{3}(?:[0-9a-f]{3})?$/i.test(value);
}

const SAFE_COLOR_KEYWORDS = new Set([
  'transparent', 'none', 'currentcolor',
  'aliceblue','antiquewhite','aqua','aquamarine','azure','beige','bisque','black',
  'blanchedalmond','blue','blueviolet','brown','burlywood','cadetblue','chartreuse',
  'chocolate','coral','cornflowerblue','cornsilk','crimson','cyan','darkblue',
  'darkcyan','darkgoldenrod','darkgray','darkgreen','darkgrey','darkkhaki',
  'darkmagenta','darkolivegreen','darkorange','darkorchid','darkred','darksalmon',
  'darkseagreen','darkslateblue','darkslategray','darkslategrey','darkturquoise',
  'darkviolet','deeppink','deepskyblue','dimgray','dimgrey','dodgerblue',
  'firebrick','floralwhite','forestgreen','fuchsia','gainsboro','ghostwhite',
  'gold','goldenrod','gray','green','greenyellow','grey','honeydew','hotpink',
  'indianred','indigo','ivory','khaki','lavender','lavenderblush','lawngreen',
  'lemonchiffon','lightblue','lightcoral','lightcyan','lightgoldenrodyellow',
  'lightgray','lightgreen','lightgrey','lightpink','lightsalmon','lightseagreen',
  'lightskyblue','lightslategray','lightslategrey','lightsteelblue','lightyellow',
  'lime','limegreen','linen','magenta','maroon','mediumaquamarine','mediumblue',
  'mediumorchid','mediumpurple','mediumseagreen','mediumslateblue',
  'mediumspringgreen','mediumturquoise','mediumvioletred','midnightblue',
  'mintcream','mistyrose','moccasin','navajowhite','navy','oldlace','olive',
  'olivedrab','orange','orangered','orchid','palegoldenrod','palegreen',
  'paleturquoise','palevioletred','papayawhip','peachpuff','peru','pink','plum',
  'powderblue','purple','rebeccapurple','red','rosybrown','royalblue',
  'saddlebrown','salmon','sandybrown','seagreen','seashell','sienna','silver',
  'skyblue','slateblue','slategray','slategrey','snow','springgreen','steelblue',
  'tan','teal','thistle','tomato','turquoise','violet','wheat','white',
  'whitesmoke','yellow','yellowgreen',
]);

function isSafeColorValue(value: string | undefined): value is string {
  if (typeof value !== 'string') return false;
  return /^#[0-9a-f]{3}(?:[0-9a-f]{3})?$/i.test(value) || SAFE_COLOR_KEYWORDS.has(value.toLowerCase());
}

function flowAxisBoundary(bounds: LayoutNode['bounds'], angle: number, end: 'source' | 'target'): Point {
  const vertical = Math.abs(Math.sin(angle)) >= Math.abs(Math.cos(angle));
  const forward = vertical ? Math.sin(angle) >= 0 : Math.cos(angle) >= 0;
  const centerX = bounds.x + bounds.width / 2;
  const centerY = bounds.y + bounds.height / 2;

  if (vertical) {
    const sourceY = forward ? bounds.y + bounds.height : bounds.y;
    const targetY = forward ? bounds.y : bounds.y + bounds.height;
    return { x: centerX, y: end === 'source' ? sourceY : targetY };
  }

  const sourceX = forward ? bounds.x + bounds.width : bounds.x;
  const targetX = forward ? bounds.x : bounds.x + bounds.width;
  return { x: end === 'source' ? sourceX : targetX, y: centerY };
}

function moveAlong(point: Point, angle: number, distance: number): Point {
  return { x: point.x + Math.cos(angle) * distance, y: point.y + Math.sin(angle) * distance };
}

/**
 * How far a group box extends past its outermost member: the container
 * padding at the sides, the title strip above, and the caption band below.
 * These mirror the layout's container geometry; the real-WASM contract test
 * pins a `{group}` edge end onto the border they produce.
 */
const GROUP_BOX_INSET = { side: 18, top: 32, bottom: 36 };

/**
 * Where a line leaving a node reaches the border of its enclosing group.
 *
 * Architecture's `{group}` modifier attaches the end of a relationship to
 * the group border instead of the service. The line is followed from the
 * node center through its boundary point until it leaves the node's bounds
 * grown by the group inset.
 */
function groupBorderExit(node: LayoutNode, boundary: Point): Point {
  const { x, y, width, height } = node.bounds;
  const { center } = node;
  const dx = boundary.x - center.x;
  const dy = boundary.y - center.y;
  if (dx === 0 && dy === 0) return boundary;
  const distances: number[] = [];
  if (dx > 0) distances.push((x + width + GROUP_BOX_INSET.side - center.x) / dx);
  else if (dx < 0) distances.push((x - GROUP_BOX_INSET.side - center.x) / dx);
  if (dy > 0) distances.push((y + height + GROUP_BOX_INSET.bottom - center.y) / dy);
  else if (dy < 0) distances.push((y - GROUP_BOX_INSET.top - center.y) / dy);
  const reach = Math.min(...distances);
  return { x: center.x + dx * reach, y: center.y + dy * reach };
}

function wrapGraphemeCaption(value: string, width: number, measure: (value: string) => number): string[] {
  const segment = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter(undefined, { granularity: 'grapheme' }) : undefined;
  const findBreak = (row: string): number => {
    const space = row.lastIndexOf(' ');
    if (space > 0) return space + 1;
    let sep = -1;
    for (const ch of ['-', '/', '_', '·']) {
      const idx = row.lastIndexOf(ch);
      if (idx > sep && idx > 0 && idx < row.length - 1) sep = idx;
      else if (idx > sep && idx > 0 && idx === row.length - 1) sep = idx;
    }
    if (sep > 0) return sep + 1;
    return 0;
  };
  return value.split('\n').flatMap(line => {
    if (measure(line) <= width) return [line];
    const rows: string[] = [];
    const parts = segment ? Array.from(segment.segment(line), part => part.segment) : [...line];
    let row = '';
    for (const part of parts) {
      if (row && measure(row + part) > width) {
        const boundary = findBreak(row);
        const head = boundary || row.length;
        rows.push(row.slice(0, head).trimEnd());
        row = row.slice(head).trimStart();
      }
      if (row && measure(row + part) > width) { rows.push(row); row = ''; }
      row += part;
    }
    rows.push(row);
    return rows;
  });
}

export class SVGRenderer {
  private theme: RenderTheme;

  constructor(theme?: Partial<RenderTheme>) {
    this.theme = { ...DEFAULT_THEME, ...theme };
  }

  setTheme(theme: Partial<RenderTheme>): void {
    this.theme = { ...DEFAULT_THEME, ...theme };
  }

  render(layout: LayoutResult, diagramType?: string): SVGSVGElement {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('width', String(layout.dimensions.width));
    svg.setAttribute('height', String(layout.dimensions.height));
    svg.setAttribute('viewBox', `0 0 ${layout.dimensions.width} ${layout.dimensions.height}`);
    svg.classList.add('xmermaid-diagram');
    svg.style.backgroundColor = this.theme.colors.background;
    if (layout.acc_title) {
      svg.setAttribute('role', 'img');
      svg.setAttribute('aria-label', layout.acc_title);
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      title.textContent = layout.acc_title;
      svg.appendChild(title);
      if (layout.acc_descr) {
        const desc = document.createElementNS('http://www.w3.org/2000/svg', 'desc');
        desc.textContent = layout.acc_descr;
        svg.appendChild(desc);
      }
    }
    if (layout.railroad) {
      renderRailroad(svg, layout.railroad, this.theme);
      return svg;
    }
    if (layout.pie_slices?.length) {
      this.renderPie(svg, layout);
      return svg;
    }
    if (layout.xy_chart) {
      this.renderXyChart(svg, layout);
      return svg;
    }
    if (layout.sankey) {
      this.renderSankey(svg, layout);
      return svg;
    }
    if (layout.quadrant_chart) {
      this.renderQuadrantChart(svg, layout);
      return svg;
    }
    if (layout.block_diagram) {
      this.renderBlockDiagram(svg, layout);
      return svg;
    }
    if (layout.kanban_board) {
      this.renderKanbanBoard(svg, layout);
      return svg;
    }
    if (layout.treemap) {
      this.renderTreemap(svg, layout);
      return svg;
    }
    if (layout.git_graph && layout.git_graph.commits.length) {
      renderGitTracks(svg, layout.git_graph, layout.edges, this.theme,
        (text, size, weight) => this.measureText(text, size, weight), wrapGraphemeCaption);
      return svg;
    }
    if (layout.directory_tree) {
      renderDirectoryTree(svg, layout.directory_tree, this.theme,
        (text, size, weight) => this.measureText(text, size, weight), wrapGraphemeCaption);
      return svg;
    }
    if (layout.radar) {
      this.renderRadar(svg, layout);
      return svg;
    }
    if (layout.packet) {
      this.renderPacket(svg, layout);
      return svg;
    }
    if (layout.venn) {
      this.renderVenn(svg, layout);
      return svg;
    }
    if (layout.cynefin) {
      this.renderCynefin(svg, layout);
      return svg;
    }
    if (layout.ishikawa) {
      this.renderIshikawa(svg, layout);
      return svg;
    }
    if (layout.wardley) {
      this.renderWardley(svg, layout);
      return svg;
    }
    if (layout.sequence) {
      this.renderSequence(svg, layout);
      return svg;
    }
    if (layout.swimlanes) this.renderSwimlanes(svg, layout);

    // Non-pie layouts reuse the `pie_title` slot as the generic chart title
    // Gantt and journey reserve a title band in their own layouts. The pie
    // renderer draws its own title inside renderPie.
    let chartTitleBounds: Bounds | undefined;
    if (!layout.pie_slices?.length && layout.pie_title) {
      const chartTitle = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      chartTitle.classList.add('chart-title');
      chartTitle.setAttribute('text-anchor', 'middle');
      chartTitle.setAttribute('fill', this.theme.colors.nodeText);
      chartTitle.setAttribute('font-family', this.theme.fontFamily);
      chartTitle.setAttribute('font-weight', '700');
      const titleSize = this.theme.fontSize + 2;
      const titleLines = layout.pie_title.split('\n');
      const y = diagramType === 'user-journey'
        ? 22 + (titleLines.length - 1) * titleSize * .6 : 26;
      const anchorX = layout.dimensions.width / 2;
      this.paintLabelLines(chartTitle, layout.pie_title, { x: anchorX, y }, titleSize);
      svg.appendChild(chartTitle);
      const step = titleSize * 1.2;
      const titleWidth = Math.max(
        ...titleLines.map(line => Math.max(this.measureText(line, titleSize, 700), line.length * titleSize * 0.62)),
      ) + 12;
      const topY = y - ((titleLines.length - 1) * step) / 2 - titleSize;
      const titleHeight = (titleLines.length - 1) * step + titleSize + 6;
      chartTitleBounds = { x: anchorX - titleWidth / 2, y: topY, width: titleWidth, height: titleHeight };
    }

    if (layout.gantt_timeline) {
      this.renderGanttTimeline(svg, layout);
      return svg;
    }

    const railFrames: FlowRailFrame[] = [];
    // Draw subgraph container boxes beneath edges and nodes.
    for (const box of layout.subgraph_boxes ?? []) {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('subgraph-box');
      if (diagramType === 'usecase') rect.setAttribute('data-usecase-boundary', box.id);
      rect.setAttribute('x', String(box.bounds.x));
      rect.setAttribute('y', String(box.bounds.y));
      rect.setAttribute('width', String(box.bounds.width));
      rect.setAttribute('height', String(box.bounds.height));
      rect.setAttribute('rx', '8');
      rect.setAttribute('fill', this.theme.colors.nodeFill);
      rect.setAttribute('fill-opacity', '0.15');
      rect.setAttribute('stroke', this.theme.colors.edgeStroke);
      if (diagramType !== 'usecase') rect.setAttribute('stroke-dasharray', '6,4');
      rect.setAttribute('stroke-width', '1.5');
      svg.appendChild(rect);
      const railFrame = diagramType === 'flowchart' ? { box, rect } as FlowRailFrame : undefined;
      if (railFrame) railFrames.push(railFrame);
      if (box.icon) svg.appendChild(this.createIconTile(box.icon));
      if (box.label) {
        const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        if (diagramType === 'c4') {
          const authored = box.label.split('\n');
          label.setAttribute('data-c4-scope-id', box.id);
          label.setAttribute('aria-label', authored.join(' · '));
          label.setAttribute('font-family', this.theme.fontFamily);
          label.setAttribute('fill', this.theme.colors.nodeText);
          const limit = Math.max(0, box.bounds.width - 26);
          let shortened = authored.length > 2;
          for (const [i, full] of authored.slice(0, 2).entries()) {
            const span = document.createElementNS(SVG_NS, 'tspan');
            span.setAttribute('x', String(box.bounds.x + 14));
            span.setAttribute('y', String(box.bounds.y + (authored.length === 1 ? 20 : 14 + i * 13)));
            const preferred = i ? Math.min(this.theme.fontSize, 11) : this.theme.fontSize;
            const correction = i ? 1 : 1.08;
            const preferredWidth = this.measureText(full, preferred * correction);
            const size = preferredWidth > limit ? Math.max(Math.min(preferred, 10), preferred * limit / (preferredWidth + 1)) : preferred;
            span.setAttribute('font-size', String(size));
            span.setAttribute('font-weight', i ? '400' : '700');
            const measure = (text: string) => this.measureText(text, size * correction);
            if (measure(full) <= limit) {
              span.textContent = full;
            } else {
              shortened = true;
              const chars = Array.from(full);
              let low = 0, high = chars.length;
              while (low + 1 < high) {
                const middle = (low + high) >>> 1;
                if (measure(chars.slice(0, middle).join('') + '…') <= limit) low = middle;
                else high = middle;
              }
              span.textContent = low ? chars.slice(0, low).join('') + '…' : '';
            }
            label.appendChild(span);
          }
          if (shortened) {
            const text = document.createElementNS(SVG_NS, 'title');
            text.textContent = authored.join(' · ');
            label.appendChild(text);
            label.setAttribute('data-c4-heading-shortened', '');
          }
          svg.appendChild(label);
          continue;
        }
        label.textContent = box.label;
        // A title icon is drawn first; the text starts after it.
        label.setAttribute('x', String(box.icon
          ? box.icon.bounds.x + box.icon.bounds.width + SUBGRAPH_TITLE_ICON_GAP
          : box.bounds.x + 14));
        label.setAttribute('y', String(box.bounds.y + 20));
        label.setAttribute('fill', this.theme.colors.nodeText);
        label.setAttribute('font-family', this.theme.fontFamily);
        label.setAttribute('font-size', String(this.theme.fontSize));
        label.setAttribute('font-weight', '600');
        svg.appendChild(label);
        if (railFrame) {
          railFrame.title = label;
          railFrame.titleWidth = this.measureText(box.label, this.theme.fontSize) * 1.12 + 4;
        }
      }
    }

    // Build node index for bounds lookup
    const nodeMap = new Map<string, LayoutNode>();
    for (const node of layout.nodes) {
      nodeMap.set(node.id, node);
    }

    // Only reserve the title: members must connect through the border.
    const titles = (layout.subgraph_boxes ?? []).filter(b => b.label).map(b => {
      const measured = this.measureText(b.label, this.theme.fontSize) + (b.icon?.bounds.width ?? 0) + 10;
      const c4FullStrip = Math.max(0, b.bounds.width - 18);
      // A configured scope may span several rows of cards. Its dashed border
      // is traversable; only the visible heading is an obstacle.
      const c4Title = Math.max(...b.label.split('\n').slice(0, 2)
        .map(line => this.measureText(line, this.theme.fontSize) * 1.12)) + 12;
      return { x: b.bounds.x + 10, y: b.bounds.y + 4,
        width: diagramType === 'c4' ? Math.min(c4FullStrip, c4Title) : measured,
        height: diagramType === 'c4' && b.label.includes('\n') ? 27 : 20 };
    });
    if (chartTitleBounds) titles.push(chartTitleBounds);
    const usecaseSystems = diagramType === 'usecase' ? (layout.subgraph_boxes ?? []).map(b => b.bounds) : [];
    const lanes = new EdgeLanes(nodeMap, this.theme, titles, layout.edges.length, diagramType, usecaseSystems);
    for (const edge of layout.edges) {
      // Ordered subtrees occupy separate rows; use their facing ports,
      // not a vertical tangent that cuts through another sibling.
      let directed = edge;
      if (diagramType === 'treeview' || diagramType === 'mindmap') {
        const a = nodeMap.get(edge.from), b = nodeMap.get(edge.to);
        if (a && b && a.center.x < b.center.x) {
          const source = flowAxisBoundary(paintedBounds(a), 0, 'source');
          const target = flowAxisBoundary(paintedBounds(b), 0, 'target');
          directed = { ...edge, source_boundary: source, target_boundary: target,
            final_tangent_angle: Math.atan2(target.y - source.y, target.x - source.x) };
        }
      }
      const group = this.renderEdge(directed, nodeMap, lanes);
      svg.appendChild(group);
    }

    lanes.fit(svg);
    if (railFrames.length) expandFlowchartFrameTops(svg, railFrames, nodeMap);
    if (diagramType === 'c4') {
      const frames = [...nodeMap.values()].filter(n => !n.hidden).map(paintedBounds);
      this.slideC4RowLabelBases(svg, frames, titles);
      this.fitC4OffsetLabels(svg, frames);
    }
    if (diagramType === 'er') avoidErCaptionMasks(svg, [...nodeMap.values()].filter(n => !n.hidden).map(paintedBounds), this.theme.colors.edgeStroke);

    // Render nodes on top (hidden nodes only exist for edge geometry)
    for (const node of layout.nodes) {
      if (node.hidden) continue;
      const group = this.renderNode(node, diagramType === 'gantt' && node.shape === 'Diamond', diagramType === 'c4',
        diagramType === 'requirement', diagramType === 'usecase', diagramType === 'flowchart');
      svg.appendChild(group);
    }

    return svg;
  }

  private renderGanttTimeline(svg: SVGSVGElement, layout: LayoutResult): void {
    const timeline = layout.gantt_timeline!;
    const { plot, ticks } = timeline;
    const g = document.createElementNS(SVG_NS, 'g');
    g.classList.add('gantt-timeline');
    const axis = document.createElementNS(SVG_NS, 'g');
    axis.classList.add('gantt-axis');
    const font = Math.min(12, this.theme.fontSize);
    const line = (x1: number, y1: number, x2: number, y2: number, opacity: number) => {
      const el = document.createElementNS(SVG_NS, 'line');
      for (const [key, val] of Object.entries({ x1, x2, y1, y2 })) el.setAttribute(key, String(val));
      el.setAttribute('stroke', this.theme.colors.nodeStroke);
      el.setAttribute('stroke-opacity', String(opacity));
      return el;
    };
    axis.appendChild(line(plot.x, plot.y, plot.x + plot.width, plot.y, .55));
    const iso = (date: Date) => {
      const pad = (v: number) => String(v).padStart(2, '0');
      return String(date.getUTCFullYear()).padStart(4, '0') + '-' + pad(date.getUTCMonth() + 1) + '-' + pad(date.getUTCDate());
    };
    const padding = (v: number, p = 2) => String(v).padStart(p, '0');
    const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    const weekdays = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    const displayedClockLabels = new Set<string>();
    for (const { x, day, unix_ms, clock_ms } of ticks) {
      const format = timeline.axis_format;
      let caption: string;
      let dateKey: string | undefined;
      if (clock_ms !== undefined) {
        const tokens: Record<string, string> = {
          H: padding(Math.floor(clock_ms / 3_600_000)),
          M: padding(Math.floor(clock_ms / 60_000) % 60),
          S: padding(Math.floor(clock_ms / 1000) % 60),
          L: padding(clock_ms % 1000, 3),
          '%': '%',
        };
        const fallback = tokens.H + ':' + tokens.M;
        caption = /%(?![HMSL%])/.test(format) ? fallback : format.replace(/%([HMSL%])/g, (_, k: string) => tokens[k]);
        if (!caption || caption.length > 16) caption = fallback;
      } else {
        const civil = new Date(unix_ms ?? day * 86_400_000);
        if (!Number.isFinite(civil.valueOf())) continue;
        dateKey = iso(civil);
        const tokens: Record<string, string> = {
          Y: padding(civil.getUTCFullYear(), 4), y: padding(civil.getUTCFullYear() % 100),
          m: padding(civil.getUTCMonth() + 1), d: padding(civil.getUTCDate()),
          e: String(civil.getUTCDate()).padStart(2, ' '), a: weekdays[civil.getUTCDay()],
          b: months[civil.getUTCMonth()], '%': '%',
        };
        if (unix_ms !== undefined) {
          Object.assign(tokens, {
            H: padding(civil.getUTCHours()), M: padding(civil.getUTCMinutes()),
            S: padding(civil.getUTCSeconds()), L: padding(civil.getUTCMilliseconds(), 3),
            Q: String(unix_ms), s: String(Math.floor(unix_ms / 1000)),
          });
        }
        const fallback = unix_ms === undefined ? dateKey : civil.toISOString();
        const unknown = unix_ms === undefined ? /%(?![Yymdeab%])/ : /%(?![YymdeabHMSLQs%])/;
        const known = unix_ms === undefined ? /%([Yymdeab%])/g : /%([YymdeabHMSLQs%])/g;
        caption = unknown.test(format) ? fallback : format.replace(known, (_, k: string) => tokens[k]);
        if (!caption || caption.length > (unix_ms === undefined ? 12 : 24)) caption = fallback;
      }
      axis.appendChild(line(x, plot.y - 4, x, plot.y + plot.height, .22));
      if (clock_ms !== undefined) {
        if (displayedClockLabels.has(caption)) continue;
        displayedClockLabels.add(caption);
      }
      const label = document.createElementNS(SVG_NS, 'text');
      label.classList.add('gantt-tick');
      if (dateKey !== undefined) label.setAttribute('data-date', dateKey);
      if (unix_ms !== undefined) label.setAttribute('data-unix-ms', String(unix_ms));
      if (clock_ms !== undefined) label.setAttribute('data-clock-ms', String(clock_ms));
      label.setAttribute('text-anchor', 'middle');
      label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      this.paintLabelLines(label, caption, { x, y: plot.y - 14 }, font);
      axis.appendChild(label);
    }
    g.appendChild(axis);

    for (const marker of timeline.vertical_markers ?? []) {
      const group = document.createElementNS(SVG_NS, 'g');
      group.classList.add('gantt-vertical-marker');
      group.setAttribute('data-marker', marker.id);
      group.setAttribute(marker.clock ? 'data-clock-ms' : 'data-utc-ms', String(marker.moment_ms));

      const mark = line(marker.x, plot.y, marker.x, plot.y + plot.height, .82);
      mark.classList.add('gantt-vertical-line');
      mark.setAttribute('stroke', isSafeColorValue(marker.color) ? marker.color! : this.theme.colors.edgeStroke);
      mark.setAttribute('stroke-width', '1.5');
      mark.setAttribute('stroke-dasharray', '5 4');
      group.appendChild(mark);

      const clockText = (ms: number) => {
        const sec = Math.floor(ms / 1000) % 60, fract = ms % 1000;
        const time = padding(Math.floor(ms / 3_600_000)) + ':' + padding(Math.floor(ms / 60_000) % 60);
        return time + (sec || fract ? ':' + padding(sec) : '') + (fract ? '.' + padding(fract, 3) : '');
      };
      let time = '';
      if (marker.clock) {
        time = clockText(marker.moment_ms);
      } else {
        const dayMs = ((marker.moment_ms % 86_400_000) + 86_400_000) % 86_400_000;
        const date = new Date(marker.moment_ms);
        time = iso(date) + (dayMs ? ' ' + clockText(dayMs) + 'Z' : '');
      }
      const title = document.createElementNS(SVG_NS, 'title');
      title.textContent = marker.label + ' · ' + time;
      group.appendChild(title);

      const text = (className: string, value: string, y: number, size: number) => {
        const el = document.createElementNS(SVG_NS, 'text');
        el.classList.add(className);
        el.setAttribute('text-anchor', 'middle');
        el.setAttribute('fill', this.theme.colors.nodeText);
        el.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(el, value, { x: marker.label_x, y }, size);
        return el;
      };
      // Layout reserves the first baseline; the shared painter centers
      // multiline labels around its anchor.
      const labelY = marker.label_y + Math.max(0, marker.label_lines.length - 1) * font * .6;
      group.appendChild(text('gantt-marker-label', marker.label_lines.join('\n'), labelY, font));
      const stamp = text('gantt-marker-time', time,
        marker.label_y + marker.label_lines.length * 16, Math.max(9, font - 2));
      stamp.setAttribute('fill-opacity', '.68');
      group.appendChild(stamp);
      g.appendChild(group);
    }

    for (const node of layout.nodes) {
      const row = document.createElementNS(SVG_NS, 'g');
      row.classList.add('gantt-task');
      row.setAttribute('data-task', node.id);
      const title = document.createElementNS(SVG_NS, 'title');
      title.textContent = node.label;
      row.appendChild(title);
      const label = document.createElementNS(SVG_NS, 'text');
      label.classList.add('gantt-task-label');
      label.setAttribute('text-anchor', 'start');
      label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      this.paintLabelLines(label, (node.label_lines ?? [node.label]).join('\n'), { x: timeline.label_x, y: node.center.y }, font, 'center');
      row.appendChild(label);
      const bar = this.createNodeShape(node);
      bar.classList.add(node.shape === 'Diamond' ? 'gantt-milestone' : 'gantt-bar');
      bar.setAttribute('fill', isSafeColorValue(node.style?.fill) ? node.style!.fill! : this.theme.colors.nodeStroke);
      if (node.shape === 'RoundedRect') {
        bar.setAttribute('rx', String(Math.min(4, node.bounds.width / 2)));
        bar.setAttribute('ry', '4');
      }
      row.appendChild(bar);
      g.appendChild(row);
    }
    svg.appendChild(g);
  }

  private renderPie(svg: SVGSVGElement, layout: LayoutResult): void {
    const hasTitle = Boolean(layout.pie_title);
    if (hasTitle) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      title.setAttribute('text-anchor', 'middle');
      title.setAttribute('fill', this.theme.colors.nodeText);
      title.setAttribute('font-family', this.theme.fontFamily);
      title.setAttribute('font-weight', '600');
      this.paintLabelLines(title, layout.pie_title!, { x: layout.dimensions.width / 2, y: 30 }, this.theme.fontSize + 4);
      svg.appendChild(title);
    }
    const slices = layout.pie_slices ?? [];
    const caption = (s: typeof slices[number]) => s.label + ': ' + s.value;
    const legendWidth = layout.pie_show_data ? slices.reduce((max, s) => Math.max(max,
      ...caption(s).split('\n').map(l => this.measureText(l, this.theme.fontSize - 1) + 48)), 154) : 0;
    const legendX = Math.max(220, layout.dimensions.width - legendWidth);
    const cx = legendX / 2;
    const cy = layout.dimensions.height / 2 + (hasTitle ? 22 : 0);
    const radius = Math.min(legendX, layout.dimensions.height) * .34;
    const palette = ['#8b5cf6', '#38bdf8', '#f472b6', '#fbbf24', '#34d399', '#fb7185'];
    if (layout.pie_show_data) {
      let top = hasTitle ? 58 : 28;
      slices.forEach((slice, index) => {
        const rows = caption(slice).split('\n').length;
        const step = Math.max(22, (this.theme.fontSize - 1) * 1.2 * rows + 8);
        const y = top + step / 2;
        top += step;
        const swatch = document.createElementNS(SVG_NS, 'rect');
        swatch.setAttribute('x', String(legendX));
        swatch.setAttribute('y', String(y - 6));
        swatch.setAttribute('width', '12');
        swatch.setAttribute('height', '12');
        swatch.setAttribute('fill', palette[index % palette.length]);
        svg.appendChild(swatch);
        const label = document.createElementNS(SVG_NS, 'text');
        label.setAttribute('fill', this.theme.colors.nodeText);
        label.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(label, caption(slice), { x: legendX + 20, y }, this.theme.fontSize - 1, 'center');
        svg.appendChild(label);
      });
      const height = Math.max(top + 12, layout.dimensions.height);
      const width = legendX + legendWidth;
      svg.setAttribute('height', String(height));
      svg.setAttribute('width', String(width));
      svg.setAttribute('viewBox', [0, 0, width, height].join(' '));
    }
    layout.pie_slices?.forEach((slice, index) => {
      const start = { x: cx + radius * Math.cos(slice.start_angle), y: cy + radius * Math.sin(slice.start_angle) };
      const end = { x: cx + radius * Math.cos(slice.end_angle), y: cy + radius * Math.sin(slice.end_angle) };
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.setAttribute('d', `M ${cx} ${cy} L ${start.x} ${start.y} A ${radius} ${radius} 0 ${slice.end_angle - slice.start_angle > Math.PI ? 1 : 0} 1 ${end.x} ${end.y} Z`);
      path.setAttribute('fill', palette[index % palette.length]); path.setAttribute('stroke', this.theme.colors.background); path.setAttribute('stroke-width', '2'); svg.appendChild(path);
      const title = document.createElementNS(SVG_NS, 'title');
      title.textContent = caption(slice);
      path.appendChild(title);
      if (layout.pie_show_data) return;
      const mid = (slice.start_angle + slice.end_angle) / 2; const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      const textX = cx + (radius + 28) * Math.cos(mid);
      const textY = cy + (radius + 28) * Math.sin(mid);
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('text-anchor', Math.cos(mid) > .2 ? 'start' : Math.cos(mid) < -.2 ? 'end' : 'middle');
      this.paintLabelLines(text, `${slice.label} ${slice.value}`, { x: textX, y: textY }, this.theme.fontSize);
      svg.appendChild(text);
    });
  }

  private renderXyChart(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.xy_chart!;
    const horizontal = chart.horizontal === true;
    const plotRight = chart.plot.x + chart.plot.width;
    const plotBottom = chart.plot.y + chart.plot.height;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('xychart');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = chart.title || 'XY chart';
    group.appendChild(title);

    const axis = (x1: number, y1: number, x2: number, y2: number) => {
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.classList.add('xychart-axis');
      line.setAttribute('x1', String(x1));
      line.setAttribute('y1', String(y1));
      line.setAttribute('x2', String(x2));
      line.setAttribute('y2', String(y2));
      line.setAttribute('stroke', this.theme.colors.edgeStroke);
      line.setAttribute('stroke-width', '1.5');
      group.appendChild(line);
    };
    // Vertical charts: value axis left, category axis bottom. Horizontal
    // charts swap them: category axis left, value axis bottom.
    axis(chart.plot.x, plotBottom, plotRight, plotBottom);
    axis(chart.plot.x, chart.plot.y, chart.plot.x, plotBottom);

    const addText = (value: string, x: number, y: number, anchor: string, size = Math.max(10, this.theme.fontSize - 2), weight?: string) => {
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('text-anchor', anchor);
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('font-family', this.theme.fontFamily);
      if (weight) text.setAttribute('font-weight', weight);
      this.paintLabelLines(text, value, { x, y }, size);
      group.appendChild(text);
    };
    const named = chart.series.flatMap((series, index) => series.name ? [{ name: series.name, index }] : []);
    const legendHeight = Math.ceil(named.length / 3) * 26;
    if (chart.title) {
      addText(chart.title, chart.plot.x + chart.plot.width / 2, chart.plot.y - 42 - legendHeight, 'middle', this.theme.fontSize + 1, '700');
    }
    if (horizontal) {
      const slotHeight = chart.plot.height / Math.max(1, chart.x_labels.length);
      chart.x_labels.forEach((label, index) => {
        addText(label, chart.plot.x - 10, chart.plot.y + slotHeight * (index + .5) + 4, 'end');
      });
      const valueRange = chart.y_max - chart.y_min;
      (chart.value_axis_labels ?? []).forEach(raw => {
        const value = Number.parseFloat(raw);
        if (!Number.isFinite(value) || valueRange <= 0) return;
        const ratio = (value - chart.y_min) / valueRange;
        addText(raw, chart.plot.x + chart.plot.width * ratio, plotBottom + 22, 'middle');
      });
      if (chart.x_title) addText(chart.x_title, chart.plot.x - 10, chart.plot.y - 15, 'end');
      if (chart.y_title) addText(chart.y_title, plotRight, plotBottom + 40, 'end');
    } else {
      addText(String(chart.y_max), chart.plot.x - 10, chart.plot.y + 4, 'end');
      addText(String(chart.y_min), chart.plot.x - 10, plotBottom + 4, 'end');
      const categoryWidth = chart.plot.width / chart.x_labels.length;
      chart.x_labels.forEach((label, index) => {
        addText(label, chart.plot.x + categoryWidth * (index + .5), plotBottom + 22, 'middle');
      });
      if (chart.x_title) addText(chart.x_title, chart.plot.x, plotBottom + 40, 'start');
      if (chart.y_title) addText(chart.y_title, chart.plot.x - 10, chart.plot.y - 15, 'end');
    }

    const accents = contrastInk(this.theme.colors.background) === '#000000'
      ? ['#1166a8', '#b74811', '#23774a', '#7554b0', '#b03d6a', '#795d13']
      : ['#69bbff', '#ffa778', '#72d9a0', '#c6aeff', '#ff8eb6', '#e4cb75'];
    const namedStroke = new Map(named.map((item, index) => [item.index, accents[index % accents.length]!]));
    if (named.length) {
      const legend = document.createElementNS(SVG_NS, 'g');
      legend.classList.add('xychart-series-legend');
      const slot = chart.plot.width / Math.min(named.length, 3);
      const size = Math.max(10, this.theme.fontSize - 2);
      named.forEach(({ name, index }, order) => {
        const left = chart.plot.x + (order % 3) * slot;
        const y = chart.plot.y - legendHeight + 13 + Math.floor(order / 3) * 26;
        const swatch = document.createElementNS(SVG_NS, 'line');
        for (const [key,val] of Object.entries({x1:left,y1:y,x2:left+16,y2:y})) swatch.setAttribute(key,String(val));
        swatch.setAttribute('stroke-width','3');
        swatch.setAttribute('stroke',namedStroke.get(index)!);
        legend.appendChild(swatch);
        const text = document.createElementNS(SVG_NS, 'text');
        text.setAttribute('fill', this.theme.colors.nodeText);
        text.setAttribute('font-family', this.theme.fontFamily);
        const line = wrapGraphemeCaption(name, Math.max(12, slot - 32), value => this.measureText(value, size))[0] ?? '';
        const snippet = line !== name ? line.slice(0,-1) + '…' : line;
        this.paintLabelLines(text, snippet, {x:left+22,y}, size, 'center');
        const full = document.createElementNS(SVG_NS,'title');
        full.textContent = name;
        swatch.appendChild(full);
        legend.appendChild(text);
      });
      group.appendChild(legend);
    }

    chart.series.forEach((series, seriesIndex) => {
      const ink = namedStroke.get(seriesIndex);
      const title = (target: SVGElement) => {
        if (!series.name) return;
        const label = document.createElementNS(SVG_NS, 'title');
        label.textContent = series.name;
        target.appendChild(label);
      };
      if (series.kind === 'bar') {
        series.bars.forEach(bar => {
          const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
          rect.classList.add('xychart-bar');
          rect.setAttribute('x', String(bar.x));
          rect.setAttribute('y', String(bar.y));
          rect.setAttribute('width', String(bar.width));
          rect.setAttribute('height', String(bar.height));
          rect.setAttribute('rx', String(Math.min(4, bar.width / 4)));
          rect.setAttribute('fill', ink ?? this.theme.colors.nodeFill);
          if (ink) rect.setAttribute('fill-opacity', '.28');
          rect.setAttribute('stroke', ink ?? this.theme.colors.nodeStroke);
          rect.setAttribute('stroke-width', '1.5');
          title(rect);
          group.appendChild(rect);
        });
      } else if (series.points.length) {
        const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
        line.classList.add('xychart-line');
        line.setAttribute('points', series.points.map(point => `${point.x},${point.y}`).join(' '));
        line.setAttribute('fill', 'none');
        line.setAttribute('stroke', ink ?? this.theme.colors.edgeStroke);
        line.setAttribute('stroke-width', '2.5');
        line.setAttribute('stroke-linecap', 'round');
        line.setAttribute('stroke-linejoin', 'round');
        title(line);
        group.appendChild(line);
      }
    });

    const size = Math.max(10, this.theme.fontSize - 2);
    const noteBoxes: { x: number; y: number; width: number; height: number }[] = [];
    const hasNotes = chart.series.some(series => series.point_labels?.length);
    const anchors = hasNotes ? chart.series.flatMap(series => series.points ?? []) : [];
    const bars = hasNotes ? chart.series.flatMap(series => series.bars ?? []) : [];
    const segments = hasNotes ? chart.series.flatMap(series =>
      (series.points ?? []).slice(1).map((end, index) => [series.points[index]!, end] as const)) : [];
    const overlapsBox = (a: Bounds, b: Bounds) => a.x<b.x+b.width && a.x+a.width>b.x
      && a.y<b.y+b.height && a.y+a.height>b.y;
    const crossesBox = ([a,b]: readonly [Point,Point], box: Bounds) => {
      let start = 0, end = 1;
      for (const [axis, span] of [['x','width'],['y','height']] as const) {
        const low = box[axis]-1, high = box[axis]+box[span]+1, delta = b[axis]-a[axis];
        if (Math.abs(delta)<1e-9) {
          if (a[axis]<low || a[axis]>high) return false;
          continue;
        }
        const p = (low-a[axis])/delta, q = (high-a[axis])/delta;
        start=Math.max(start,Math.min(p,q));
        end=Math.min(end,Math.max(p,q));
        if (start>end) return false;
      }
      return true;
    };
    chart.series.forEach((series, seriesIndex) => series.point_labels?.forEach((label, index) => {
      const point = series.points[index];
      if (!label || !point) return;
      const g = document.createElementNS(SVG_NS, 'g');
      g.classList.add('xychart-point-note');
      g.dataset.series = String(seriesIndex);
      g.dataset.point = String(index);
      const dot = document.createElementNS(SVG_NS,'circle');
      for (const [key,val] of Object.entries({cx:point.x,cy:point.y,r:3})) dot.setAttribute(key,String(val));
      dot.setAttribute('fill', namedStroke.get(seriesIndex) ?? this.theme.colors.edgeStroke);
      dot.setAttribute('tabindex', '0');
      dot.setAttribute('aria-label', label);
      const full = document.createElementNS(SVG_NS,'title');
      full.textContent = label;
      dot.appendChild(full);
      g.appendChild(dot);
      const lines = wrapGraphemeCaption(label, 136, value => this.measureText(value,size)).slice(0,3);
      if (lines.join(' ') !== label.trim().replace(/\s+/gu,' ') && lines.length===3)
        lines[2]=lines[2]!.slice(0,-1)+'…';
      const width = Math.max(...lines.map(text => this.measureText(text,size))) + 12;
      const height = lines.length * size * 1.2 + 7;
      const gap = 8, span = width/2+gap, depth = height/2+gap;
      const offsets = [[0,-depth],[0,depth],[span,0],[-span,0],[span,-depth],[span,depth],[-span,-depth],[-span,depth],
                       [0,-depth-22],[0,depth+22],[span,-depth-22],[-span,-depth-22]];
      // A point may be on top of a column in a mixed plot. Search across
      // that column before giving up its caption to the point tooltip.
      for (const more of [16,32,48,64]) offsets.push([span+more,0],[-span-more,0]);
      for (const [dx,dy] of offsets) {
        const x = Math.max(chart.plot.x+3, Math.min(plotRight-width-3, point.x+dx!-width/2));
        const y = point.y+dy!-height/2;
        const box = {x,y,width,height};
        if (y < chart.plot.y + 2 || y+height > plotBottom-2
          || noteBoxes.some(n => overlapsBox(box,n)) || bars.some(bar => overlapsBox(box,bar))
          || anchors.some(p=>p.x>=x-2 && p.x<=x+width+2 && p.y>=y-2 && p.y<=y+height+2)
          || segments.some(segment => crossesBox(segment,box))) continue;
        const leader = document.createElementNS(SVG_NS,'line');
        for (const [key,val] of Object.entries({x1:point.x,y1:point.y,x2:Math.max(x,Math.min(x+width,point.x)),
          y2:Math.max(y,Math.min(y+height,point.y))})) leader.setAttribute(key,String(val));
        leader.setAttribute('stroke',this.theme.colors.edgeStroke);
        leader.setAttribute('stroke-opacity','.65');
        g.insertBefore(leader,dot);
        const panel = document.createElementNS(SVG_NS,'rect');
        for (const [key,val] of Object.entries({...box,rx:3})) panel.setAttribute(key,String(val));
        panel.setAttribute('fill', this.theme.colors.background);
        g.insertBefore(panel,dot);
        const text = document.createElementNS(SVG_NS,'text');
        text.setAttribute('fill',this.theme.colors.nodeText);
        text.setAttribute('text-anchor','middle');
        text.setAttribute('font-family',this.theme.fontFamily);
        this.paintLabelLines(text,lines.join('\n'),{x:x+width/2,y:y+height/2},size,'center');
        g.appendChild(text);
        noteBoxes.push(box);
        break;
      }
      // No safe text box: keep the exact caption on its focusable point.
      if (!g.querySelector('text')) g.setAttribute('data-xy-note-overflow','');
      group.appendChild(g);
    }));
    svg.appendChild(group);
  }

  private renderSankey(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.sankey!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('sankey');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = 'Sankey diagram';
    group.appendChild(title);
    const nodes = new Map(chart.nodes.map(node => [node.id, node]));

    for (const link of chart.links) {
      const source = nodes.get(link.source);
      const target = nodes.get(link.target);
      if (!source || !target) continue;
      const sourceX = source.bounds.x + source.bounds.width;
      const targetX = target.bounds.x;
      const control = Math.max(24, (targetX - sourceX) * .46);
      const sourceTop = link.source_y - link.thickness / 2;
      const sourceBottom = link.source_y + link.thickness / 2;
      const targetTop = link.target_y - link.thickness / 2;
      const targetBottom = link.target_y + link.thickness / 2;
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.classList.add('sankey-link');
      path.setAttribute('d', [
        `M ${sourceX} ${sourceTop}`,
        `C ${sourceX + control} ${sourceTop}, ${targetX - control} ${targetTop}, ${targetX} ${targetTop}`,
        `L ${targetX} ${targetBottom}`,
        `C ${targetX - control} ${targetBottom}, ${sourceX + control} ${sourceBottom}, ${sourceX} ${sourceBottom}`,
        'Z',
      ].join(' '));
      path.setAttribute('fill', this.theme.colors.edgeStroke);
      path.setAttribute('fill-opacity', '.38');
      path.setAttribute('stroke', this.theme.colors.edgeStroke);
      path.setAttribute('stroke-opacity', '.5');
      path.setAttribute('stroke-width', '1');
      const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      description.textContent = `${link.source} → ${link.target}: ${link.value}`;
      path.appendChild(description);
      group.appendChild(path);

      if (chart.show_values) {
        const valueLabel = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        valueLabel.classList.add('sankey-link-value');
        valueLabel.setAttribute('text-anchor', 'middle');
        valueLabel.setAttribute('fill', this.theme.colors.nodeText);
        valueLabel.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(valueLabel, String(link.value), { x: (sourceX + targetX) / 2, y: (sourceTop + targetTop) / 2 - 4 }, Math.max(10, this.theme.fontSize - 1));
        group.appendChild(valueLabel);
      }
    }

    const palette = [
      this.theme.colors.nodeFill,
      this.theme.colors.nodeStroke,
      this.theme.colors.arrowFill,
      this.theme.colors.subgraphStroke,
      this.theme.colors.subgraphFill,
    ];
    const lastColumn = Math.max(...chart.nodes.map(node => node.column));
    chart.nodes.forEach((node, index) => {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('sankey-node');
      rect.setAttribute('x', String(node.bounds.x));
      rect.setAttribute('y', String(node.bounds.y));
      rect.setAttribute('width', String(node.bounds.width));
      rect.setAttribute('height', String(node.bounds.height));
      rect.setAttribute('rx', String(Math.min(4, node.bounds.width / 3)));
      rect.setAttribute('fill', palette[index % palette.length]);
      rect.setAttribute('stroke', this.theme.colors.nodeStroke);
      rect.setAttribute('stroke-width', '1.25');
      const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      description.textContent = `${node.id}: ${node.value}`;
      rect.appendChild(description);
      group.appendChild(rect);

      const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      label.classList.add('sankey-label');
      const onRight = node.column < lastColumn;
      label.setAttribute('dy', '.35em');
      label.setAttribute('text-anchor', onRight ? 'start' : 'end');
      label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      this.paintLabelLines(label, node.id, { x: onRight ? node.bounds.x + node.bounds.width + 8 : node.bounds.x - 8, y: node.bounds.y + node.bounds.height / 2 }, Math.max(10, this.theme.fontSize - 1));
      group.appendChild(label);
    });
    svg.appendChild(group);
  }

  private renderQuadrantChart(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.quadrant_chart!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('quadrant-chart');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = chart.title || 'Quadrant chart';
    group.appendChild(title);
    const halfWidth = chart.plot.width / 2;
    const halfHeight = chart.plot.height / 2;
    const cells = [
      { x: chart.plot.x + halfWidth, y: chart.plot.y, label: chart.quadrants[0], opacity: '.34' },
      { x: chart.plot.x, y: chart.plot.y, label: chart.quadrants[1], opacity: '.26' },
      { x: chart.plot.x, y: chart.plot.y + halfHeight, label: chart.quadrants[2], opacity: '.18' },
      { x: chart.plot.x + halfWidth, y: chart.plot.y + halfHeight, label: chart.quadrants[3], opacity: '.22' },
    ];
    for (const [i, cell] of cells.entries()) {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('quadrant-cell');
      rect.setAttribute('x', String(cell.x));
      rect.setAttribute('y', String(cell.y));
      rect.setAttribute('width', String(halfWidth));
      rect.setAttribute('height', String(halfHeight));
      rect.setAttribute('fill', this.theme.colors.subgraphFill);
      rect.setAttribute('fill-opacity', cell.opacity);
      group.appendChild(rect);
      const requestedFill = chart.quadrant_text_fills?.[i] ?? undefined;
      if (cell.label) this.appendQuadrantText(group, cell.label, cell.x + 12, cell.y + 22, 'start',
        isSafeColorValue(requestedFill) ? requestedFill : this.theme.colors.edgeLabel, Math.max(10, this.theme.fontSize - 2));
    }
    const addAxis = (x1: number, y1: number, x2: number, y2: number) => {
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.classList.add('quadrant-axis');
      line.setAttribute('x1', String(x1)); line.setAttribute('y1', String(y1));
      line.setAttribute('x2', String(x2)); line.setAttribute('y2', String(y2));
      line.setAttribute('stroke', this.theme.colors.subgraphStroke);
      line.setAttribute('stroke-width', '1.5');
      group.appendChild(line);
    };
    addAxis(chart.plot.x + halfWidth, chart.plot.y, chart.plot.x + halfWidth, chart.plot.y + chart.plot.height);
    addAxis(chart.plot.x, chart.plot.y + halfHeight, chart.plot.x + chart.plot.width, chart.plot.y + halfHeight);
    if (chart.title) this.appendQuadrantText(group, chart.title, chart.plot.x, chart.plot.y - 24, 'start', this.theme.colors.nodeText, this.theme.fontSize + 2);
    let axisBottom = 0;
    if (chart.x_axis) {
      const [left, right] = chart.x_axis;
      const size = Math.max(10, this.theme.fontSize - 2);
      const first = chart.plot.y + chart.plot.height + 22;
      const measure = (line: string) => Math.max(this.measureText(line, size), Array.from(line).length * size * .61) * 1.1;
      const maxWidth = (text: string) => Math.max(...text.split('\n').map(measure));
      const gap = size + 3;
      const spill = maxWidth(left) + maxWidth(right) + (right ? gap : 0) > chart.plot.width;
      for (const [value, atRight] of [[left, false], [right, true]] as const) {
        const lane = right ? (chart.plot.width - gap) / 2 : chart.plot.width;
        const rows = spill ? wrapGraphemeCaption(value, lane, measure) : value.split('\n');
        const extra = (rows.length - 1) * size * 1.2;
        this.appendQuadrantText(group, rows.join('\n'), chart.plot.x + (atRight ? chart.plot.width : 0),
          first + extra / 2, atRight ? 'end' : 'start', this.theme.colors.nodeText, size);
        axisBottom = Math.max(axisBottom, first + extra + size);
      }
    }
    if (chart.y_axis) {
      this.appendQuadrantText(group, chart.y_axis[0], chart.plot.x - 12, chart.plot.y + chart.plot.height, 'end', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
      this.appendQuadrantText(group, chart.y_axis[1], chart.plot.x - 12, chart.plot.y + 10, 'end', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
    }
    const guideBoxes: Bounds[] = [];
    const labelBounds = (value: string, size: number, x: number, y: number, anchor = 'start'): Bounds => {
      const lines = value.split('\n');
      const width = Math.max(...lines.map(line =>
        Math.max(this.measureText(line, size), line.length * size * 0.61))) * 1.10;
      const height = lines.length * size * 1.26;
      return { x: x - (anchor === 'end' ? width : 0), y: y - size - (lines.length - 1) * size * .60, width, height };
    };
    for (const label of Array.from(group.querySelectorAll<SVGTextElement>('text'))) {
      const spans = Array.from(label.querySelectorAll('tspan'));
      const labelText = spans.length ? spans.map(span => span.textContent ?? '').join('\n') : label.textContent ?? '';
      guideBoxes.push(labelBounds(labelText, Number(label.getAttribute('font-size')),
        Number(label.getAttribute('x')), Number(label.getAttribute('y')), label.getAttribute('text-anchor') ?? 'start'));
    }
    const geometry = chart.points.map((point, index) => {
      const circle = document.createElementNS(SVG_NS, 'circle');
      circle.classList.add('quadrant-point');
      circle.dataset.pointIndex = String(index);
      const { x, y } = point.center;
      const radius = point.radius ?? 5.5;
      const stroke = point.stroke_width ?? 2;
      circle.setAttribute('cx', String(x));
      circle.setAttribute('cy', String(y));
      circle.setAttribute('r', String(radius));
      circle.setAttribute('fill', point.fill_color ?? this.theme.colors.arrowFill);
      circle.setAttribute('stroke', point.stroke_color ?? this.theme.colors.background);
      circle.setAttribute('stroke-width', String(stroke));
      const description = document.createElementNS(SVG_NS, 'title');
      description.textContent = point.label;
      circle.appendChild(description);
      group.appendChild(circle);
      return { point, index, x, y, radius: radius + stroke / 2 };
    });
    const overlaps = (box: Bounds, another: Bounds) =>
      box.x < another.x + another.width + 3 && box.x + box.width + 3 > another.x
      && box.y < another.y + another.height + 3 && box.y + box.height + 3 > another.y;
    const circleDistance = (box: Bounds, x: number, y: number) => Math.hypot(
      Math.max(box.x - x, 0, x - box.x - box.width),
      Math.max(box.y - y, 0, y - box.y - box.height),
    );
    const size = Math.max(10, this.theme.fontSize - 2);
    const { width } = layout.dimensions;
    const height = Math.max(layout.dimensions.height, Math.ceil(axisBottom + 8));
    const accepted: { index: number; value: string; x: number; y: number; line?: [Point, Point] }[] = [];
    const fallback: typeof geometry = [];
    const activeSeparators = [
      { x: chart.plot.x + chart.plot.width / 2 - 1, y: chart.plot.y, width: 2, height: chart.plot.height },
      { x: chart.plot.x, y: chart.plot.y + chart.plot.height / 2 - 1, width: chart.plot.width, height: 2 },
    ];
    for (const item of geometry) {
      const { x, y, radius, point, index } = item;
      const base = labelBounds(point.label, size, 0, 0);
      const make = (bx: number, by: number) => ({ ...base, x: bx, y: by });
      const legacy = labelBounds(point.label, size, x + 8, y - 8);
      const positions = [legacy];
      if (geometry.length <= 160) {
        for (const gap of [6, 15, 28, 43, 64]) for (const [dx, dy] of [
          [1, -1], [-1, -1], [1, 1], [-1, 1], [1, 0], [-1, 0], [0, -1], [0, 1],
        ] as const) {
          const r = radius + gap;
          positions.push(make(
            x + dx * r - (dx < 0 ? base.width : dx === 0 ? base.width / 2 : 0),
            y + dy * r - (dy < 0 ? base.height : dy === 0 ? base.height / 2 : 0),
          ));
        }
      }
      let match = false;
      for (const box of positions) {
        if (box.x < 6 || box.y < 6 || box.x + box.width > width - 6 || box.y + box.height > height - 6
          || guideBoxes.some(b => overlaps(box, b)) || activeSeparators.some(b => overlaps(box, b))
          || geometry.some(g => circleDistance(box, g.x, g.y) < g.radius + 3)) continue;
        const to = { x: Math.min(box.x + box.width, Math.max(box.x, x)), y: Math.min(box.y + box.height, Math.max(box.y, y)) };
        const distance = Math.hypot(to.x - x, to.y - y);
        const from = { x: x + (to.x - x) * radius / distance, y: y + (to.y - y) * radius / distance };
        const dx = to.x - from.x, dy = to.y - from.y;
        const hitsNeighbor = geometry.some(g => {
          if (g.index === index) return false;
          const t = Math.max(0, Math.min(1, ((g.x - from.x) * dx + (g.y - from.y) * dy) / (dx * dx + dy * dy)));
          return Math.hypot(from.x + t * dx - g.x, from.y + t * dy - g.y) < g.radius + 1;
        });
        if (hitsNeighbor) continue;
        guideBoxes.push(box);
        accepted.push({ index, value: point.label, x: box.x, y: box.y - base.y, line: box !== legacy ? [from, to] : undefined });
        match = true;
        break;
      }
      if (!match) fallback.push(item);
    }
    for (const label of accepted) {
      if (!label.line) continue;
      const [from, to] = label.line;
      const lead = document.createElementNS(SVG_NS, 'line');
      lead.classList.add('quadrant-point-leader');
      lead.dataset.pointIndex = String(label.index);
      lead.setAttribute('x1', String(from.x)); lead.setAttribute('y1', String(from.y));
      lead.setAttribute('x2', String(to.x)); lead.setAttribute('y2', String(to.y));
      lead.setAttribute('stroke', this.theme.colors.subgraphStroke);
      lead.setAttribute('stroke-width', '1');
      group.appendChild(lead);
    }
    for (const label of accepted) {
      this.appendQuadrantText(group, label.value, label.x, label.y, 'start', this.theme.colors.nodeText, size, 'quadrant-point-label');
      (group.lastElementChild as SVGTextElement).dataset.pointIndex = String(label.index);
    }
    let finalHeight = height;
    if (fallback.length) {
      const legend = document.createElementNS(SVG_NS, 'g');
      legend.classList.add('quadrant-label-legend');
      let y = height + 14;
      for (const item of fallback) {
        const xNorm = ((item.x - chart.plot.x) / chart.plot.width).toFixed(8).replace(/\.?0+$/, '');
        const yNorm = (1 - (item.y - chart.plot.y) / chart.plot.height).toFixed(8).replace(/\.?0+$/, '');
        this.appendQuadrantText(legend, `[${xNorm}, ${yNorm}]`, 18, y, 'start', this.theme.colors.edgeLabel, size, 'quadrant-legend-position');
        const rows: string[] = [];
        let row = '';
        for (const c of Array.from(item.point.label)) {
          if (c === '\n') { rows.push(row); row = ''; continue; }
          if (row && labelBounds(row + c, size, 0, 0).width > width - 36) {
            const boundary = row.lastIndexOf(' ') + 1 || row.length;
            rows.push(row.slice(0, boundary));
            row = row.slice(boundary);
          }
          row += c;
        }
        rows.push(row);
        const ly = y + 1.4 * size + (rows.length - 1) * size * .6;
        this.appendQuadrantText(legend, rows.join('\n'), 18, ly, 'start', this.theme.colors.nodeText, size, 'quadrant-point-label');
        (legend.lastElementChild as SVGTextElement).dataset.pointIndex = String(item.index);
        y += (rows.length + 2) * size * 1.35;
      }
      group.appendChild(legend);
      finalHeight = y;
    }
    if (finalHeight !== layout.dimensions.height) {
      svg.setAttribute('height', String(finalHeight));
      svg.setAttribute('viewBox', [0, 0, width, finalHeight].join(' '));
    }
    svg.appendChild(group);
  }

  private appendQuadrantText(group: SVGGElement, value: string, x: number, y: number, anchor: string, fill: string, size: number, className?: string): void {
    const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    if (className) text.classList.add(className);
    text.setAttribute('text-anchor', anchor);
    text.setAttribute('fill', fill); text.setAttribute('font-family', this.theme.fontFamily);
    this.paintLabelLines(text, value, { x, y }, size);
    group.appendChild(text);
  }

  private renderBlockDiagram(svg: SVGSVGElement, layout: LayoutResult): void {
    const diagram = layout.block_diagram!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('block-diagram');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = `Block diagram with ${diagram.columns} columns`;
    group.appendChild(title);

    // Every cell — leaf or composite — resolves edges by its own frame; nested
    // cells are looked up by id because a relationship may cross nesting levels.
    const nodeMap = new Map<string, LayoutNode>();
    const containers = new Set<string>();
    const containerObstacles: BlockContainerObstacle[] = [];
    const collectNodes = (blocks: BlockLayout[]): string[] => {
      const ids: string[] = [];
      for (const block of blocks) if (block.children?.length && block.id) containers.add(block.id);
      for (const block of blocks) {
        if (block.id) {
          ids.push(block.id);
          nodeMap.set(block.id, {
            id: block.id,
            label: block.label,
            label_lines: block.label.split('\n'),
            center: { x: block.bounds.x + block.bounds.width / 2, y: block.bounds.y + block.bounds.height / 2 },
            bounds: block.bounds,
            shape: block.shape ?? 'RoundedRect',
          });
        }
        if (block.children?.length) {
          const descendants = collectNodes(block.children);
          ids.push(...descendants);
          containerObstacles.push({
            id: block.id ?? '',
            bounds: block.bounds,
            members: new Set(descendants),
          });
        }
      }
      return ids;
    };
    collectNodes(diagram.blocks);

    // Container frames sit behind the edges; leaves are painted last so their
    // fills stay crisp where an edge crosses a container.
    const drawContainers = (blocks: BlockLayout[]): void => {
      for (const block of blocks) {
        if (!block.children?.length) continue;
        group.appendChild(this.renderBlockContainer(block));
        drawContainers(block.children);
      }
    };
    drawContainers(diagram.blocks);

    const leaves = new Map([...nodeMap].filter(([id]) => !containers.has(id)));
    const lanes = new EdgeLanes(leaves, this.theme, [], layout.edges.length, 'block', [], containerObstacles);
    const shortPaths = shortBlockPaths(diagram.blocks, layout.edges, nodeMap, this.theme);
    for (const [index, path] of shortPaths) lanes.reserve(layout.edges[index], path);
    for (const [index, edge] of layout.edges.entries()) {
      const rendered = this.renderEdge(edge, nodeMap, lanes, shortPaths.get(index));
      rendered.classList.add('block-relationship');
      group.appendChild(rendered);
    }

    lanes.fit(svg);
    const drawLeaves = (blocks: BlockLayout[]): void => {
      for (const block of blocks) {
        if (block.children?.length) {
          drawLeaves(block.children);
          continue;
        }
        const node = nodeMap.get(block.id);
        if (!node) continue;
        const rendered = this.renderNode(node);
        if (block.shape === 'DoubleCircle') {
          // A fixed 6px ring gap leaves room for the centered label.
          rendered.querySelectorAll('circle')[1]?.setAttribute('r', String(block.bounds.width / 2 - 6));
        }
        rendered.classList.add('block-node');
        group.appendChild(rendered);
      }
    };
    drawLeaves(diagram.blocks);
    svg.appendChild(group);
  }

  /** Composite containers render as a framed box with an optional label band.
   * Nested leaves are painted separately so edges can sit between the frame
   * layer and the cell layer. */
  private renderBlockContainer(block: BlockLayout): SVGGElement {
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('block-composite');
    if (block.id) group.setAttribute('id', `block-${block.id}`);
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = block.label || 'Composite block';
    group.appendChild(title);
    const frame = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
    frame.classList.add('block-composite-frame');
    frame.setAttribute('x', String(block.bounds.x));
    frame.setAttribute('y', String(block.bounds.y));
    frame.setAttribute('width', String(block.bounds.width));
    frame.setAttribute('height', String(block.bounds.height));
    frame.setAttribute('rx', String(Math.max(6, this.theme.nodeBorderRadius + 2)));
    frame.setAttribute('fill', this.theme.colors.subgraphFill);
    frame.setAttribute('stroke', this.theme.colors.subgraphStroke);
    frame.setAttribute('stroke-width', '1.5');
    group.appendChild(frame);
    if (block.label) {
      const headerHeight = 8 + block.label.split('\n').length * 18;
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.classList.add('block-composite-label');
      text.setAttribute('text-anchor', 'start');
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('font-family', this.theme.fontFamily);
      text.setAttribute('font-weight', '600');
      this.paintLabelLines(text, block.label, { x: block.bounds.x + 10, y: block.bounds.y + headerHeight / 2 + 4 }, Math.max(10, this.theme.fontSize - 1));
      group.appendChild(text);
    }
    return group;
  }

  private renderKanbanBoard(svg: SVGSVGElement, layout: LayoutResult): void {
    const board = layout.kanban_board!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('kanban-board');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = `Kanban board with ${board.columns.length} columns`;
    group.appendChild(title);
    for (const column of board.columns) {
      const columnGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      columnGroup.classList.add('kanban-column');
      const header = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      header.classList.add('kanban-header');
      header.setAttribute('x', String(column.header.x));
      header.setAttribute('y', String(column.header.y));
      header.setAttribute('width', String(column.header.width));
      header.setAttribute('height', String(column.header.height));
      header.setAttribute('rx', String(Math.max(6, this.theme.nodeBorderRadius)));
      header.setAttribute('fill', this.theme.colors.nodeStroke);
      header.setAttribute('fill-opacity', '.8');
      columnGroup.appendChild(header);
      this.appendKanbanText(columnGroup, column.label, column.header, this.theme.colors.background, this.theme.fontSize, 'kanban-column-label');
      for (const task of column.tasks) {
        const card = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        card.classList.add('kanban-task');
        card.setAttribute('x', String(task.bounds.x));
        card.setAttribute('y', String(task.bounds.y));
        card.setAttribute('width', String(task.bounds.width));
        card.setAttribute('height', String(task.bounds.height));
        card.setAttribute('rx', String(Math.max(6, this.theme.nodeBorderRadius)));
        card.setAttribute('fill', this.theme.colors.nodeFill);
        card.setAttribute('stroke', this.theme.colors.nodeStroke);
        card.setAttribute('stroke-width', '1.5');
        const taskTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
        taskTitle.textContent = task.label;
        card.appendChild(taskTitle);
        columnGroup.appendChild(card);
        this.appendKanbanText(columnGroup, task.label, task.bounds, this.theme.colors.nodeText, this.theme.fontSize - 1, 'kanban-task-label');
        if (task.subtitle) {
          // Subtitle sits in the lower half of the taller card.
          const subtitleBounds = { ...task.bounds, y: task.bounds.y + task.bounds.height / 2 - 4, height: task.bounds.height / 2 };
          const subtitleGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); subtitleGroup.classList.add('kanban-task-subtitle');
          const subtitleText = document.createElementNS('http://www.w3.org/2000/svg', 'text');
          subtitleText.classList.add('kanban-task-subtitle-label');
          subtitleText.setAttribute('text-anchor', 'middle');
          subtitleText.setAttribute('fill', this.theme.colors.edgeLabel);
          subtitleText.setAttribute('font-family', this.theme.fontFamily);
          this.paintLabelLines(subtitleText, task.subtitle, { x: subtitleBounds.x + subtitleBounds.width / 2, y: subtitleBounds.y + subtitleBounds.height / 2 }, Math.max(9, this.theme.fontSize - 3), 'center');
          subtitleGroup.appendChild(subtitleText);
          columnGroup.appendChild(subtitleGroup);
        }
      }
      group.appendChild(columnGroup);
    }
    svg.appendChild(group);
  }

  private renderTreemap(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.treemap!;
    const forest = chart.options?.forest === true;
    const format = chart.options?.value_format === undefined ? undefined : makeTreemapFormatter(chart.options.value_format);
    if (forest) {
      svg.style.backgroundColor = '#fff';
      svg.setAttribute('data-treemap-theme', 'forest');
    }
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('treemap');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = 'Treemap';
    group.appendChild(title);
    const leafPalette = forest ? ['#cde498', '#cdffb2', '#e1edb7', '#a7c884', '#dcf1cb'] : [
      this.theme.colors.nodeFill,
      this.theme.colors.subgraphFill,
      this.theme.colors.arrowFill,
      this.theme.colors.nodeStroke,
      this.theme.colors.edgeStroke,
    ];
    let leafIndex = 0;

    for (const node of chart.nodes) {
      const cell = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      cell.classList.add(node.is_leaf ? 'treemap-leaf' : 'treemap-group');
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.setAttribute('x', String(node.bounds.x));
      rect.setAttribute('y', String(node.bounds.y));
      rect.setAttribute('width', String(node.bounds.width));
      rect.setAttribute('height', String(node.bounds.height));
      rect.setAttribute('rx', String(node.is_leaf ? Math.min(this.theme.nodeBorderRadius, 6) : 5));
      rect.setAttribute('stroke', isSafeColorValue(node.style?.stroke) ? node.style.stroke : forest ? '#326932' : this.theme.colors.nodeStroke);
      rect.setAttribute('stroke-width', node.style?.stroke_width ?? (node.is_leaf ? '1.25' : '1.5'));
      const fillColor = isSafeColorValue(node.style?.fill) ? node.style.fill : node.is_leaf
        ? leafPalette[leafIndex % leafPalette.length]! : forest ? '#a7c884' : this.theme.colors.subgraphFill;
      rect.setAttribute('fill', fillColor);
      if (node.is_leaf) {
        rect.setAttribute('fill-opacity', '.84');
        leafIndex += 1;
      } else {
        rect.setAttribute('fill-opacity', '.18');
      }
      const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      const value = format?.(node.value) ?? String(node.value);
      description.textContent = `${node.label}: ${value}`;
      if (format) cell.setAttribute('data-treemap-raw-value', String(node.value));
      rect.appendChild(description);
      cell.appendChild(rect);
      const styledGroupHeader = !node.is_leaf && isSafeColorValue(node.style?.fill);
      if (styledGroupHeader && node.bounds.height >= 24) {
        const headerBand = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        headerBand.classList.add('treemap-group-header');
        headerBand.setAttribute('x', String(node.bounds.x));
        headerBand.setAttribute('y', String(node.bounds.y));
        headerBand.setAttribute('width', String(node.bounds.width));
        headerBand.setAttribute('height', String(Math.min(22, node.bounds.height)));
        headerBand.setAttribute('rx', '5');
        headerBand.setAttribute('fill', fillColor);
        headerBand.setAttribute('fill-opacity', '.92');
        cell.appendChild(headerBand);
      }
      const left = node.bounds.width < 72 ? 5 : 8;
      if (node.bounds.width >= 37 && node.bounds.height >= 28) {
        const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        text.classList.add(node.is_leaf ? 'treemap-leaf-label' : 'treemap-group-label');
        const headerOpacity = node.is_leaf ? .84 : styledGroupHeader ? .92 : .18;
        text.setAttribute('fill', isSafeColorValue(node.style?.color) ? node.style.color
          : forest ? '#15391d' : treemapReadableInk(fillColor, this.theme.colors.background, headerOpacity)
            ?? (node.is_leaf ? this.theme.colors.nodeText : this.theme.colors.edgeLabel));
        text.setAttribute('font-family', this.theme.fontFamily);
        text.setAttribute('font-weight', node.is_leaf ? '600' : '700');
        const size = Math.max(10, this.theme.fontSize - (node.is_leaf ? 1 : 2));
        const caption = (format || node.is_leaf)
          ? this.fitFormattedTreemapCaption(node.label, value, node.bounds.width - 2 * left, size,
            node.is_leaf ? node.bounds.height : 0)
          : this.fitTreemapGroupCaption(node.label, node.bounds.width - 2 * left, size);
        if (caption) {
          const lineCount = caption.text.split('\n').length;
          const anchorY = node.bounds.y + (node.is_leaf ? 19 : 16) + ((lineCount - 1) * caption.size * 1.2) / 2;
          this.paintLabelLines(text, caption.text, { x: node.bounds.x + left, y: anchorY }, caption.size);
          cell.appendChild(text);
        }
      }
      group.appendChild(cell);
    }
    svg.appendChild(group);
  }

  /** Prefer a second line over dropping or corrupting the displayed value. */
  private fitFormattedTreemapCaption(label: string, value: string, width: number, size: number,
    leafHeight: number): { text: string; size: number } | undefined {
    const measure = (text: string, px: number) => this.measureText(text, px) * 1.08;
    if (label.includes('\n')) {
      const explicitLines = label
        .split('\n')
        .map(line => line.replace(/[ \t]+/g, ' ').trim())
        .filter(Boolean);
      if (explicitLines.length >= 2) {
        const inlineValue = [...explicitLines.slice(0, -1), `${explicitLines[explicitLines.length - 1]!} · ${value}`];
        const stackedValue = [...explicitLines, value];
        for (const candidate of [inlineValue, stackedValue]) {
          for (let px = size; px >= 8.5; px -= .5) {
            const fitsHeight = leafHeight <= 0 || candidate.length * px * 1.2 + 12 <= leafHeight;
            if (fitsHeight && candidate.every(line => measure(line, px) <= width)) {
              return { text: candidate.join('\n'), size: px };
            }
          }
        }
      }
    }
    const orig = label.replace(/\s+/g, ' ').trim();
    const full = `${orig} · ${value}`;
    if (measure(full, size) <= width) return { text: full, size };
    const glyphs = Array.from(orig);
    const shorten = (tail: string, px: number): string => {
      let lo = 0, hi = glyphs.length + 1;
      while (hi - lo > 1) {
        const mid = (hi + lo) >> 1;
        if (measure(glyphs.slice(0, mid).join('') + tail, px) <= width) lo = mid;
        else hi = mid;
      }
      return lo ? glyphs.slice(0, lo).join('') + tail : '';
    };
    if (leafHeight >= 38) {
      for (let px = Math.min(size, 14); px >= 8.5; px -= .5) {
        if (measure(value, px) > width) continue;
        const first = measure(orig, px) <= width ? orig : shorten('…', px);
        return { text: first ? first + '\n' + value : value, size: px };
      }
    } else {
      for (let px = Math.min(size, 14); px >= 8.5; px -= .5) {
        if (measure(value, px) > width) continue;
        const compact = shorten(`… · ${value}`, px);
        return { text: compact || value, size: px };
      }
    }
    // The full label and complete value are still available in the SVG title.
    return undefined;
  }

  private fitTreemapGroupCaption(label: string, width: number, size: number): { text: string; size: number } | undefined {
    const measure = (text: string, px: number) => this.measureText(text, px) * 1.08;
    if (label.includes('\n')) {
      const explicitLines = label
        .split('\n')
        .map(line => line.replace(/[ \t]+/g, ' ').trim())
        .filter(Boolean);
      if (explicitLines.length >= 2) {
        for (let px = size; px >= 8.5; px -= .5) {
          if (explicitLines.every(line => measure(line, px) <= width)) {
            return { text: explicitLines.join('\n'), size: px };
          }
        }
      }
    }
    const orig = label.replace(/\s+/g, ' ').trim();
    if (measure(orig, size) <= width) return { text: orig, size };
    for (let px = Math.min(size, 14); px >= 8.5; px -= .5) {
      if (measure(orig, px) <= width) return { text: orig, size: px };
    }
    const glyphs = Array.from(orig);
    let lo = 0, hi = glyphs.length + 1;
    while (hi - lo > 1) {
      const mid = (hi + lo) >> 1;
      if (measure(glyphs.slice(0, mid).join('') + '…', 8.5) <= width) lo = mid;
      else hi = mid;
    }
    return lo ? { text: glyphs.slice(0, lo).join('') + '…', size: 8.5 } : undefined;
  }

  private renderRadar(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.radar!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('radar');
    const accessibleTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    accessibleTitle.textContent = chart.title || 'Radar chart';
    group.appendChild(accessibleTitle);
    const point = (x: number, y: number) => `${x},${y}`;
    const graticuleShape = chart.graticule ?? 'circle';
    const rings = Math.max(1, Math.round(chart.ticks ?? 5));

    for (let ring = 1; ring <= rings; ring += 1) {
      const scale = ring / rings;
      if (graticuleShape === 'circle') {
        const grid = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        grid.classList.add('radar-grid');
        grid.setAttribute('cx', String(chart.center.x));
        grid.setAttribute('cy', String(chart.center.y));
        grid.setAttribute('r', String(chart.radius * scale));
        grid.setAttribute('fill', 'none');
        grid.setAttribute('stroke', this.theme.colors.edgeStroke);
        grid.setAttribute('stroke-opacity', scale === 1 ? '.72' : '.32');
        grid.setAttribute('stroke-width', scale === 1 ? '1.4' : '1');
        group.appendChild(grid);
      } else {
        const grid = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        grid.classList.add('radar-grid');
        grid.setAttribute('points', chart.axes.map(axis => point(
          chart.center.x + (axis.end.x - chart.center.x) * scale,
          chart.center.y + (axis.end.y - chart.center.y) * scale,
        )).join(' '));
        grid.setAttribute('fill', 'none');
        grid.setAttribute('stroke', this.theme.colors.edgeStroke);
        grid.setAttribute('stroke-opacity', scale === 1 ? '.72' : '.32');
        grid.setAttribute('stroke-width', scale === 1 ? '1.4' : '1');
        group.appendChild(grid);
      }
    }

    for (const axis of chart.axes) {
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.classList.add('radar-axis');
      line.setAttribute('x1', String(chart.center.x));
      line.setAttribute('y1', String(chart.center.y));
      line.setAttribute('x2', String(axis.end.x));
      line.setAttribute('y2', String(axis.end.y));
      line.setAttribute('stroke', this.theme.colors.edgeStroke);
      line.setAttribute('stroke-opacity', '.54');
      line.setAttribute('stroke-width', '1');
      group.appendChild(line);

      const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      label.classList.add('radar-axis-label');
      label.setAttribute('text-anchor', Math.abs(axis.label_position.x - chart.center.x) < 8 ? 'middle' : axis.label_position.x > chart.center.x ? 'start' : 'end');
      label.setAttribute('dominant-baseline', axis.label_position.y > chart.center.y + 8 ? 'hanging' : axis.label_position.y < chart.center.y - 8 ? 'auto' : 'middle');
      label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      label.setAttribute('font-weight', '600');
      this.paintLabelLines(label, axis.label, { x: axis.label_position.x, y: axis.label_position.y }, Math.max(10, this.theme.fontSize - 1));
      group.appendChild(label);
    }

    const palette = ['#8b5cf6', '#38bdf8', '#f472b6', '#fbbf24', '#34d399', '#fb7185'];
    chart.curves.forEach((curve, index) => {
      const curveGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      curveGroup.classList.add('radar-curve');
      const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
      polygon.setAttribute('points', curve.points.map(value => point(value.x, value.y)).join(' '));
      polygon.setAttribute('fill', palette[index % palette.length]!);
      polygon.setAttribute('fill-opacity', '.2');
      polygon.setAttribute('stroke', palette[index % palette.length]!);
      polygon.setAttribute('stroke-width', '2.25');
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      title.classList.add('radar-curve-title');
      title.textContent = curve.label;
      polygon.appendChild(title);
      curveGroup.appendChild(polygon);
      for (const value of curve.points) {
        const dot = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        dot.classList.add('radar-point');
        dot.setAttribute('cx', String(value.x));
        dot.setAttribute('cy', String(value.y));
        dot.setAttribute('r', '3');
        dot.setAttribute('fill', palette[index % palette.length]!);
        curveGroup.appendChild(dot);
      }
      group.appendChild(curveGroup);
    });

    if (chart.title) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      title.classList.add('radar-title');
      title.setAttribute('text-anchor', 'middle');
      title.setAttribute('fill', this.theme.colors.nodeText);
      title.setAttribute('font-family', this.theme.fontFamily);
      title.setAttribute('font-weight', '700');
      this.paintLabelLines(title, chart.title, { x: chart.center.x, y: Math.max(28, chart.center.y - chart.radius - 68) }, this.theme.fontSize + 3);
      group.appendChild(title);
    }
    if (chart.show_legend !== false) {
      this.renderRadarLegend(svg, group, layout.dimensions, chart.curves.map(curve => curve.label), palette);
    }
    svg.appendChild(group);
  }

  private renderRadarLegend(
    svg: SVGSVGElement, group: SVGGElement, frame: LayoutResult['dimensions'],
    labels: readonly string[], palette: readonly string[],
  ): void {
    const size = Math.max(10, this.theme.fontSize - 1);
    const gap = 22;
    const mark = 28;
    const available = frame.width - 48;
    const measure = (label: string) => Math.max(this.measureText(label, size), Array.from(label).length * size * .61) * 1.08;
    const items = labels.map((label, i) => {
      const lines = wrapGraphemeCaption(label, available - mark, measure);
      return { i, lines, width: Math.max(...lines.map(measure)) + mark, color: palette[i % palette.length]! };
    });
    const rows: (typeof items)[] = [];
    let row: typeof items = [];
    let used = 0;
    for (const item of items) {
      if (row.length && used + gap + item.width > available) {
        rows.push(row);
        row = [];
        used = 0;
      }
      used += item.width + (row.length ? gap : 0);
      row.push(item);
    }
    if (row.length) rows.push(row);
    if (!rows.length) return;

    const legend = document.createElementNS(SVG_NS, 'g');
    legend.classList.add('radar-legend');
    legend.setAttribute('role', 'list');
    let y = frame.height - 10;
    for (const entries of rows) {
      const width = entries.reduce((sum, item) => sum + item.width, 0) + (entries.length - 1) * gap;
      let x = (frame.width - width) / 2;
      for (const item of entries) {
        const entry = document.createElementNS(SVG_NS, 'g');
        entry.classList.add('radar-legend-item');
        entry.dataset.curveIndex = String(item.i);
        entry.setAttribute('role', 'listitem');
        const swatch = document.createElementNS(SVG_NS, 'line');
        swatch.classList.add('radar-legend-swatch');
        const baseline = y - size * .32;
        swatch.setAttribute('x1', String(x)); swatch.setAttribute('x2', String(x + 18));
        swatch.setAttribute('y1', String(baseline)); swatch.setAttribute('y2', String(baseline));
        swatch.setAttribute('stroke', item.color);
        swatch.setAttribute('stroke-width', '2.25');
        swatch.setAttribute('stroke-linecap', 'round');
        entry.appendChild(swatch);
        const text = document.createElementNS(SVG_NS, 'text');
        text.classList.add('radar-legend-label');
        text.setAttribute('fill', this.theme.colors.nodeText);
        text.setAttribute('font-family', this.theme.fontFamily);
        const baselineShift = (item.lines.length - 1) * size * .6;
        this.paintLabelLines(text, item.lines.join('\n'), { x: x + mark, y: y + baselineShift }, size);
        entry.appendChild(text);
        legend.appendChild(entry);
        x += item.width + gap;
      }
      y += Math.max(...entries.map(item => item.lines.length)) * size * 1.2 + 10;
    }
    group.appendChild(legend);
    const height = Math.ceil(y + 8);
    svg.setAttribute('height', String(height));
    svg.setAttribute('viewBox', [0, 0, frame.width, height].join(' '));
  }

  private renderPacket(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.packet!;
    const background = this.theme.colors.background;
    const preferredInk = this.theme.colors.nodeText;
    const canvasInk = packetInk(preferredInk, background);
    const requested = isHexColor(chart.leading_bit_color) ? chart.leading_bit_color : undefined;
    const leadingInk = requested ? packetInk(requested, background, undefined, 1, true) : undefined;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('packet');
    const accessibleTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    accessibleTitle.textContent = chart.title || 'Packet diagram';
    group.appendChild(accessibleTitle);

    if (chart.title) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      title.classList.add('packet-title');
      title.setAttribute('text-anchor', 'middle');
      title.setAttribute('fill', canvasInk);
      title.setAttribute('font-family', this.theme.fontFamily);
      title.setAttribute('font-weight', '700');
      this.paintLabelLines(title, chart.title, { x: layout.dimensions.width / 2, y: 56 }, this.theme.fontSize + 3);
      group.appendChild(title);
    }

    const palette = [this.theme.colors.nodeFill, this.theme.colors.subgraphFill, this.theme.colors.arrowFill, this.theme.colors.nodeStroke];
    const font = Math.max(10, this.theme.fontSize - 1);
    const measure = (value: string, size: number): number =>
      Math.max(this.measureText(value, size, 600) * 1.06,
        [...value].reduce((sum, c) => sum + (/[^\u0000-\u00ff]/u.test(c) ? 1 : .57), 0) * size);
    const makeText = (kind: string, align: string, weight = '600'): SVGTextElement => {
      const label = document.createElementNS(SVG_NS, 'text');
      label.classList.add(kind);
      label.setAttribute('text-anchor', align);
      label.setAttribute('fill', canvasInk);
      label.setAttribute('font-family', this.theme.fontFamily);
      label.setAttribute('font-weight', weight);
      return label;
    };
    for (const bit of chart.bit_labels ?? []) {
      const label = makeText('packet-bit-number', 'middle', '500');
      if (bit.leading && requested && leadingInk) {
        label.setAttribute('fill', leadingInk);
        label.setAttribute('data-packet-requested-fill', requested);
      }
      const value = String(bit.bit);
      // Dense absolute numbering must stay inside its own column.
      const size = Math.min(10, 26 / value.length);
      this.paintLabelLines(label, value, bit.center, size, 'center');
      group.appendChild(label);
    }
    const notes = document.createElementNS(SVG_NS, 'g');
    notes.classList.add('packet-field-notes');
    const gutter = 40;
    const lastRowBottom = chart.repeat_segment_keys
      ? chart.fields.reduce((bottom, field) => field.segments.reduce((n, b) => Math.max(n, b.y + b.height), bottom), 0)
      : undefined;
    let notesBottom = lastRowBottom === undefined ? layout.dimensions.height + 6 : lastRowBottom + 22;
    const panelInk = palette.map(fill => packetInk(preferredInk, background, fill, .82));
    chart.fields.forEach((field, fieldIndex) => {
      const fieldGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      fieldGroup.classList.add('packet-field');
      field.segments.forEach(bounds => {
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.classList.add('packet-segment');
        rect.setAttribute('x', String(bounds.x));
        rect.setAttribute('y', String(bounds.y));
        rect.setAttribute('width', String(bounds.width));
        rect.setAttribute('height', String(bounds.height));
        rect.setAttribute('rx', String(Math.min(this.theme.nodeBorderRadius, 5)));
        rect.setAttribute('fill', palette[fieldIndex % palette.length]!);
        rect.setAttribute('fill-opacity', '.82');
        rect.setAttribute('stroke', this.theme.colors.nodeStroke);
        rect.setAttribute('stroke-width', '1.25');
        const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
        description.textContent = `${field.start}-${field.end}: ${field.label}`;
        rect.appendChild(description);
        fieldGroup.appendChild(rect);

      });
      const lines = field.label.split('\n');
      const width = Math.max(...lines.map(line => measure(line, font)));
      // Keep a single inline caption on the first segment that can fully contain it.
      // Both ends of a split field need a visible identity; a colored
      // box alone is ambiguous when two fields share a palette color.
      const repeats = chart.repeat_segment_keys && field.segments.length > 1;
      const inline = repeats ? undefined : field.segments.find(bounds => width + 12 <= bounds.width
        && lines.length * font * 1.2 + 8 <= bounds.height);
      if (inline) {
        const label = makeText('packet-field-label', 'middle');
        label.setAttribute('fill', panelInk[fieldIndex % palette.length]!);
        label.setAttribute('dominant-baseline', 'middle');
        this.paintLabelLines(label, field.label, {
          x: inline.x + inline.width / 2, y: inline.y + inline.height / 2,
        }, font);
        fieldGroup.appendChild(label);
      } else if (field.segments.length) {
        // A keyed visible note retains the full caption and exact range. Do
        // not make neighboring bits wider or paint a label over another field.
        const blocks = repeats ? field.segments
          : [field.segments.reduce((max, part) => part.width > max.width ? part : max)];
        const index = String(fieldIndex + 1);
        const keyFont = Math.min(font, 10);
        const range = `${field.start}-${field.end}`;
        for (const bounds of blocks) {
          const key = makeText('packet-field-key', 'middle');
          key.setAttribute('fill', panelInk[fieldIndex % palette.length]!);
          key.setAttribute('data-bit-range', range);
          this.paintLabelLines(key, measure(index, keyFont) <= bounds.width - 4 ? index : [...index].join('\n'), {
            x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2,
          }, keyFont, 'center');
          fieldGroup.appendChild(key);
        }
        const rangeLabel = field.start === field.end ? String(field.start) : `${field.start}–${field.end}`;
        const caption = `${index} · ${rangeLabel}: ${field.label}`;
        const note = makeText('packet-field-note', 'start');
        note.setAttribute('data-bit-range', range);
        const rows = wrapGraphemeCaption(caption, layout.dimensions.width - 2 * gutter, text => measure(text, font));
        const rowHeight = font * 1.2;
        this.paintLabelLines(note, rows.join('\n'), {
          x: gutter, y: notesBottom + rows.length * rowHeight / 2,
        }, font, 'center');
        notesBottom += rows.length * rowHeight + 6;
        notes.appendChild(note);
      }
      group.appendChild(fieldGroup);
    });
    if (notes.childElementCount) {
      group.appendChild(notes);
      const height = notesBottom + 12;
      svg.setAttribute('height', String(height));
      svg.setAttribute('viewBox', `0 0 ${layout.dimensions.width} ${height}`);
    }
    svg.appendChild(group);
  }

  private renderVenn(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.venn!;
    const group = document.createElementNS(SVG_NS, 'g');
    group.classList.add('venn');
    const title = document.createElementNS(SVG_NS, 'title');
    title.textContent = chart.title || 'Venn diagram';
    group.appendChild(title);
    const palette = ['#8b5cf6', '#38bdf8', '#f472b6', '#fbbf24'];
    const byId = new Map(chart.sets.map(set => [set.id, set]));
    chart.sets.forEach((set, index) => {
      const setGroup = document.createElementNS(SVG_NS, 'g');
      setGroup.classList.add('venn-set');
      const circle = document.createElementNS(SVG_NS, 'circle');
      circle.setAttribute('cx', String(set.center.x));
      circle.setAttribute('cy', String(set.center.y));
      circle.setAttribute('r', String(set.radius));
      circle.setAttribute('fill', palette[index % palette.length]!);
      circle.setAttribute('fill-opacity', '.25');
      circle.setAttribute('stroke', palette[index % palette.length]!);
      circle.setAttribute('stroke-width', '2');
      if (set.size !== undefined) {
        setGroup.setAttribute('data-venn-set', set.id);
        circle.setAttribute('data-venn-area', String(set.size));
        const other = chart.sets[0];
        if (index === 1 && other?.radius === set.radius && other.center.x === set.center.x) {
          circle.setAttribute('fill-opacity', '0');
          circle.setAttribute('stroke-dasharray', '6 4');
        }
      }
      setGroup.appendChild(circle);
      group.appendChild(setGroup);
    });
    const captionWidth = (line: string, size: number) =>
      Math.max(this.measureText(line, size), line.length * size * .6) * 1.14;
    const fitNote = (id: string, label: string, size: number, maxWidth: number) => {
      const rows = wrapGraphemeCaption(label, maxWidth, line => captionWidth(line, size));
      return { id, label, rows, height: rows.length * size * 1.3,
        width: Math.max(...rows.map(line => captionWidth(line, size))) };
    };
    const entries = [
      ...chart.sets.map(set => ({ label: set.label, ids: [set.id], at: set.center, type: 'set', area: set.size, notes: set.notes })),
      ...chart.unions.map(union => ({
        label: union.label, ids: [...new Set(union.member_ids ?? [])],
        at: union.position, type: 'union', area: union.size, notes: union.notes,
      })),
    ].map((item, index) => {
      const size = this.theme.fontSize + (item.type === 'union' ? 1 : 0);
      const lines = item.label.split('\n');
      const titleHeight = lines.length * size * 1.3;
      const noteSize = Math.max(10, size - 1);
      const notes = (item.notes ?? []).map(({id, label}) => fitNote(id, label, noteSize, 155));
      const titleWidth = Math.max(...lines.map(line => captionWidth(line, size)));
      const width = Math.max(titleWidth, ...notes.map(note => note.width));
      const height = titleHeight + notes.reduce((total, note) => total + note.height + 4, 0);
      return { ...item, index, size, width, height, titleWidth, titleHeight, noteSize, notes };
    });
    const positions = new Map<number, Bounds>();
    const occupied: Bounds[] = [];
    const sorted = [...entries].sort((a, b) => b.ids.length - a.ids.length || b.width - a.width || a.index - b.index);
    // Only search a bounded number of regions; any label with no safe room
    // remains readable in a keyed legend, never assigned to the wrong arcs.
    if (chart.sets.length <= 8) {
      for (const item of sorted.slice(0, 64)) {
        if (!item.ids.length || !item.ids.every(id => byId.has(id))) continue;
        const place = (width: number, height: number) =>
          vennRegionLabel(chart.sets, item.ids, width, height, item.at, occupied);
        let result = place(item.width, item.height);
        // When a multi-word union/set title is just slightly too wide for a
        // single line inside its overlap crescent, try wrapping cleanly into 2
        // lines at word/separator boundaries before falling back to the legend.
        if (!result && /[\s\-/]/.test(item.label) && !item.label.includes('\n')) {
          const tryWidths = [Math.ceil(item.titleWidth * 0.68), 112, 92, 76];
          for (const maxW of tryWidths) {
            const wrapped = wrapGraphemeCaption(item.label, maxW, line => captionWidth(line, item.size));
            if (wrapped.length < 2 || wrapped.length > 2) continue;
            // Never break inside a word just to squeeze an oversized phrase in.
            const rejoined = wrapped.join(' ').replace(/\s+/g, ' ');
            const normalized = item.label.replace(/\s+/g, ' ');
            if (rejoined !== normalized && wrapped.join('') !== item.label) continue;
            const newTitleW = Math.max(...wrapped.map(line => captionWidth(line, item.size)));
            const newTitleH = wrapped.length * item.size * 1.3;
            const width = Math.max(newTitleW, ...item.notes.map(note => note.width));
            const height = newTitleH + item.notes.reduce((total, note) => total + note.height + 4, 0);
            result = place(width, height);
            if (result) {
              item.label = wrapped.join('\n');
              item.titleWidth = newTitleW;
              item.titleHeight = newTitleH;
              item.width = width;
              item.height = height;
              break;
            }
          }
        }
        // A crescent can be too narrow for the same phrasing on one line.
        // Reflow the entire group before sending any of its notes to the legend.
        if (!result && item.notes.length) {
          for (const maxWidth of [118, 98, 82, 66]) {
            const reflowed = item.notes.map(n => fitNote(n.id, n.label, item.noteSize, maxWidth));
            const width = Math.max(item.titleWidth, ...reflowed.map(note => note.width));
            const height = item.titleHeight + reflowed.reduce((total, note) => total + note.height + 4, 0);
            result = place(width, height);
            if (result) { item.notes = reflowed; break; }
          }
        }
        if (result) { occupied.push(result); positions.set(item.index, result); }
      }
    }
    const makeText = (item: (typeof entries)[number]): SVGTextElement => {
      const text = document.createElementNS(SVG_NS, 'text');
      text.classList.add(item.type === 'set' ? 'venn-set-label' : 'venn-union-label');
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('font-family', this.theme.fontFamily);
      text.setAttribute('font-weight', '700');
      if (item.ids.length) text.setAttribute('data-member-ids', item.ids.join(' '));
      if (item.area !== undefined) text.setAttribute('data-venn-area', String(item.area));
      return text;
    };
    const makeNote = (item: (typeof entries)[number], id: string) => {
      const note = document.createElementNS(SVG_NS, 'text');
      note.classList.add('venn-annotation');
      note.setAttribute('data-note-id', id);
      note.setAttribute('data-member-ids', item.ids.join(' '));
      note.setAttribute('fill', this.theme.colors.edgeLabel);
      note.setAttribute('font-family', this.theme.fontFamily);
      note.setAttribute('font-weight', '400');
      return note;
    };
    const legend = document.createElementNS(SVG_NS, 'g');
    legend.classList.add('venn-legend');
    let newHeight = Math.max(70, ...chart.sets.map(set => set.center.y + set.radius)) + 16;
    const wrap = (value: string, size: number): string[] => value.split('\n').flatMap(line => {
      const rows: string[] = [];
      let row = '';
      const limit = layout.dimensions.width - 48;
      for (const c of Array.from(line)) {
        if (row && Math.max(this.measureText(row + c, size), (row.length + c.length) * size * .6) > limit) {
          const boundary = Math.max(row.lastIndexOf(' '), row.lastIndexOf('\t')) + 1;
          const split = boundary || row.length;
          rows.push(row.slice(0, split));
          row = row.slice(split);
        }
        row += c;
      }
      rows.push(row);
      return rows;
    });
    const legendText = (node: SVGTextElement, value: string, size: number, indent = 0): void => {
      const lines = indent ? wrapGraphemeCaption(value, layout.dimensions.width - 48 - indent,
        line => captionWidth(line, size)) : wrap(value, size);
      node.setAttribute('text-anchor', 'start');
      const step = size * 1.25;
      newHeight += step;
      const y = newHeight + (lines.length - 1) * step / 2;
      this.paintLabelLines(node, lines.join('\n'), { x: 24 + indent, y }, size);
      newHeight += (lines.length - 1) * step;
      legend.appendChild(node);
    };
    for (const item of entries) {
      const text = makeText(item);
      const position = positions.get(item.index);
      if (position) {
        text.setAttribute('text-anchor', 'middle');
        const x = position.x + position.width / 2;
        this.paintLabelLines(text, item.label, { x, y: position.y + item.titleHeight / 2 }, item.size, 'center');
        group.appendChild(text);
        let top = position.y + item.titleHeight;
        for (const note of item.notes) {
          const node = makeNote(item, note.id);
          node.setAttribute('text-anchor', 'middle');
          this.paintLabelLines(node, note.rows.join('\n'), { x, y: top + 4 + note.height / 2 }, item.noteSize, 'center');
          group.appendChild(node);
          top += 4 + note.height;
        }
      } else {
        newHeight += 8;
        const key = makeText(item);
        key.setAttribute('class', 'venn-legend-key');
        const names = item.ids.map(id => byId.get(id)?.label ?? id);
        const legendLabel = names.length ? names.join(' ∩ ') : 'Unmapped overlap';
        const fullKey = item.area === undefined ? legendLabel : `${legendLabel} · ${item.area}`;
        if (item.notes.length && item.label === legendLabel) {
          legendText(text, fullKey, item.size);
        } else {
          legendText(key, fullKey, this.theme.fontSize);
          if (item.notes.length) newHeight += 3;
          legendText(text, item.label, item.size);
        }
        for (const note of item.notes) {
          newHeight += 3;
          legendText(makeNote(item, note.id), note.label, item.noteSize, 12);
        }
      }
    }
    if (legend.childElementCount) {
      group.appendChild(legend);
      const height = Math.max(layout.dimensions.height, newHeight + 20);
      svg.setAttribute('height', String(height));
      svg.setAttribute('viewBox', [0, 0, layout.dimensions.width, height].join(' '));
    }
    if (chart.title) {
      const text = document.createElementNS(SVG_NS, 'text');
      text.classList.add('venn-title');
      text.setAttribute('text-anchor', 'middle');
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('font-family', this.theme.fontFamily);
      text.setAttribute('font-weight', '700');
      this.paintLabelLines(text, chart.title, { x: layout.dimensions.width / 2, y: 58 }, this.theme.fontSize + 3);
      group.appendChild(text);
    }
    svg.appendChild(group);
  }

  private renderCynefin(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.cynefin!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('cynefin');
    const accessibleTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    accessibleTitle.textContent = chart.title || 'Cynefin framework';
    group.appendChild(accessibleTitle);

    const defs = document.createElementNS('http://www.w3.org/2000/svg', 'defs');
    const marker = document.createElementNS('http://www.w3.org/2000/svg', 'marker');
    marker.setAttribute('id', 'cynefin-arrow'); marker.setAttribute('viewBox', '0 0 10 10'); marker.setAttribute('refX', '8'); marker.setAttribute('refY', '5'); marker.setAttribute('markerWidth', '6'); marker.setAttribute('markerHeight', '6'); marker.setAttribute('orient', 'auto');
    const markerPath = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    markerPath.setAttribute('d', 'M 0 0 L 10 5 L 0 10 z'); markerPath.setAttribute('fill', this.theme.colors.edgeStroke);
    marker.appendChild(markerPath); defs.appendChild(marker); group.appendChild(defs);

    const domains = new Map(chart.domains.map(domain => [domain.id, domain]));
    const confusion = domains.get('confusion');
    const text = (value: string, x: number, y: number, className: string, size: number, weight = '500', parent: SVGElement = group) => {
      const element = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      element.classList.add(className);
      element.setAttribute('text-anchor', 'middle');
      element.setAttribute('fill', this.theme.colors.nodeText); element.setAttribute('font-family', this.theme.fontFamily);
      element.setAttribute('font-weight', weight);
      this.paintLabelLines(element, value, { x, y }, size);
      parent.appendChild(element);
    };

    const domainLayer = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    const itemLayer = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    const confusionLayer = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    const transitionLayer = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.append(domainLayer, itemLayer, confusionLayer, transitionLayer);

    const itemObstacles: Bounds[] = [];
    const titleObstacles: Bounds[] = [];
    const domainItemBoxes = new Map<string, Bounds[]>();
    if (chart.title) {
      const titleW = this.measureText(chart.title, this.theme.fontSize + 5) + 16;
      titleObstacles.push({ x: layout.dimensions.width / 2 - titleW / 2, y: 20, width: titleW, height: 28 });
    }

    const paintDomain = (domain: (typeof chart.domains)[number], targetLayer: SVGGElement, itemsTarget: SVGGElement) => {
      const element = document.createElementNS('http://www.w3.org/2000/svg', domain.id === 'confusion' ? 'ellipse' : 'rect');
      element.classList.add('cynefin-domain');
      if (domain.id === 'confusion') element.classList.add('cynefin-confusion');
      if (domain.id === 'confusion') {
        element.setAttribute('cx', String(domain.bounds.x + domain.bounds.width / 2)); element.setAttribute('cy', String(domain.bounds.y + domain.bounds.height / 2));
        element.setAttribute('rx', String(domain.bounds.width / 2)); element.setAttribute('ry', String(domain.bounds.height / 2));
      } else {
        element.setAttribute('x', String(domain.bounds.x)); element.setAttribute('y', String(domain.bounds.y));
        element.setAttribute('width', String(domain.bounds.width)); element.setAttribute('height', String(domain.bounds.height)); element.setAttribute('rx', '18');
      }
      element.setAttribute('fill', this.theme.colors.subgraphFill); element.setAttribute('fill-opacity', domain.id === 'confusion' ? '.88' : '.42');
      element.setAttribute('stroke', this.theme.colors.subgraphStroke); element.setAttribute('stroke-width', domain.id === 'confusion' ? '2' : '1.25');
      targetLayer.appendChild(element);
      const headerSize = Math.max(11, this.theme.fontSize - 1);
      const headerX = domain.bounds.x + domain.bounds.width / 2;
      const headerY = domain.bounds.y + 31;
      text(domain.label, headerX, headerY, 'cynefin-domain-label', headerSize, '700', targetLayer);
      const headerW = this.measureText(domain.label, headerSize) + 12;
      titleObstacles.push({ x: headerX - headerW / 2, y: headerY - headerSize, width: headerW, height: headerSize + 6 });

      let itemCursorY = domain.bounds.y + (domain.id === 'confusion' ? 40 : 49);
      const boxes: Bounds[] = [];
      for (const item of domain.items) {
        const itemGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); itemGroup.classList.add('cynefin-item');
        const itemLines = item.label.split('\n');
        const longest = Math.max(...itemLines.map(line => this.measureText(line, this.theme.fontSize - 2)));
        const width = Math.min(domain.bounds.width - 36, Math.max(108, longest + 26));
        const itemHeight = Math.max(26, itemLines.length * 15 + 9);
        const center = { x: domain.bounds.x + domain.bounds.width / 2, y: itemCursorY + itemHeight / 2 };
        itemCursorY += itemHeight + 8;
        const itemBox = { x: center.x - width / 2, y: center.y - itemHeight / 2, width, height: itemHeight };
        boxes.push(itemBox);
        itemObstacles.push(itemBox);
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(itemBox.x)); rect.setAttribute('y', String(itemBox.y)); rect.setAttribute('width', String(width)); rect.setAttribute('height', String(itemHeight)); rect.setAttribute('rx', '8');
        rect.setAttribute('fill', this.theme.colors.nodeFill); rect.setAttribute('stroke', this.theme.colors.nodeStroke); rect.setAttribute('stroke-width', '1'); itemGroup.appendChild(rect);
        const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        label.setAttribute('text-anchor', 'middle');
        label.setAttribute('fill', this.theme.colors.nodeText); label.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(label, item.label, { x: center.x, y: center.y + 4 }, Math.max(10, this.theme.fontSize - 2)); itemGroup.appendChild(label);
        itemsTarget.appendChild(itemGroup);
      }
      domainItemBoxes.set(domain.id, boxes);
    };

    for (const domain of chart.domains) {
      if (domain.id !== 'confusion') paintDomain(domain, domainLayer, itemLayer);
    }
    if (confusion) paintDomain(confusion, confusionLayer, confusionLayer);

    const centerOf = (b: Bounds) => ({ x: b.x + b.width / 2, y: b.y + b.height / 2 });
    const clipBoundary = (domain: (typeof chart.domains)[number], toward: Point, pad = 3): Point => {
      const c = centerOf(domain.bounds);
      const dx = toward.x - c.x;
      const dy = toward.y - c.y;
      if (Math.hypot(dx, dy) < 1e-6) return c;
      if (domain.id === 'confusion') {
        const rx = domain.bounds.width / 2 + pad;
        const ry = domain.bounds.height / 2 + pad;
        const scale = 1 / Math.hypot(dx / rx, dy / ry);
        return { x: c.x + dx * scale, y: c.y + dy * scale };
      }
      const hw = domain.bounds.width / 2 + pad;
      const hh = domain.bounds.height / 2 + pad;
      const scale = Math.min(
        Math.abs(dx) > 1e-6 ? hw / Math.abs(dx) : Infinity,
        Math.abs(dy) > 1e-6 ? hh / Math.abs(dy) : Infinity,
      );
      return { x: c.x + dx * scale, y: c.y + dy * scale };
    };
    const overlapsBox = (a: Bounds, b: Bounds, gap = 3) =>
      a.x < b.x + b.width + gap && b.x < a.x + a.width + gap
      && a.y < b.y + b.height + gap && b.y < a.y + a.height + gap;
    const evalQuad = (p0: Point, c: Point, p2: Point, t: number): Point => {
      const u = 1 - t;
      return {
        x: u * u * p0.x + 2 * u * t * c.x + t * t * p2.x,
        y: u * u * p0.y + 2 * u * t * c.y + t * t * p2.y,
      };
    };
    const evalQuadTangent = (p0: Point, c: Point, p2: Point, t: number): Point => {
      const dx = 2 * (1 - t) * (c.x - p0.x) + 2 * t * (p2.x - c.x);
      const dy = 2 * (1 - t) * (c.y - p0.y) + 2 * t * (p2.y - c.y);
      const len = Math.hypot(dx, dy) || 1;
      return { x: dx / len, y: dy / len };
    };

    const placedLabels: Bounds[] = [];
    const labelSize = Math.max(10, this.theme.fontSize - 3);
    const pairSet = new Set(chart.transitions.map(t => `${t.from}->${t.to}`));
    type CynefinRoute = {
      transition: (typeof chart.transitions)[number];
      from: (typeof chart.domains)[number];
      to: (typeof chart.domains)[number];
      isDiagonal: boolean;
      start: Point;
      end: Point;
      ctrl?: Point;
      samples: Point[];
    };
    const routes: CynefinRoute[] = [];

    for (const transition of chart.transitions) {
      const from = domains.get(transition.from); const to = domains.get(transition.to);
      if (!from || !to) continue;
      const fromC = centerOf(from.bounds);
      const toC = centerOf(to.bounds);
      const isDiagonal = from.id !== 'confusion' && to.id !== 'confusion'
        && Math.abs(fromC.x - toC.x) > 10 && Math.abs(fromC.y - toC.y) > 10;
      const bidirectional = pairSet.has(`${transition.to}->${transition.from}`);

      let start: Point;
      let end: Point;
      let ctrl: Point | undefined;

      if (isDiagonal && confusion) {
        const conf = confusion.bounds;
        const fromLeft = fromC.x < toC.x;
        const fromTop = fromC.y < toC.y;
        const padX = 26;
        const padY = 24;
        if (fromLeft && fromTop) {
          // complex -> clear: sweep cleanly around the upper-right of confusion
          start = { x: from.bounds.x + from.bounds.width, y: conf.y - padY };
          end = { x: conf.x + conf.width + padX, y: to.bounds.y - 3 };
          ctrl = { x: end.x, y: start.y };
        } else if (!fromLeft && !fromTop) {
          // clear -> complex: sweep around the lower-left of confusion
          start = { x: from.bounds.x, y: conf.y + conf.height + padY };
          end = { x: conf.x - padX, y: to.bounds.y + to.bounds.height + 3 };
          ctrl = { x: end.x, y: start.y };
        } else if (fromLeft && !fromTop) {
          // chaotic -> complicated: sweep around the upper-left of confusion
          start = { x: conf.x - padX, y: from.bounds.y };
          end = { x: to.bounds.x - 3, y: conf.y - padY };
          ctrl = { x: start.x, y: end.y };
        } else {
          // complicated -> chaotic: sweep around the lower-right of confusion
          start = { x: conf.x + conf.width + padX, y: from.bounds.y + from.bounds.height };
          end = { x: to.bounds.x + to.bounds.width + 3, y: conf.y + conf.height + padY };
          ctrl = { x: start.x, y: end.y };
        }
      } else if (from.id === 'confusion' || to.id === 'confusion') {
        const other = from.id === 'confusion' ? to : from;
        const confDomain = from.id === 'confusion' ? from : to;
        const confC = centerOf(confDomain.bounds);
        const otherC = centerOf(other.bounds);
        const items = domainItemBoxes.get(other.id) ?? [];
        const maxItemBottom = items.reduce((m, b) => Math.max(m, b.y + b.height), other.bounds.y + 42);
        const verticalBias = confC.y > otherC.y
          ? Math.min(other.bounds.y + other.bounds.height - 16, Math.max(maxItemBottom + 20, otherC.y + 52))
          : Math.min(other.bounds.y + other.bounds.height - 16, Math.max(maxItemBottom + 18, otherC.y + 42));
        const anchor = {
          x: otherC.x + (confC.x > otherC.x ? other.bounds.width * 0.14 : -other.bounds.width * 0.14),
          y: verticalBias,
        };
        const confPort = clipBoundary(confDomain, anchor, 3);
        if (from.id === 'confusion') {
          start = confPort;
          end = anchor;
        } else {
          start = anchor;
          end = confPort;
        }
      } else {
        start = clipBoundary(from, toC, 2);
        end = clipBoundary(to, fromC, 4);
        if (bidirectional) {
          const dx = end.x - start.x;
          const dy = end.y - start.y;
          const len = Math.hypot(dx, dy) || 1;
          ctrl = {
            x: (start.x + end.x) / 2 - (dy / len) * 20,
            y: (start.y + end.y) / 2 + (dx / len) * 20,
          };
        }
      }

      const line = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      line.classList.add('cynefin-transition');
      line.setAttribute('d', ctrl
        ? `M ${start.x.toFixed(1)} ${start.y.toFixed(1)} Q ${ctrl.x.toFixed(1)} ${ctrl.y.toFixed(1)} ${end.x.toFixed(1)} ${end.y.toFixed(1)}`
        : `M ${start.x.toFixed(1)} ${start.y.toFixed(1)} L ${end.x.toFixed(1)} ${end.y.toFixed(1)}`);
      line.setAttribute('fill', 'none');
      line.setAttribute('stroke', this.theme.colors.edgeStroke);
      line.setAttribute('stroke-opacity', '.78');
      line.setAttribute('stroke-width', '1.6');
      line.setAttribute('marker-end', 'url(#cynefin-arrow)');
      transitionLayer.appendChild(line);

      const samples: Point[] = [];
      for (let step = 1; step < 20; step += 1) {
        const t = step / 20;
        samples.push(ctrl
          ? evalQuad(start, ctrl, end, t)
          : { x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t });
      }
      routes.push({ transition, from, to, isDiagonal, start, end, ctrl, samples });
    }

    for (let routeIndex = 0; routeIndex < routes.length; routeIndex += 1) {
      const { transition, from, to, isDiagonal, start, end, ctrl } = routes[routeIndex]!;
      if (transition.label) {
        const labelLines = transition.label.split('\n');
        const textW = Math.max(...labelLines.map(l => this.measureText(l, labelSize) * 1.08));
        const pillW = Math.ceil(textW + 14);
        const pillH = Math.ceil(labelLines.length * (labelSize + 3) + 7);
        const obstacles: Bounds[] = [
          ...itemObstacles,
          ...titleObstacles,
          ...(confusion && from.id !== 'confusion' && to.id !== 'confusion' ? [confusion.bounds] : []),
        ];
        const sampleAt = (t: number): { pt: Point; normal: Point } => {
          if (ctrl) {
            const pt = evalQuad(start, ctrl, end, t);
            const tan = evalQuadTangent(start, ctrl, end, t);
            return { pt, normal: { x: -tan.y, y: tan.x } };
          }
          const pt = { x: start.x + (end.x - start.x) * t, y: start.y + (end.y - start.y) * t };
          const dx = end.x - start.x, dy = end.y - start.y;
          const len = Math.hypot(dx, dy) || 1;
          return { pt, normal: { x: -dy / len, y: dx / len } };
        };
        const foreignSamples: Point[] = [];
        for (let otherIndex = 0; otherIndex < routes.length; otherIndex += 1) {
          if (otherIndex !== routeIndex) foreignSamples.push(...routes[otherIndex]!.samples);
        }
        const candidates: { center: Point; box: Bounds; penalty: number }[] = [];
        const isConfusionLink = from.id === 'confusion' || to.id === 'confusion';
        const tList = isDiagonal
          ? [0.64, 0.36, 0.74, 0.26, 0.56, 0.44, 0.5]
          : isConfusionLink
            ? [0.66, 0.78, 0.54, 0.42, 0.86]
            : [0.5, 0.4, 0.6, 0.3, 0.7];
        const offsets = [0, -16, 16, -28, 28, -42, 42, -56, 56];
        for (const t of tList) {
          const { pt, normal } = sampleAt(t);
          for (const off of offsets) {
            const cx = Math.min(layout.dimensions.width - pillW / 2 - 8, Math.max(pillW / 2 + 8, pt.x + normal.x * off));
            const cy = Math.min(layout.dimensions.height - pillH / 2 - 8, Math.max(pillH / 2 + 8, pt.y + normal.y * off));
            const b: Bounds = { x: cx - pillW / 2, y: cy - pillH / 2, width: pillW, height: pillH };
            let overlapArea = 0;
            for (const obs of obstacles) {
              if (!overlapsBox(b, obs, 3)) continue;
              const ox = Math.max(0, Math.min(b.x + b.width + 3, obs.x + obs.width) - Math.max(b.x - 3, obs.x));
              const oy = Math.max(0, Math.min(b.y + b.height + 3, obs.y + obs.height) - Math.max(b.y - 3, obs.y));
              overlapArea += ox * oy;
            }
            for (const placed of placedLabels) {
              if (!overlapsBox(b, placed, 10)) continue;
              const ox = Math.max(0, Math.min(b.x + b.width + 10, placed.x + placed.width) - Math.max(b.x - 10, placed.x));
              const oy = Math.max(0, Math.min(b.y + b.height + 10, placed.y + placed.height) - Math.max(b.y - 10, placed.y));
              overlapArea += ox * oy * 1.5;
            }
            let foreignCurveHits = 0;
            for (const fp of foreignSamples) {
              if (fp.x >= b.x - 3 && fp.x <= b.x + b.width + 3 && fp.y >= b.y - 3 && fp.y <= b.y + b.height + 3) {
                foreignCurveHits += 1;
              }
            }
            const penalty = overlapArea * 100 + foreignCurveHits * 650 + Math.abs(off) * 0.6 + Math.abs(t - 0.5) * 18;
            candidates.push({ center: { x: cx, y: cy }, box: b, penalty });
          }
        }
        candidates.sort((a, b) => a.penalty - b.penalty);
        const chosen = candidates[0]!;
        placedLabels.push(chosen.box);
        const bg = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        bg.classList.add('cynefin-transition-label-bg');
        bg.setAttribute('x', String(chosen.box.x));
        bg.setAttribute('y', String(chosen.box.y));
        bg.setAttribute('width', String(chosen.box.width));
        bg.setAttribute('height', String(chosen.box.height));
        bg.setAttribute('rx', '6');
        bg.setAttribute('fill', this.theme.colors.background);
        bg.setAttribute('fill-opacity', '0.94');
        bg.setAttribute('stroke', this.theme.colors.subgraphStroke);
        bg.setAttribute('stroke-opacity', '0.55');
        bg.setAttribute('stroke-width', '1');
        transitionLayer.appendChild(bg);
        text(transition.label, chosen.center.x, chosen.center.y + labelSize * 0.35,
          'cynefin-transition-label', labelSize, '500', transitionLayer);
      }
    }
    if (chart.title) text(chart.title, layout.dimensions.width / 2, 42, 'cynefin-title', this.theme.fontSize + 5, '700');
    svg.appendChild(group);
  }

  private renderIshikawa(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.ishikawa!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('ishikawa');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = `Ishikawa: ${chart.effect}`;
    group.appendChild(title);

    const spine = document.createElementNS('http://www.w3.org/2000/svg', 'line');
    spine.classList.add('ishikawa-spine');
    spine.setAttribute('x1', String(chart.spine_start.x)); spine.setAttribute('y1', String(chart.spine_start.y));
    spine.setAttribute('x2', String(chart.spine_end.x)); spine.setAttribute('y2', String(chart.spine_end.y));
    spine.setAttribute('stroke', this.theme.colors.edgeStroke); spine.setAttribute('stroke-width', '2.5');
    group.appendChild(spine);

    for (const cause of chart.causes) {
      const causeGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      causeGroup.classList.add('ishikawa-cause');
      const branch = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      branch.classList.add('ishikawa-branch');
      branch.setAttribute('x1', String(cause.branch_anchor.x)); branch.setAttribute('y1', String(cause.branch_anchor.y));
      branch.setAttribute('x2', String(cause.position.x)); branch.setAttribute('y2', String(cause.position.y));
      branch.setAttribute('stroke', this.theme.colors.edgeStroke); branch.setAttribute('stroke-width', cause.depth ? '1.25' : '1.8');
      causeGroup.appendChild(branch);
      const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      label.classList.add('ishikawa-cause-label');
      label.setAttribute('text-anchor', 'end'); label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      label.setAttribute('font-weight', cause.depth ? '500' : '700');
      this.paintLabelLines(label, cause.label, { x: cause.position.x - 7, y: cause.position.y + (cause.position.y < chart.spine_start.y ? -5 : 15) }, Math.max(10, this.theme.fontSize - cause.depth));
      causeGroup.appendChild(label); group.appendChild(causeGroup);
    }

    const effect = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    effect.classList.add('ishikawa-effect');
    const bounds = chart.effect_bounds;
    const box = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
    box.setAttribute('x', String(bounds.x)); box.setAttribute('y', String(bounds.y));
    box.setAttribute('width', String(bounds.width)); box.setAttribute('height', String(bounds.height));
    box.setAttribute('rx', String(Math.max(8, this.theme.nodeBorderRadius)));
    box.setAttribute('fill', this.theme.colors.nodeFill); box.setAttribute('stroke', this.theme.colors.nodeStroke); box.setAttribute('stroke-width', '2');
    effect.appendChild(box);
    const effectLabel = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    effectLabel.setAttribute('text-anchor', 'middle');
    effectLabel.setAttribute('dominant-baseline', 'middle'); effectLabel.setAttribute('fill', this.theme.colors.nodeText);
    effectLabel.setAttribute('font-family', this.theme.fontFamily); effectLabel.setAttribute('font-weight', '700');
    this.paintLabelLines(effectLabel, chart.effect, { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }, this.theme.fontSize);
    effect.appendChild(effectLabel); group.appendChild(effect);
    svg.appendChild(group);
  }

  private renderWardley(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.wardley!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('wardley');
    const accessibleTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    accessibleTitle.textContent = chart.title || 'Wardley map';
    group.appendChild(accessibleTitle);

    const plot = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
    plot.classList.add('wardley-plot');
    plot.setAttribute('x', String(chart.plot.x)); plot.setAttribute('y', String(chart.plot.y));
    plot.setAttribute('width', String(chart.plot.width)); plot.setAttribute('height', String(chart.plot.height));
    plot.setAttribute('fill', this.theme.colors.subgraphFill); plot.setAttribute('fill-opacity', '.18');
    plot.setAttribute('stroke', this.theme.colors.subgraphStroke); plot.setAttribute('stroke-width', '1.25');
    group.appendChild(plot);

    for (let step = 1; step < 4; step++) {
      const x = chart.plot.x + chart.plot.width * step / 4;
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.classList.add('wardley-evolution-grid');
      line.setAttribute('x1', String(x)); line.setAttribute('x2', String(x));
      line.setAttribute('y1', String(chart.plot.y)); line.setAttribute('y2', String(chart.plot.y + chart.plot.height));
      line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-opacity', '.23'); line.setAttribute('stroke-dasharray', '4 6');
      group.appendChild(line);
    }
    for (const [label, fraction] of [['Genesis', .125], ['Custom', .375], ['Product', .625], ['Commodity', .875]] as const) {
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.classList.add('wardley-evolution-label'); text.textContent = label;
      text.setAttribute('x', String(chart.plot.x + chart.plot.width * fraction)); text.setAttribute('y', String(chart.plot.y + chart.plot.height + 24));
      text.setAttribute('text-anchor', 'middle'); text.setAttribute('fill', this.theme.colors.edgeLabel);
      text.setAttribute('font-family', this.theme.fontFamily); text.setAttribute('font-size', String(Math.max(10, this.theme.fontSize - 2)));
      group.appendChild(text);
    }

    const fontSize = Math.max(10, this.theme.fontSize - 1);
    const widths = new Map<string, number>();
    const measure = (label: string) => {
      if (!widths.has(label)) {
        const units = Array.from(label).reduce((sum, ch) => {
          if (/\p{Mark}|\u200d/u.test(ch)) return sum;
          return sum + (/\p{Script=Han}|\p{Script=Hiragana}|\p{Script=Katakana}|\p{Script=Hangul}|\p{Extended_Pictographic}/u.test(ch)
            ? 1 : /\s/u.test(ch) ? .35 : .62);
        }, 0);
        widths.set(label, Math.max(units * fontSize, this.measureText(label, fontSize, 600) * 1.04));
      }
      return widths.get(label)!;
    };
    const painted = chart.components.map(component => this.fitWardleyCaption(component, chart.components, layout.dimensions, fontSize, measure));
    const componentMap = new Map(painted.map(component => [component.id, component]));
    const componentBounds = (c: WardleyPaintedComponent): Bounds => ({
      x: c.center.x - c.width / 2, y: c.center.y - c.height / 2, width: c.width, height: c.height,
    });
    const offsetCaptions = painted.flatMap(component => {
      const offset = component.label_offset;
      if (!offset) return [];
      const rows = component.caption.split('\n');
      return [{ component,
        ...wardleyOffsetCaption(component.center, offset, Math.max(...rows.map(measure)), rows.length, fontSize) }];
    });
    const captionExtents = offsetCaptions.map(c => c.bounds);
    const noteProtected: Bounds[] = [];
    const defs = document.createElementNS('http://www.w3.org/2000/svg', 'defs');
    const marker = document.createElementNS('http://www.w3.org/2000/svg', 'marker');
    marker.setAttribute('id', 'wardley-arrow'); marker.setAttribute('viewBox', '0 0 10 10'); marker.setAttribute('refX', '9'); marker.setAttribute('refY', '5'); marker.setAttribute('markerWidth', '6'); marker.setAttribute('markerHeight', '6'); marker.setAttribute('orient', 'auto-start-reverse');
    const markerPath = document.createElementNS('http://www.w3.org/2000/svg', 'path'); markerPath.setAttribute('d', 'M 0 0 L 10 5 L 0 10 z'); markerPath.setAttribute('fill', this.theme.colors.edgeStroke); marker.appendChild(markerPath); defs.appendChild(marker); group.appendChild(defs);
    const links = chart.dependencies.flatMap((dependency, index) => {
      const from = componentMap.get(dependency.from); const to = componentMap.get(dependency.to);
      if (!from || !to) return [];
      const ports = { from: this.wardleyBoundary(from, to.center), to: this.wardleyBoundary(to, from.center) };
      const compact = dependency.kind === 'bidirectional_flow' && compactWardleyDualArrows(ports, { from: from.center, to: to.center });
      return [{ dependency, index, ...ports, compact }];
    });
    if (links.some(link => link.compact)) {
      const compact = document.createElementNS(SVG_NS, 'marker');
      compact.setAttribute('id', 'wardley-arrow-compact');
      compact.setAttribute('viewBox', '0 0 6.2 9');
      compact.setAttribute('markerUnits', 'userSpaceOnUse');
      compact.setAttribute('markerWidth', '6.2'); compact.setAttribute('markerHeight', '9');
      compact.setAttribute('refX', '5.2'); compact.setAttribute('refY', '4.5');
      compact.setAttribute('orient', 'auto-start-reverse');
      const chevron = document.createElementNS(SVG_NS, 'path');
      chevron.setAttribute('d', 'M .7 1.15 L 4.73 4.5 L .7 7.85');
      chevron.setAttribute('fill', 'none');
      chevron.setAttribute('stroke', this.theme.colors.edgeStroke);
      chevron.setAttribute('stroke-width', '1.25');
      chevron.setAttribute('stroke-linecap', 'round'); chevron.setAttribute('stroke-linejoin', 'round');
      compact.appendChild(chevron); defs.appendChild(compact);
    }
    const labelItems: { link: typeof links[number]; line: SVGLineElement; }[] = [];
    for (const link of links) {
      const { dependency: { kind, label }, from: source, to: target } = link;
      const line = document.createElementNS(SVG_NS, 'line'); line.classList.add('wardley-dependency');
      line.setAttribute('x1', String(source.x)); line.setAttribute('y1', String(source.y)); line.setAttribute('x2', String(target.x)); line.setAttribute('y2', String(target.y));
      line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-width', '1.5');
      const markerRef = link.compact ? 'url(#wardley-arrow-compact)' : 'url(#wardley-arrow)';
      if (!kind || kind === 'flow' || kind === 'bidirectional_flow') line.setAttribute('marker-end', markerRef);
      if (kind === 'reverse_flow' || kind === 'bidirectional_flow') line.setAttribute('marker-start', markerRef);
      if (kind === 'dashed') line.setAttribute('stroke-dasharray', '6 6');
      if (kind) {
        line.dataset.wardleyKind = kind;
        line.dataset.wardleyFrom = link.dependency.from;
        line.dataset.wardleyTo = link.dependency.to;
      }
      if (label) {
        line.dataset.wardleyLink = String(link.index);
        const title = document.createElementNS(SVG_NS, 'title'); title.textContent = label; line.appendChild(title);
        labelItems.push({ link, line });
      }
      group.appendChild(line);
    }
    if (labelItems.length) {
      const obstacles: Bounds[] = painted.flatMap(c => {
        const body = componentBounds(c);
        if (!c.anchor || c.label_offset) return [body];
        const w = measure(c.caption);
        return [body, { x: c.center.x - w / 2, y: c.center.y - fontSize - 13, width: w, height: fontSize + 4 }];
      });
      obstacles.push(...offsetCaptions.map(c => c.bounds));
      const labelSize = Math.max(10, fontSize - 1), rowHeight = labelSize * 1.2;
      for (const { link, line } of labelItems) {
        const label = link.dependency.label!;
        const budget = Math.min(168, Math.max(96, Math.hypot(link.to.x - link.from.x, link.to.y - link.from.y) * .7));
        const rows = wrapGraphemeCaption(label, budget, measure);
        const width = Math.ceil(Math.max(...rows.map(measure))) + 12;
        const height = Math.ceil(rows.length * rowHeight) + 6;
        const position = rows.length <= 4
          ? placeWardleyLinkLabel(link, { width, height }, chart.plot, obstacles, links.filter(other => other !== link)) : undefined;
        line.dataset.wardleyLabelPlacement = position ? 'visible' : 'title-only';
        if (!position) continue;
        const item = document.createElementNS(SVG_NS, 'g'); item.classList.add('wardley-link-label');
        item.dataset.wardleyLabelFor = String(link.index);
        const { bounds, leader } = position;
        if (leader) {
          const guide = document.createElementNS(SVG_NS, 'line');
          guide.classList.add('wardley-link-label-leader');
          guide.setAttribute('x1', String(leader.from.x)); guide.setAttribute('y1', String(leader.from.y));
          guide.setAttribute('x2', String(leader.to.x)); guide.setAttribute('y2', String(leader.to.y));
          guide.setAttribute('stroke', this.theme.colors.edgeStroke); guide.setAttribute('stroke-opacity', '.65');
          item.appendChild(guide);
        }
        const background = document.createElementNS(SVG_NS, 'rect');
        background.classList.add('wardley-link-label-box');
        background.setAttribute('x', String(bounds.x)); background.setAttribute('y', String(bounds.y));
        background.setAttribute('width', String(bounds.width)); background.setAttribute('height', String(bounds.height));
        background.setAttribute('rx', '4'); background.setAttribute('fill', this.theme.colors.nodeFill);
        item.appendChild(background);
        const ink = document.createElementNS(SVG_NS, 'text');
        ink.setAttribute('fill', this.theme.colors.nodeText); ink.setAttribute('text-anchor', 'middle');
        ink.setAttribute('font-family', this.theme.fontFamily); ink.setAttribute('font-weight', '500');
        this.paintLabelLines(ink, rows.join('\n'), { x: bounds.x + width / 2, y: bounds.y + labelSize + 2 }, labelSize);
        item.appendChild(ink); group.appendChild(item); obstacles.push(bounds);
        if (chart.notes?.length) noteProtected.push(bounds);
      }
    }
    for (const component of painted) {
      const item = document.createElementNS('http://www.w3.org/2000/svg', 'g'); item.classList.add(component.anchor ? 'wardley-anchor' : 'wardley-component');
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title'); title.textContent = component.label; item.appendChild(title);
      if (component.truncated) item.setAttribute('aria-label', component.label);
      if (component.anchor) {
        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle'); circle.setAttribute('cx', String(component.center.x)); circle.setAttribute('cy', String(component.center.y)); circle.setAttribute('r', '8'); circle.setAttribute('fill', this.theme.colors.nodeStroke); item.appendChild(circle);
      } else {
        const rect = document.createElementNS(SVG_NS, 'rect');
        rect.setAttribute('x', String(component.center.x - component.width / 2));
        rect.setAttribute('y', String(component.center.y - component.height / 2));
        rect.setAttribute('width', String(component.width));
        rect.setAttribute('height', String(component.height));
        rect.setAttribute('rx', String(Math.min(this.theme.nodeBorderRadius, 8)));
        rect.setAttribute('fill', this.theme.colors.nodeFill);
        rect.setAttribute('stroke', this.theme.colors.nodeStroke);
        rect.setAttribute('stroke-width', '1.5');
        item.appendChild(rect);
        if (component.label_offset && Math.hypot(component.label_offset.x, component.label_offset.y) > 12) {
          rect.setAttribute('fill-opacity', '.35'); rect.setAttribute('stroke-opacity', '.66');
          const centerMark = document.createElementNS(SVG_NS, 'circle');
          centerMark.classList.add('wardley-offset-center-mark');
          centerMark.setAttribute('cx', String(component.center.x)); centerMark.setAttribute('cy', String(component.center.y));
          centerMark.setAttribute('r', '2.6'); centerMark.setAttribute('fill', this.theme.colors.nodeStroke);
          item.appendChild(centerMark);
        }
      }
      if (!component.label_offset) {
        const label = document.createElementNS(SVG_NS, 'text'); label.classList.add('wardley-component-label');
        label.setAttribute('text-anchor', 'middle'); label.setAttribute('fill', this.theme.colors.nodeText);
        label.setAttribute('font-family', this.theme.fontFamily); label.setAttribute('font-weight', component.anchor ? '700' : '600');
        this.paintLabelLines(label, component.caption, { x: component.center.x, y: component.center.y + (component.anchor ? -13 : 5) }, fontSize);
        item.appendChild(label);
      }
      group.appendChild(item);
    }
    for (const caption of offsetCaptions) {
      const { component, location, bounds, align } = caption;
      const item = document.createElementNS(SVG_NS, 'g'); item.classList.add('wardley-offset-caption');
      item.dataset.wardleyCaptionFor = component.id;
      const title = document.createElementNS(SVG_NS, 'title'); title.textContent = component.label; item.appendChild(title);
      const conflict = painted.some(other => other !== component && wardleyCaptionIntersects(componentBounds(other), bounds))
        || offsetCaptions.some(other => other !== caption && wardleyCaptionIntersects(other.bounds, bounds));
      if (conflict) {
        item.dataset.wardleyOffsetOverlap = 'authored';
        const desc = document.createElementNS(SVG_NS, 'desc');
        desc.textContent = 'Authored caption overlaps other content; its location is retained.';
        item.appendChild(desc);
      }
      const touch = { x: Math.min(bounds.x + bounds.width, Math.max(bounds.x, component.center.x)),
        y: Math.min(bounds.y + bounds.height, Math.max(bounds.y, component.center.y)) };
      const port = this.wardleyBoundary(component, touch);
      const outside = !wardleyCaptionIntersects(componentBounds(component), bounds);
      if (outside && Math.hypot(touch.x - port.x, touch.y - port.y) >= 5) {
        const guide = document.createElementNS(SVG_NS, 'line'); guide.classList.add('wardley-offset-caption-leader');
        guide.setAttribute('x1', String(port.x)); guide.setAttribute('y1', String(port.y));
        guide.setAttribute('x2', String(touch.x)); guide.setAttribute('y2', String(touch.y));
        guide.setAttribute('stroke', this.theme.colors.edgeStroke); guide.setAttribute('stroke-opacity', '.58');
        item.appendChild(guide);
      }
      const back = document.createElementNS(SVG_NS, 'rect'); back.classList.add('wardley-offset-caption-box');
      back.setAttribute('x', String(bounds.x)); back.setAttribute('y', String(bounds.y));
      back.setAttribute('width', String(bounds.width)); back.setAttribute('height', String(bounds.height));
      back.setAttribute('rx', '4');
      // A caption can intentionally touch a component. Preserve the outline under it.
      back.setAttribute('fill', outside && !conflict ? this.theme.colors.nodeFill : 'none');
      item.appendChild(back);
      const label = document.createElementNS(SVG_NS, 'text'); label.classList.add('wardley-offset-caption-text');
      label.setAttribute('text-anchor', align); label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily); label.setAttribute('font-weight', component.anchor ? '700' : '600');
      this.paintLabelLines(label, component.caption, location, fontSize);
      item.appendChild(label); group.appendChild(item);
    }
    for (const evolution of chart.evolutions ?? []) {
      let source = evolution.component === undefined ? undefined : componentMap.get(evolution.component);
      // Older layout producers did not include an id. A shared coordinate is not an identity.
      if (evolution.component === undefined) {
        const matches = painted.filter(component => sameCoordinate(component.center.x, evolution.from.x) &&
          sameCoordinate(component.center.y, evolution.from.y));
        if (matches.length === 1) source = matches[0];
      }
      this.renderWardleyEvolution(group, chart.plot, evolution, source);
    }
    if (chart.notes?.length) {
      noteProtected.push(...captionExtents);
      for (const component of painted) {
        noteProtected.push(componentBounds(component));
        if (component.anchor && !component.label_offset) {
          const width = measure(component.caption);
          noteProtected.push({ x: component.center.x - width / 2, y: component.center.y - fontSize - 13, width, height: fontSize + 4 });
        }
      }
      const auxiliaryLinks = Array.from(group.querySelectorAll<SVGLineElement>('.wardley-evolution, .wardley-evolution-guide, .wardley-offset-caption-leader, .wardley-link-label-leader'), line => ({
        from: { x: +line.getAttribute('x1')!, y: +line.getAttribute('y1')! },
        to: { x: +line.getAttribute('x2')!, y: +line.getAttribute('y2')! },
      }));
      captionExtents.push(...this.renderWardleyNotes(group, chart.notes, chart.plot, layout.dimensions.height, noteProtected, [...links, ...auxiliaryLinks], fontSize, measure));
    }
    const viewport = wardleyCaptionViewport(layout.dimensions.width, layout.dimensions.height, captionExtents);
    if (viewport.x || viewport.y || viewport.width !== layout.dimensions.width || viewport.height !== layout.dimensions.height) {
      svg.setAttribute('viewBox', [viewport.x, viewport.y, viewport.width, viewport.height].join(' '));
      svg.setAttribute('width', String(viewport.width)); svg.setAttribute('height', String(viewport.height));
    }
    if (chart.title) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text'); title.classList.add('wardley-title');
      title.setAttribute('fill', this.theme.colors.nodeText); title.setAttribute('font-family', this.theme.fontFamily); title.setAttribute('font-weight', '700');
      this.paintLabelLines(title, chart.title, { x: chart.plot.x, y: chart.plot.y - 20 }, this.theme.fontSize + 4); group.appendChild(title);
    }
    svg.appendChild(group);
  }

  private renderWardleyNotes(
    group: SVGGElement, notes: WardleyNoteLayout[], plot: Bounds, canvasHeight: number,
    protectedBounds: Bounds[], edges: WardleySegment[], fontSize: number, measure: (text: string) => number,
  ): Bounds[] {
    const rows = notes.map(note => wrapGraphemeCaption(note.text, 214, measure).map(row => row.trimEnd()));
    const sizes = notes.map(({ position }, i) => ({ position, width: Math.ceil(Math.max(30, ...rows[i].map(measure))) + 16,
      height: Math.ceil(rows[i].length * fontSize * 1.2) + 10 }));
    const placements = placeWardleyNotes(sizes, plot, protectedBounds, edges, canvasHeight);
    const rect = (css: string, bounds: Bounds) => {
      const el = document.createElementNS(SVG_NS, 'rect'); el.classList.add(css);
      el.setAttribute('x', String(bounds.x)); el.setAttribute('y', String(bounds.y));
      el.setAttribute('width', String(bounds.width)); el.setAttribute('height', String(bounds.height));
      el.setAttribute('rx', '4'); el.setAttribute('fill', this.theme.colors.nodeFill);
      el.setAttribute('stroke', this.theme.colors.subgraphStroke); el.setAttribute('stroke-opacity', '.72');
      return el;
    };
    const ink = (css: string, text: string, point: Point, size: number, weight: string) => {
      const el = document.createElementNS(SVG_NS, 'text'); el.classList.add(css);
      el.setAttribute('fill', this.theme.colors.nodeText); el.setAttribute('font-family', this.theme.fontFamily);
      el.setAttribute('font-weight', weight); this.paintLabelLines(el, text, point, size, 'center');
      return el;
    };
    const extents: Bounds[] = [];
    for (const [index, note] of notes.entries()) {
      const { box, badge, guide } = placements[index], id = `N${index + 1}`;
      const item = document.createElementNS(SVG_NS, 'g'); item.classList.add('wardley-note');
      item.dataset.wardleyNote = String(index + 1);
      item.dataset.wardleyNotePlacement = guide ? 'inline' : 'margin';
      const title = document.createElementNS(SVG_NS, 'title'); title.textContent = note.text; item.appendChild(title);
      if (guide) {
        const connector = this.createArrowLine(guide.from, guide.to); connector.classList.add('wardley-note-guide');
        connector.setAttribute('stroke-width', '1'); connector.setAttribute('stroke-opacity', '.65');
        connector.setAttribute('stroke-dasharray', '2 3'); item.appendChild(connector);
      }
      const pin = document.createElementNS(SVG_NS, 'circle'); pin.classList.add('wardley-note-pin');
      pin.setAttribute('cx', String(note.position.x)); pin.setAttribute('cy', String(note.position.y)); pin.setAttribute('r', '3');
      pin.setAttribute('fill', this.theme.colors.edgeStroke); pin.setAttribute('stroke', this.theme.colors.nodeFill);
      pin.setAttribute('stroke-width', '1.25');
      const pinBounds = { x: note.position.x - 4, y: note.position.y - 4, width: 8, height: 8 };
      if (protectedBounds.some(b => wardleyCaptionIntersects(b, pinBounds)) || edges.some(e => wardleySegmentIntersects(e, pinBounds))) {
        pin.setAttribute('opacity', '0');
        item.dataset.wardleyPinOccluded = 'true';
      }
      item.appendChild(pin);
      if (badge) {
        item.appendChild(rect('wardley-note-pin-box', badge));
        const ref = ink('wardley-note-pin-ref', id, { x: badge.x + badge.width / 2, y: badge.y + badge.height / 2 }, 9, '700');
        ref.setAttribute('text-anchor', 'middle'); item.appendChild(ref);
      }
      const border = rect('wardley-note-box', box); border.setAttribute('stroke-dasharray', '3 2'); item.appendChild(border);
      let textX = box.x + 8;
      if (!guide) {
        const x = box.x + 8, y = box.y + box.height / 2;
        item.appendChild(ink('wardley-note-box-ref', id, { x, y }, 10, '700'));
        textX += Math.max(25, id.length * 7 + 3);
        const coordinates = document.createElementNS(SVG_NS, 'desc');
        const evolution = Number(((note.position.x - plot.x) / plot.width).toFixed(8));
        const visibility = Number((1 - (note.position.y - plot.y) / plot.height).toFixed(8));
        coordinates.textContent = `${id} · visibility ${visibility}, evolution ${evolution}`; item.appendChild(coordinates);
      }
      item.appendChild(ink('wardley-note-text', rows[index].join('\n'), { x: textX, y: box.y + box.height / 2 }, fontSize, '500'));
      group.appendChild(item); extents.push(box);
    }
    return extents;
  }

  private fitWardleyCaption(
    component: WardleyComponentLayout, siblings: WardleyComponentLayout[],
    canvas: { width: number; height: number }, fontSize: number, measure: (s: string) => number,
  ): WardleyPaintedComponent {
    const { center: { x, y }, label, anchor } = component;
    if (anchor) return { ...component, width: 16, height: 16, caption: label, truncated: false };
    // These are drawing limits, not layout: coordinates remain the authored data values.
    const widthBudget = Math.min(204, Math.max(24, 2 * (Math.min(x, canvas.width - x) - 6)));
    const heightBudget = Math.min(92, Math.max(24, 2 * (Math.min(y, canvas.height - y) - 6)));
    const minWidth = Math.min(96, widthBudget);
    const minHeight = Math.min(32, heightBudget);
    // Three clear units per side are enough for an existing readable label.
    // Do not wrap a fitting caption just because growth has no room for the preferred inset.
    const fittingInset = 6;
    const preferredInset = 16;
    const logical = label.split('\n');
    const widest = logical.reduce((max, row) => Math.max(max, measure(row)), 0);
    if (widthBudget >= 96 && heightBudget >= 32 && logical.length === 1 && widest <= minWidth - fittingInset) {
      return { ...component, width: 96, height: 32, caption: label, truncated: false };
    }
    let growthWidth = widthBudget;
    let growthHeight = heightBudget;
    for (const other of siblings) {
      if (other.id === component.id) continue;
      const dx = Math.abs(x - other.center.x), dy = Math.abs(y - other.center.y);
      // Equal positions are explicitly authored; never move points or pretend they are separate.
      if (dx > 0 && dy < 40) growthWidth = Math.min(growthWidth, Math.max(minWidth, dx - 12));
      if (dy > 0 && dx < 56) growthHeight = Math.min(growthHeight, Math.max(minHeight, dy - 8));
    }
    const width = widest <= minWidth - fittingInset ? minWidth : Math.min(growthWidth, Math.max(minWidth, Math.ceil(widest + preferredInset)));
    const textBudget = width - (width === minWidth && widest <= minWidth - fittingInset ? fittingInset : preferredInset);
    const wrapped = widest > textBudget ? wrapGraphemeCaption(label, textBudget, measure).map(row => row.trim()) : logical;
    const rowHeight = fontSize * 1.2;
    const rowLimit = Math.max(1, Math.floor((growthHeight - 14) / rowHeight));
    const rows = wrapped.slice(0, rowLimit);
    const truncated = wrapped.length > rowLimit;
    if (truncated) {
      const last = rows.at(-1) ?? '';
      const segment = typeof Intl.Segmenter === 'function' ? new Intl.Segmenter(undefined, { granularity: 'grapheme' }) : undefined;
      const pieces = segment ? Array.from(segment.segment(last), part => part.segment) : [...last];
      while (pieces.length && measure(pieces.join('').trimEnd() + '…') > textBudget) pieces.pop();
      rows[rows.length - 1] = pieces.join('').trimEnd() + '…';
    }
    const height = Math.min(growthHeight, Math.max(minHeight, Math.ceil(rows.length * rowHeight + 14)));
    return { ...component, width, height, caption: rows.join('\n'), truncated };
  }

  private renderWardleyEvolution(
    group: SVGGElement, plot: Bounds, evolution: WardleyEvolutionLayout, source?: WardleyPaintedComponent,
  ): void {
    const { from, to, label } = evolution;
    const fontSize = Math.max(10, this.theme.fontSize - 1);
    const direction = Math.sign(to.x - from.x);
    const unchanged = sameCoordinate(from.x, to.x) && sameCoordinate(from.y, to.y);
    const boundary = source ? this.wardleyBoundary(source, to) : from;
    // The true target may lie inside the source. A secondary track keeps the
    // x positions exact rather than clipping to a reversed or invented arrow.
    const compact = !!source && (unchanged || direction * (to.x - boundary.x) < 10);
    const track = document.createElementNS(SVG_NS, 'g');
    track.classList.add('wardley-evolution-track');
    if (source) track.dataset.wardleyEvolutionSource = source.id;
    const title = document.createElementNS(SVG_NS, 'title');
    const percentage = (x: number) => Number(((x - plot.x) * 100 / plot.width).toFixed(8));
    const transition = unchanged
      ? 'evolution unchanged at ' + percentage(to.x) + '%'
      : 'evolution ' + percentage(from.x) + '% → ' + percentage(to.x) + '%';
    title.textContent = (source?.label ? source.label + ' · ' : '') + transition + (label ? ' · ' + label : '');
    track.appendChild(title);

    let start = boundary;
    let target = to;
    let side = 1;
    if (compact && source) {
      const halfHeight = source.height / 2;
      const labelHalfHeight = label ? ((label.split('\n').length - 1) * fontSize * .6) : 0;
      side = from.y + halfHeight + 36 + labelHalfHeight <= plot.y + plot.height ? 1 : -1;
      // When an anchor uses the upper track, start outside its above-marker caption.
      const upperGap = source.anchor ? 17 + fontSize * (1.1 + .6 * (source.label.split('\n').length - 1)) : halfHeight;
      const edge = from.y + (side > 0 ? halfHeight : -upperGap);
      const y = edge + side * 15;
      start = { x: from.x, y };
      target = { x: to.x, y };
      const guide = this.createArrowLine({ x: from.x, y: edge }, start);
      guide.setAttribute('class', 'wardley-evolution-guide');
      guide.setAttribute('stroke-opacity', '.65');
      guide.setAttribute('stroke-dasharray', '2 3');
      track.appendChild(guide);
    }
    if (unchanged) {
      const point = document.createElementNS(SVG_NS, 'circle');
      point.classList.add('wardley-evolution-position');
      point.setAttribute('cx', String(target.x));
      point.setAttribute('cy', String(target.y));
      point.setAttribute('r', '2.75');
      point.setAttribute('fill', this.theme.colors.edgeStroke);
      track.appendChild(point);
    } else {
      const arrow = this.createArrowLine(start, target);
      arrow.setAttribute('class', 'wardley-evolution');
      arrow.setAttribute('stroke-dasharray', '6 5');
      arrow.setAttribute('marker-end', 'url(#wardley-arrow)');
      track.appendChild(arrow);
    }
    if (label) {
      const caption = document.createElementNS(SVG_NS, 'text');
      caption.classList.add('wardley-evolution-label');
      caption.setAttribute('fill', this.theme.colors.nodeText);
      caption.setAttribute('font-family', this.theme.fontFamily);
      caption.setAttribute('font-style', 'italic');
      const facingPlot = target.x < plot.x + 42 ? 1 : target.x > plot.x + plot.width - 42 ? -1 : direction || 1;
      caption.setAttribute('text-anchor', compact ? (facingPlot > 0 ? 'start' : 'end') : 'middle');
      const x = compact ? target.x + facingPlot * 7 : (start.x + target.x) / 2;
      const y = target.y + (compact && side > 0 ? fontSize + 4 : -12);
      this.paintLabelLines(caption, label, { x, y }, fontSize);
      track.appendChild(caption);
    }
    group.appendChild(track);
  }

  private wardleyBoundary(component: WardleyPaintedComponent, toward: Point): Point {
    const dx = toward.x - component.center.x;
    const dy = toward.y - component.center.y;
    const distance = Math.hypot(dx, dy);
    if (!distance) return component.center;
    if (component.anchor) {
      return { x: component.center.x + dx / distance * 8, y: component.center.y + dy / distance * 8 };
    }

    const scale = 1 / Math.max(Math.abs(dx) / (component.width / 2), Math.abs(dy) / (component.height / 2));
    return { x: component.center.x + dx * scale, y: component.center.y + dy * scale };
  }

  private renderSwimlanes(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.swimlanes!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('swimlanes');
    chart.lanes.forEach((lane, index) => {
      const laneGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      laneGroup.classList.add('swimlane');
      const background = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      background.setAttribute('x', String(lane.bounds.x)); background.setAttribute('y', String(lane.bounds.y));
      background.setAttribute('width', String(lane.bounds.width)); background.setAttribute('height', String(lane.bounds.height));
      background.setAttribute('rx', String(this.theme.nodeBorderRadius + 6));
      background.setAttribute('fill', this.theme.colors.subgraphFill); background.setAttribute('fill-opacity', index % 2 ? '.17' : '.28');
      background.setAttribute('stroke', this.theme.colors.subgraphStroke); background.setAttribute('stroke-width', '1.25');
      laneGroup.appendChild(background);
      const header = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      header.classList.add('swimlane-header');
      header.setAttribute('fill', this.theme.colors.nodeText); header.setAttribute('font-family', this.theme.fontFamily);
      header.setAttribute('font-weight', '700');
      this.paintLabelLines(header, lane.label, { x: lane.bounds.x + 16, y: lane.bounds.y + 23 }, Math.max(11, this.theme.fontSize - 1));
      laneGroup.appendChild(header); group.appendChild(laneGroup);
    });
    svg.appendChild(group);
  }

  private renderSequence(svg: SVGSVGElement, layout: LayoutResult): void {
    const sequence = layout.sequence!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('sequence');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = 'Sequence diagram';
    group.appendChild(title);

    for (const participantBox of sequence.boxes ?? []) {
      const boxGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      boxGroup.classList.add('sequence-participant-box');
      const frame = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      frame.setAttribute('x', String(participantBox.bounds.x)); frame.setAttribute('y', String(participantBox.bounds.y));
      frame.setAttribute('width', String(participantBox.bounds.width)); frame.setAttribute('height', String(participantBox.bounds.height));
      frame.setAttribute('rx', '6');
      frame.setAttribute('fill', isSafeColorValue(participantBox.color) ? participantBox.color : this.theme.colors.subgraphFill);
      frame.setAttribute('fill-opacity', '.18');
      frame.setAttribute('stroke', this.theme.colors.subgraphStroke); frame.setAttribute('stroke-width', '1.25');
      boxGroup.appendChild(frame);
      if (participantBox.label) {
        this.appendSequenceText(boxGroup, participantBox.label, participantBox.bounds.x + 10, participantBox.bounds.y + 17, 'start', 'sequence-box-label', Math.max(10, this.theme.fontSize - 2));
      }
      group.appendChild(boxGroup);
    }

    for (const block of sequence.blocks) {
      const blockGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      blockGroup.classList.add('sequence-block');
      const frame = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      frame.setAttribute('x', String(block.bounds.x)); frame.setAttribute('y', String(block.bounds.y));
      frame.setAttribute('width', String(block.bounds.width)); frame.setAttribute('height', String(block.bounds.height));
      if (block.kind === 'rect') {
        frame.classList.add('sequence-rect');
        frame.setAttribute('fill', block.color ?? this.theme.colors.subgraphFill);
        frame.setAttribute('fill-opacity', '.45');
      } else {
        frame.setAttribute('fill', this.theme.colors.subgraphFill); frame.setAttribute('fill-opacity', '.22');
      }
      frame.setAttribute('stroke', this.theme.colors.subgraphStroke); frame.setAttribute('stroke-width', '1.25');
      blockGroup.appendChild(frame);
      if (block.label) this.appendSequenceText(blockGroup, block.label, block.bounds.x + 10, block.bounds.y + 17, 'start', 'sequence-block-label', Math.max(10, this.theme.fontSize - 2));
      for (const divider of block.dividers) {
        const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
        line.classList.add('sequence-block-divider'); line.setAttribute('x1', String(block.bounds.x)); line.setAttribute('x2', String(block.bounds.x + block.bounds.width));
        line.setAttribute('y1', String(divider.y)); line.setAttribute('y2', String(divider.y));
        line.setAttribute('stroke', this.theme.colors.subgraphStroke); line.setAttribute('stroke-width', '1'); line.setAttribute('stroke-dasharray', '4 4');
        blockGroup.appendChild(line);
        this.appendSequenceText(blockGroup, divider.label, block.bounds.x + 10, divider.y - 7, 'start', 'sequence-block-divider-label', Math.max(10, this.theme.fontSize - 3));
      }
      group.appendChild(blockGroup);
    }

    for (const lifeline of sequence.lifelines) {
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.classList.add('sequence-lifeline'); line.setAttribute('x1', String(lifeline.start.x)); line.setAttribute('x2', String(lifeline.end.x));
      line.setAttribute('y1', String(lifeline.start.y)); line.setAttribute('y2', String(lifeline.end.y));
      line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-width', '1.25'); line.setAttribute('stroke-dasharray', '6 5');
      group.appendChild(line);
      if (lifeline.destroy_y !== undefined) {
        const cross = document.createElementNS('http://www.w3.org/2000/svg', 'path');
        cross.classList.add('sequence-destroy');
        const cx = lifeline.end.x;
        const cy = lifeline.destroy_y;
        cross.setAttribute('d', `M ${cx - 6} ${cy - 6} L ${cx + 6} ${cy + 6} M ${cx - 6} ${cy + 6} L ${cx + 6} ${cy - 6}`);
        cross.setAttribute('fill', 'none'); cross.setAttribute('stroke', this.theme.colors.edgeStroke); cross.setAttribute('stroke-width', '2');
        group.appendChild(cross);
      }
    }

    for (const message of sequence.messages) {
      const messageGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      messageGroup.classList.add('sequence-message');
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      line.classList.add('sequence-message-line');
      const selfMessage = message.self_width !== undefined;
      const selfWidth = message.self_width ?? 34;
      line.setAttribute('d', selfMessage
        ? `M ${message.from_x} ${message.y} h ${selfWidth} v 24 h -${selfWidth}`
        : `M ${message.from_x} ${message.y} L ${message.to_x} ${message.y}`);
      line.setAttribute('fill', 'none'); line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-width', '1.5');
      if (message.dashed) line.setAttribute('stroke-dasharray', '5 4');
      messageGroup.appendChild(line);
      const direction = selfMessage ? 1 : Math.sign(message.to_x - message.from_x) || 1;
      const tipX = selfMessage ? message.from_x : message.to_x;
      if (message.bidirectional && !selfMessage) {
        const tailArrow = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        tailArrow.classList.add('sequence-message-arrow');
        tailArrow.setAttribute('points', `${message.from_x},${message.y} ${message.from_x + direction * 8},${message.y - 4} ${message.from_x + direction * 8},${message.y + 4}`);
        tailArrow.setAttribute('fill', this.theme.colors.edgeStroke);
        messageGroup.appendChild(tailArrow);
      }
      if (message.end_marker === 'cross') {
        const cross = document.createElementNS('http://www.w3.org/2000/svg', 'path');
        cross.classList.add('sequence-message-cross');
        cross.setAttribute('d', `M ${tipX - 4} ${message.y - 4} L ${tipX + 4} ${message.y + 4} M ${tipX - 4} ${message.y + 4} L ${tipX + 4} ${message.y - 4}`);
        cross.setAttribute('fill', 'none'); cross.setAttribute('stroke', this.theme.colors.edgeStroke); cross.setAttribute('stroke-width', '1.5');
        messageGroup.appendChild(cross);
      } else if (message.end_marker === 'none') {
        // `->` / `-->` are bare lines: the path above is the whole message, so
        // no head element is drawn.
      } else {
        const arrow = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        arrow.classList.add('sequence-message-arrow');
        arrow.setAttribute('points', `${tipX},${message.y} ${tipX - direction * 8},${message.y - 4} ${tipX - direction * 8},${message.y + 4}`);
        arrow.setAttribute('fill', this.theme.colors.edgeStroke); messageGroup.appendChild(arrow);
      }
      if (message.number !== undefined) {
        this.appendSequenceText(messageGroup, String(message.number), message.from_x + direction * 12, message.y - 9, 'middle', 'sequence-message-number', Math.max(9, this.theme.fontSize - 3));
      }
      this.appendSequenceText(messageGroup, message.label, message.label_position.x, message.label_position.y, 'middle', 'sequence-message-label', Math.max(10, this.theme.fontSize - 2));
      group.appendChild(messageGroup);
    }

    for (const activation of sequence.activations) {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('sequence-activation'); rect.setAttribute('x', String(activation.bounds.x)); rect.setAttribute('y', String(activation.bounds.y));
      rect.setAttribute('width', String(activation.bounds.width)); rect.setAttribute('height', String(activation.bounds.height));
      rect.setAttribute('fill', this.theme.colors.nodeFill); rect.setAttribute('fill-opacity', '.72'); rect.setAttribute('stroke', this.theme.colors.nodeStroke); rect.setAttribute('stroke-width', '1');
      group.appendChild(rect);
    }

    for (const note of sequence.notes) {
      const noteGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); noteGroup.classList.add('sequence-note');
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.setAttribute('x', String(note.bounds.x)); rect.setAttribute('y', String(note.bounds.y)); rect.setAttribute('width', String(note.bounds.width)); rect.setAttribute('height', String(note.bounds.height));
      rect.setAttribute('fill', this.theme.colors.subgraphFill); rect.setAttribute('stroke', this.theme.colors.subgraphStroke); rect.setAttribute('stroke-width', '1'); rect.setAttribute('rx', '4');
      noteGroup.appendChild(rect);
      this.appendSequenceLines(noteGroup, note.lines?.length ? note.lines : [note.text], note.bounds.x + note.bounds.width / 2, note.bounds.y + 15, 'sequence-note-label', Math.max(10, this.theme.fontSize - 3));
      group.appendChild(noteGroup);
    }

    let extraWidth = 0;
    for (const participant of sequence.participants) {
      const headerEnd = participant.header.x + participant.header.width / 2
        + this.measureText(participant.label, this.theme.fontSize) / 2 + 4;
      extraWidth = Math.max(extraWidth, Math.ceil(headerEnd - layout.dimensions.width));
      const participantGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); participantGroup.classList.add('sequence-participant');
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.setAttribute('x', String(participant.header.x)); rect.setAttribute('y', String(participant.header.y)); rect.setAttribute('width', String(participant.header.width)); rect.setAttribute('height', String(participant.header.height));
      rect.setAttribute('fill', this.theme.colors.nodeFill); rect.setAttribute('stroke', this.theme.colors.nodeStroke); rect.setAttribute('stroke-width', '1.5');
      if (participant.kind === 'actor') rect.setAttribute('rx', String(participant.header.height / 2));
      participantGroup.appendChild(rect);
      this.appendSequenceText(participantGroup, participant.label, participant.header.x + participant.header.width / 2, participant.header.y + participant.header.height / 2 + 5, 'middle', 'sequence-participant-label', this.theme.fontSize);
      group.appendChild(participantGroup);
    }
    if (extraWidth) {
      const width = layout.dimensions.width + extraWidth;
      svg.setAttribute('width', String(width));
      svg.setAttribute('viewBox', [0, 0, width, layout.dimensions.height].join(' '));
    }
    svg.appendChild(group);
  }

  private appendSequenceText(group: SVGGElement, value: string, x: number, y: number, anchor: 'start' | 'middle', className: string, size: number): void {
    const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    text.classList.add(className); text.textContent = value; text.setAttribute('x', String(x)); text.setAttribute('y', String(y));
    text.setAttribute('text-anchor', anchor); text.setAttribute('fill', this.theme.colors.nodeText); text.setAttribute('font-family', this.theme.fontFamily); text.setAttribute('font-size', String(size));
    group.appendChild(text);
  }

  private appendSequenceLines(group: SVGGElement, lines: string[], x: number, y: number, className: string, size: number): void {
    const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    text.classList.add(className); text.setAttribute('x', String(x)); text.setAttribute('y', String(y));
    text.setAttribute('text-anchor', 'middle'); text.setAttribute('fill', this.theme.colors.nodeText); text.setAttribute('font-family', this.theme.fontFamily); text.setAttribute('font-size', String(size));
    lines.forEach((line, index) => {
      const span = document.createElementNS('http://www.w3.org/2000/svg', 'tspan');
      span.setAttribute('x', String(x)); span.setAttribute('dy', index === 0 ? '0' : '16'); span.textContent = line; text.appendChild(span);
    });
    group.appendChild(text);
  }

  private appendKanbanText(group: SVGGElement, value: string, bounds: { x: number; y: number; width: number; height: number }, fill: string, size: number, className: string): void {
    const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    text.classList.add(className);
    text.setAttribute('text-anchor', 'middle');
    text.setAttribute('fill', fill);
    text.setAttribute('font-family', this.theme.fontFamily);
    const maxWidth = Math.max(40, bounds.width - 14);
    const measure = (line: string) => Math.max(this.measureText(line, size), Array.from(line).length * size * 0.6) * 1.04;
    const lines = value.split('\n').some(line => measure(line) > maxWidth)
      ? wrapGraphemeCaption(value, maxWidth, measure)
      : value.split('\n');
    this.paintLabelLines(text, lines.join('\n'), { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }, size, 'center');
    group.appendChild(text);
  }

  private fitC4NodeCaption(node: LayoutNode, baseline: string[]): { lines: string[]; size: number; clipped: boolean } {
    const margin = node.shape === 'Hexagon' ? Math.min(20, node.bounds.width * .09) : 8;
    const width = Math.max(1, node.bounds.width - (node.shape === 'HorizontalCylinder'
      ? node.bounds.width * .27 + 10
      : margin * 2));
    const height = Math.max(1, node.bounds.height - (node.shape === 'Cylinder' ? 28 : 12));
    const preferred = this.theme.fontSize;
    const minimum = Math.min(preferred, 9.5);
    const tokens = (s: string) => s.match(/[A-Za-z0-9]+/g)?.join('|') ?? '';
    const measured = (s: string, size: number) => {
      const conservative = Array.from(s).reduce((sum, ch) => sum + (/\p{Script=Han}/u.test(ch) ? 1.02 : .62), 0) * size;
      return Math.max(this.measureText(s, size) * 1.05, conservative);
    };
    const heightOf = (n: number, size: number) => ((n - 1) * 1.2 + 1.1) * size;
    if (baseline.every(line => measured(line, preferred) <= width) && heightOf(baseline.length, preferred) <= height
        && tokens(baseline.join(' ')) === tokens(node.label)) {
      return { lines: baseline, size: preferred, clipped: false };
    }
    const reflow = (size: number): string[] | undefined => {
      const out: string[] = [];
      for (const logical of node.label.split('\n')) {
        const words = logical.match(/\s+|\p{Script=Han}|[^\s\p{Script=Han}]+/gu) ?? [];
        let line = '', space = '';
        for (const word of words) {
          if (!word.trim()) { if (line) space = ' '; continue; }
          if (measured(word, size) > width) return;
          const candidate = line + space + word;
          if (line && measured(candidate, size) > width) {
            out.push(line);
            line = word;
          } else line = candidate;
          space = '';
        }
        if (line) out.push(line);
      }
      return out;
    };
    for (let size = preferred; size >= minimum; size -= .5) {
      const lines = reflow(size);
      if (lines?.length && heightOf(lines.length, size) <= height) return { lines, size, clipped: false };
    }
    // Keep a readable, bounded visual caption; the node title still exposes the complete original.
    const lines = (reflow(minimum) ?? [node.label.split('\n')[0] ?? '']).slice(0, Math.max(1, Math.floor((height / minimum + .1) / 1.2)));
    const last = Array.from(lines.pop() ?? '');
    let lo = 0, hi = last.length + 1;
    while (lo + 1 < hi) {
      const mid = (lo + hi) >>> 1;
      if (measured(last.slice(0, mid).join('') + '…', minimum) <= width) lo = mid;
      else hi = mid;
    }
    if (heightOf(1, minimum) <= height && measured('…', minimum) <= width) lines.push(last.slice(0, lo).join('') + '…');
    return { lines, size: minimum, clipped: true };
  }

  /** Fit within the outer ring so the node bounds and routing ports stay fixed. */
  private fitDoubleCircleCaption(node: LayoutNode, value: string): { value: string; size: number; radius: number; shortened?: true } {
    const diameter = Math.min(node.bounds.width, node.bounds.height);
    const base = diameter * .3;
    const outer = diameter / 2;
    const strokeWidth = Number.parseFloat(node.style?.stroke_width ?? '1.5');
    const stroke = Number.isFinite(strokeWidth) ? Math.max(0, strokeWidth) : 1.5;
    const maxRadius = Math.max(base, outer - Math.max(6, stroke + 4, outer * .12));
    const margin = 5.5 + stroke / 2;
    const preferred = this.theme.fontSize;
    const minimum = Math.min(preferred, 12);
    const baseline = value.split('\n');
    const width = (text: string, size: number) => {
      const glyphUnits = Array.from(text).reduce((sum, ch) => {
        if (/\p{Mark}|\u200d/u.test(ch)) return sum;
        if (/\p{Script=Han}|\p{Script=Hiragana}|\p{Script=Katakana}|\p{Script=Hangul}|\p{Extended_Pictographic}/u.test(ch)) return sum + 1.07;
        return sum + (/\s/u.test(ch) ? .35 : .65);
      }, 0);
      return Math.max(glyphUnits * size, this.measureText(text, size) * 1.07);
    };
    const reach = (lines: string[], size: number) => Math.max(...lines.map((line, index) => {
      const offset = Math.abs(index - (lines.length - 1) / 2) * size * 1.2;
      return Math.hypot(width(line, size) / 2, offset + size * .76) + margin;
    }));
    const fitted = (lines: string[], size: number, needed: number) => ({
      value: lines.join('\n'), size, radius: Math.min(maxRadius, Math.max(base, Math.ceil(needed * 4) / 4)),
    });
    const radius = reach(baseline, preferred);
    if (radius <= base) return { value, size: preferred, radius: base };
    if (radius <= maxRadius) return fitted(baseline, preferred, radius);

    // Match each wrapped line to its actual circle chord: the center has
    // room for longer text than the top and bottom of a tall caption.
    const chordFor = (index: number, rows: number, size: number) => {
      const y = Math.abs(index - (rows - 1) / 2) * size * 1.2 + size * .76;
      return 2 * Math.sqrt(Math.max(0, (maxRadius - margin) ** 2 - y ** 2));
    };
    const segmenter = typeof Intl.Segmenter === 'function'
      ? new Intl.Segmenter(undefined, { granularity: 'grapheme' }) : undefined;
    const segments = baseline.map(line => segmenter
      ? Array.from(segmenter.segment(line), part => part.segment) : [...line]);
    const reflow = (rows: number, size: number, measure: (line: string) => number): string[] | undefined => {
      const chords = Array.from({ length: rows }, (_, row) => chordFor(row, rows, size));
      if (chords[0] < size * .5) return;
      const dead = new Set<string>();
      const walk = (row: number, line: number, start: number): string[] | undefined => {
        if (line === segments.length) return row === rows ? [] : undefined;
        if (rows - row < segments.length - line) return;
        const key = [row, line, start].join(':');
        if (dead.has(key)) return;
        const parts = segments[line];
        if (!parts.length) {
          const rest = walk(row + 1, line + 1, 0);
          if (rest) return ['', ...rest];
        } else {
          let value = '';
          const chunks: { value: string; end: number; wordBreak: boolean }[] = [];
          for (let end = start; end < parts.length; end++) {
            value += parts[end];
            if (measure(value) > chords[row]) break;
            const wordBreak = end === parts.length - 1 || /\s|[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]|\p{Punctuation}/u.test(parts[end]);
            chunks.push({ value, end: end + 1, wordBreak });
          }
          chunks.reverse().sort((a, b) => Number(b.wordBreak) - Number(a.wordBreak));
          for (const chunk of chunks) {
            const rest = chunk.end === parts.length
              ? walk(row + 1, line + 1, 0) : walk(row + 1, line, chunk.end);
            if (rest) return [chunk.value, ...rest];
          }
        }
        dead.add(key);
        return;
      };
      return walk(0, 0, 0);
    };
    for (let size = preferred; size >= minimum; size -= .5) {
      const cache = new Map<string, number>();
      const measure = (text: string) => {
        const previous = cache.get(text);
        if (previous !== undefined) return previous;
        const w = width(text, size);
        cache.set(text, w);
        return w;
      };
      for (let rows = baseline.length; rows <= 20; rows++) {
        if (chordFor(0, rows, size) < size * .5) break;
        const lines = reflow(rows, size, measure);
        if (!lines) continue;
        const need = reach(lines, size);
        if (need <= maxRadius) return fitted(lines, size, need);
      }
    }

    // If a custom font or caption exceeds the bounded layout, show a safe
    // excerpt plus an ellipsis rather than drawing text through either ring.
    for (let rows = 12; rows >= 1; rows--) {
      const chord = chordFor(0, rows, minimum);
      if (chord < minimum) continue;
      const source = wrapGraphemeCaption(value, chord, line => width(line, minimum));
      const snippet = source.slice(0, rows);
      const last = snippet.pop() ?? '';
      snippet.push(wrapGraphemeCaption(last + '…', chord, line => width(line, minimum))[0].replace(/…$/u, '') + '…');
      const need = reach(snippet, minimum);
      if (need <= maxRadius) return { ...fitted(snippet, minimum, need), shortened: true };
    }
    return { value: '', size: minimum, radius: base, shortened: true };
  }

  private renderNode(node: LayoutNode, milestone = false, c4 = false, requirement = false, usecase = false, flowchart = false): SVGGElement {
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    g.classList.add('node');
    g.setAttribute('id', `node-${node.id}`);
    if (usecase) g.setAttribute('data-usecase-role', node.shape === 'UsecaseActor' ? 'actor'
      : node.shape === 'UsecaseEllipse' ? 'case-ellipse' : 'case-rectangle');
    const adornment = usecase ? node.usecase : undefined;
    if (adornment) {
      const actor = node.shape === 'UsecaseActor';
      if (actor) g.setAttribute('data-usecase-variant', adornment.hollow ? 'hollow' : 'normal');
      const name = [node.label.replace(/\s+/g, ' '),
        adornment.hollow ? 'hollow actor' : actor ? 'actor' : 'use case',
        adornment.business ? 'business' : '', adornment.stereotype ? '«' + adornment.stereotype + '»' : ''];
      g.setAttribute('role', 'img');
      g.setAttribute('aria-label', name.filter(Boolean).join(', '));
    }

    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = node.label;
    g.appendChild(title);

    const shape = this.createNodeShape(node);
    const textOnly = node.shape === 'TextBlock';
    const uncaptionedSymbol = (node.shape === 'Circle' || node.shape === 'DoubleCircle' || node.shape === 'Bar')
      && !node.label.trim() && !node.icon;
    const glyphFill = node.shape === 'FilledJunction' || (uncaptionedSymbol && (node.shape === 'Circle' || node.shape === 'Bar'))
      ? this.theme.colors.nodeStroke
      : node.shape === 'SmallStart' || node.shape === 'FlowForkJoin' ? this.theme.colors.edgeStroke : undefined;
    shape.setAttribute('fill', isSafeColorValue(node.style?.fill) ? node.style.fill : textOnly ? 'none' : glyphFill ?? this.theme.colors.nodeFill);
    shape.setAttribute('stroke', isSafeColorValue(node.style?.stroke) ? node.style.stroke : this.theme.colors.nodeStroke);
    shape.setAttribute('stroke-width', node.style?.stroke_width ?? (textOnly ? '0' : '1.5'));
    if (node.style?.stroke_dasharray) shape.setAttribute('stroke-dasharray', node.style.stroke_dasharray);
    if (uncaptionedSymbol && node.shape === 'DoubleCircle') {
      const inner = shape.querySelector('circle:nth-child(2)');
      inner?.setAttribute('fill', this.theme.colors.nodeStroke);
      inner?.setAttribute('stroke', 'none');
    }
    g.appendChild(shape);
    if (adornment?.business && node.shape === 'UsecaseEllipse') {
      // A chord near the right shoulder, clear of the label track.
      const a = .82, b = .96, r = node.bounds.width / 2, h = node.bounds.height / 2;
      const point = (ratio: number, sign: number) => ({
        x: node.center.x + r * ratio,
        y: node.center.y + sign * h * Math.sqrt(1 - ratio * ratio) * .96,
      });
      g.appendChild(this.usecaseSlash(point(a, 1), point(b, -1)));
    }
    // Like the source glyphs, keep the annotation off the painted symbol.
    // The source and the SVG title still carry it through export.
    if (shape.hasAttribute('data-flow-symbol') || node.shape === 'CollateHourglass' || uncaptionedSymbol) {
      g.setAttribute('role','img');
      g.setAttribute('aria-label', node.label || node.id);
      return g;
    }

    const labelLines = node.label_lines?.length ? node.label_lines : [node.label];
    const explicitColor = node.style?.color;
    const customFill = node.style?.fill;
    const fill = isSafeColorValue(explicitColor) ? explicitColor
      : requirement && isHexColor(customFill) ? contrastInk(customFill, Math.sqrt(1.05 * .05) - .05)
      : this.theme.colors.nodeText;
    if (node.icon) g.appendChild(this.createIconTile(node.icon));
    // The icon token, when a label carries one, starts the first line. It is
    // read from that line whatever follows it: with a line break after it the
    // label used to skip this branch and paint the raw token as text. A node
    // that already has a layout icon keeps its label as plain text.
    const fontAwesomeLabel = node.icon || c4 ? undefined : parseFontAwesomeLabel(labelLines[0] ?? '');
    const titleLabel = fontAwesomeLabel
      ? ([fontAwesomeLabel.text, ...labelLines.slice(1)].filter(Boolean).join('\n') || fontAwesomeLabel.name)
      : labelLines.map(stripUnknownFontAwesomeToken).join('\n');
    if (titleLabel !== labelLines.join('\n')) title.textContent = titleLabel;
    const frame = frameDecoration(node.shape, node.bounds);
    const framedCenter = isPaperShape(node.shape) ? paperCaption(node.bounds,node.shape)
      : isDeviceShape(node.shape) ? deviceCaption(node.bounds,node.shape,node.center)
      : frame ? { x: node.center.x + frame.dx, y: node.center.y + frame.dy }
      : braceCaption(node.shape, workshopCaption(node.bounds,node.shape,node.center));
    if (fontAwesomeLabel) {
      this.appendFontAwesomeLabel(g, fontAwesomeLabel, labelLines.slice(1), framedCenter, fill);
    } else {
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('text-anchor', 'middle');
      text.setAttribute('fill', fill);
      text.setAttribute('font-family', this.theme.fontFamily);
      const weight = node.style?.font_weight;
      if (requirement && (weight === 'normal' || weight === 'bold')) text.setAttribute('font-weight', weight);
      // A layout icon sits above the caption, which is centered in the room
      // between the tile and the node edge.
      if (milestone) text.setAttribute('text-anchor', 'start');
      const captionCenter = node.shape === 'UsecaseActor'
        ? {x:node.center.x,y:node.bounds.y + (45 + node.bounds.height) / 2}
        : milestone ? { x: node.bounds.x + node.bounds.width + 10, y: node.center.y } : node.icon
        ? {
          x: node.center.x,
          y: (node.icon.bounds.y + node.icon.bounds.height + node.bounds.y + node.bounds.height) / 2,
        }
        : node.shape === 'LeftNotchedRectangle'
          ? { ...node.center, x: node.center.x + leftNotchDepth(node.bounds) / 2 }
        : c4 && node.shape === 'HorizontalCylinder'
          ? { ...node.center, x: node.center.x + node.bounds.width * .045 }
          : framedCenter;
      if (c4 && !node.icon) {
        const fitted = this.fitC4NodeCaption(node, labelLines);
        if (fitted.clipped) g.setAttribute('data-c4-node-caption-shortened', '');
        this.paintLabelLines(text, fitted.lines.join('\n'), captionCenter, fitted.size, 'center');
      } else {
        const value = labelLines.map(stripUnknownFontAwesomeToken).join('\n');
        const stereo = adornment?.stereotype_lines;
        if (stereo?.length) {
          const font = this.theme.fontSize;
          const stereoSize = Math.max(9, font - 2);
          const meta = text.cloneNode(false) as SVGTextElement;
          meta.setAttribute('data-usecase-stereotype', '');
          const mainHeight = labelLines.length * 1.2 * font;
          const metaHeight = stereo.length * 1.2 * stereoSize;
          this.paintLabelLines(meta, stereo.join('\n'),
            { ...captionCenter, y: captionCenter.y - (mainHeight + 3) / 2 }, stereoSize, 'center');
          this.paintLabelLines(text, value,
            { ...captionCenter, y: captionCenter.y + (metaHeight + 3) / 2 }, font, 'center');
          g.appendChild(meta);
        } else if (flowchart && node.shape === 'DoubleCircle' && !node.icon) {
          const fitted = this.fitDoubleCircleCaption(node, value);
          shape.querySelector('circle:nth-child(2)')?.setAttribute('r', String(fitted.radius));
          if (fitted.shortened) g.setAttribute('data-double-circle-caption-shortened', '');
          this.paintLabelLines(text, fitted.value, captionCenter, fitted.size, 'center');
        } else {
          this.paintLabelLines(text, value, captionCenter, this.theme.fontSize, 'center');
        }
      }
      g.appendChild(text);
    }

    return g;
  }

  /**
   * Draw a layout-positioned icon tile: a filled rounded square holding a
   * glyph, the icon text, or a `?` placeholder for a glyph this build cannot
   * draw.
   *
   * The tile inverts its host: the host's stroke color fills the tile and the
   * host's fill color draws on it, so the tile reads on both themes.
   */
  private createIconTile(icon: LayoutIcon): SVGGElement {
    const group = document.createElementNS(SVG_NS, 'g');
    group.classList.add('icon-tile');
    if (icon.kind === 'glyph') group.setAttribute('data-icon', icon.name);
    const { x, y, width, height } = icon.bounds;
    const tileFill = this.theme.colors.nodeStroke;
    const drawing = sameColor(tileFill, this.theme.colors.nodeFill)
      ? contrastInk(tileFill)
      : this.theme.colors.nodeFill;
    const tile = document.createElementNS(SVG_NS, 'rect');
    tile.setAttribute('x', String(x));
    tile.setAttribute('y', String(y));
    tile.setAttribute('width', String(width));
    tile.setAttribute('height', String(height));
    tile.setAttribute('rx', String(Math.min(6, height / 4)));
    tile.setAttribute('ry', String(Math.min(6, height / 4)));
    tile.setAttribute('fill', tileFill);
    group.appendChild(tile);

    const centerX = x + width / 2;
    const centerY = y + height / 2;
    if (icon.kind === 'text') {
      // The layout already shortened the text to what fits; runs of
      // whitespace (a line break inside icon text) paint as one space.
      this.appendTileText(group, icon.text.replace(/\s+/g, ' ').trim(), centerX, centerY, Math.min(ICON_TEXT_FONT_SIZE, height * 0.45), drawing, '600');
      return group;
    }
    const glyph = getArchitectureIconGlyph(icon.name);
    if (glyph) {
      this.appendGlyph(group, glyph, centerX, centerY, height * 0.64, drawing, { 'aria-label': icon.name });
      return group;
    }
    // Mermaid answers an icon it cannot draw with a question mark.
    this.appendTileText(group, '?', centerX, centerY, height * 0.6, drawing, '700');
    return group;
  }

  private appendTileText(
    group: SVGGElement,
    value: string,
    x: number,
    y: number,
    fontSize: number,
    fill: string,
    fontWeight: string,
  ): void {
    const text = document.createElementNS(SVG_NS, 'text');
    text.setAttribute('text-anchor', 'middle');
    text.setAttribute('dominant-baseline', 'central');
    text.setAttribute('font-family', this.theme.fontFamily);
    text.setAttribute('font-size', String(fontSize));
    text.setAttribute('font-weight', fontWeight);
    text.setAttribute('fill', fill);
    text.setAttribute('x', String(x));
    text.setAttribute('y', String(y));
    text.textContent = value;
    group.appendChild(text);
  }

  /** Draw a glyph centered on a point in a `size`-square box. */
  private appendGlyph(
    group: SVGGElement,
    glyph: FontAwesomeIcon,
    centerX: number,
    centerY: number,
    size: number,
    fill: string,
    attributes: Record<string, string>,
  ): void {
    const element = document.createElementNS(SVG_NS, 'svg');
    element.setAttribute('role', 'img');
    for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
    element.setAttribute('x', String(centerX - size / 2));
    element.setAttribute('y', String(centerY - size / 2));
    element.setAttribute('width', String(size));
    element.setAttribute('height', String(size));
    element.setAttribute('viewBox', fontAwesomeViewBox(glyph));
    element.setAttribute('fill', fill);
    element.setAttribute('color', fill);
    element.innerHTML = fontAwesomeBody(glyph);
    group.appendChild(element);
  }

  /**
   * Draw a `fa:fa-name` label: the glyph, its text on the same line, and the
   * lines after it stacked below and centered on the anchor.
   */
  private appendFontAwesomeLabel(
    group: SVGGElement,
    label: FontAwesomeLabel,
    linesBelow: string[],
    center: Point,
    fill: string,
    fontSize = this.theme.fontSize,
  ): void {
    const iconSize = fontSize;
    const gap = label.text ? 4 : 0;
    const textWidth = label.text ? this.measureText(label.text, fontSize) : 0;
    const totalWidth = iconSize + gap + textWidth;
    const startX = center.x - totalWidth / 2;
    // Same line step as `paintLabelLines`: the whole stack is centered on
    // the anchor, so the icon line moves up by half of what is below it.
    const step = fontSize * 1.2;
    const firstLineY = center.y - (linesBelow.length * step) / 2;
    this.appendGlyph(group, label.icon, startX + iconSize / 2, firstLineY, iconSize, fill, {
      'data-icon': `fa:${label.name}`,
      'aria-label': label.name,
    });

    if (label.text) {
      const text = document.createElementNS(SVG_NS, 'text');
      text.setAttribute('text-anchor', 'middle');
      text.setAttribute('fill', fill);
      text.setAttribute('font-family', this.theme.fontFamily);
      this.paintLabelLines(text, label.text, { x: startX + iconSize + gap + textWidth / 2, y: firstLineY }, fontSize, 'center');
      group.appendChild(text);
    }
    if (linesBelow.length === 0) return;

    const rest = document.createElementNS(SVG_NS, 'text');
    rest.setAttribute('text-anchor', 'middle');
    rest.setAttribute('fill', fill);
    rest.setAttribute('font-family', this.theme.fontFamily);
    const belowCenter = firstLineY + step + ((linesBelow.length - 1) * step) / 2;
    this.paintLabelLines(rest, linesBelow.map(stripUnknownFontAwesomeToken).join('\n'), { x: center.x, y: belowCenter }, fontSize, 'center');
    group.appendChild(rest);
  }

  private usecaseSlash(start: Point, end: Point): SVGPathElement {
    const marker = document.createElementNS(SVG_NS, 'path');
    marker.setAttribute('data-usecase-business-slash', '');
    marker.setAttribute('d', 'M ' + start.x + ' ' + start.y + ' L ' + end.x + ' ' + end.y);
    marker.setAttribute('fill', 'none');
    marker.setAttribute('stroke', this.theme.colors.nodeStroke);
    marker.setAttribute('stroke-width', '1.4');
    marker.setAttribute('stroke-linecap', 'round');
    return marker;
  }

  private createNodeShape(node: LayoutNode): SVGElement {
    const { bounds, shape } = node;
    const { x, y, width, height } = bounds;
    const cx = node.center.x;
    const cy = node.center.y;

    switch (shape) {
      case 'UsecaseEllipse': {
        const ellipse = document.createElementNS(SVG_NS, 'ellipse');
        ellipse.setAttribute('cx', String(cx));
        ellipse.setAttribute('cy', String(cy));
        ellipse.setAttribute('rx', String(width / 2));
        ellipse.setAttribute('ry', String(height / 2));
        return ellipse;
      }
      case 'UsecaseActor': {
        const g = document.createElementNS(SVG_NS, 'g');
        const frame = document.createElementNS(SVG_NS, 'rect');
        for (const [key,value] of Object.entries({x,y,width,height,rx:7})) {
          frame.setAttribute(key,String(value));
        }
        frame.setAttribute('fill-opacity', '.32');
        frame.setAttribute('stroke-opacity', '.3');
        const head = document.createElementNS(SVG_NS, 'circle');
        head.setAttribute('cx', String(cx));
        head.setAttribute('cy', String(y + 12));
        head.setAttribute('r', node.usecase?.hollow || node.usecase?.business ? '5.2' : '4.5');
        head.setAttribute('fill','none');
        const body = document.createElementNS(SVG_NS, 'path');
        if (node.usecase?.hollow) {
          body.setAttribute('data-usecase-hollow', '');
          const p = (dx: number, dy: number) => (cx + dx) + ' ' + (y + dy);
          const figure = [[-4, 18], [-9, 21], [-8, 25], [-4, 24], [-4, 28], [-8, 38], [-4, 40],
            [0, 33], [4, 40], [8, 38], [4, 28], [4, 24], [8, 25], [9, 21], [4, 18]];
          body.setAttribute('d', 'M ' + figure.map(([dx,dy]) => p(dx,dy)).join(' L ') + ' Z');
          body.setAttribute('stroke-linejoin','round');
        } else {
          body.setAttribute('d', `M ${cx} ${y + 17} V ${y + 29} M ${cx - 8} ${y + 22} H ${cx + 8} M ${cx - 7} ${y + 39} L ${cx} ${y + 29} L ${cx + 7} ${y + 39}`);
        }
        body.setAttribute('fill','none');
        body.setAttribute('stroke-linecap','round');
        g.setAttribute('data-usecase-actor-glyph','');
        g.append(frame,head,body);
        if (node.usecase?.business) g.appendChild(this.usecaseSlash({x:cx+.8,y:y+16.5}, {x:cx+4.4,y:y+10.2}));
        return g;
      }
      case 'RoundedRect': {
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(x));
        rect.setAttribute('y', String(y));
        rect.setAttribute('width', String(width));
        rect.setAttribute('height', String(height));
        rect.setAttribute('rx', String(this.theme.nodeBorderRadius + 8));
        rect.setAttribute('ry', String(this.theme.nodeBorderRadius + 8));
        return rect;
      }
      case 'Stadium': {
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(x));
        rect.setAttribute('y', String(y));
        rect.setAttribute('width', String(width));
        rect.setAttribute('height', String(height));
        rect.setAttribute('rx', String(height / 2));
        rect.setAttribute('ry', String(height / 2));
        return rect;
      }
      case 'Diamond': {
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        polygon.setAttribute('points', `${cx},${y} ${x + width},${cy} ${cx},${y + height} ${x},${cy}`);
        return polygon;
      }
      case 'Circle': {
        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        const r = Math.min(width, height) / 2;
        circle.setAttribute('cx', String(cx));
        circle.setAttribute('cy', String(cy));
        circle.setAttribute('r', String(r));
        return circle;
      }
      case 'Hexagon': {
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        const offset = width * 0.25;
        polygon.setAttribute('points', [
          `${x + offset},${y}`,
          `${x + width - offset},${y}`,
          `${x + width},${cy}`,
          `${x + width - offset},${y + height}`,
          `${x + offset},${y + height}`,
          `${x},${cy}`,
        ].join(' '));
        return polygon;
      }
      case 'ParallelogramLeft':
      case 'TrapezoidTop':
      case 'LeftNotchedRectangle':
      case 'Card': {
        const polygon = document.createElementNS(SVG_NS, 'polygon');
        polygon.setAttribute('points', flowOutlinePolygon(bounds, shape).map(p => `${p.x},${p.y}`).join(' '));
        return polygon;
      }
      case 'Parallelogram': {
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        const offset = width * 0.15;
        polygon.setAttribute('points', [
          `${x + offset},${y}`,
          `${x + width},${y}`,
          `${x + width - offset},${y + height}`,
          `${x},${y + height}`,
        ].join(' '));
        return polygon;
      }
      case 'Trapezoid': {
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        const offset = width * 0.15;
        polygon.setAttribute('points', [
          `${x + offset},${y}`,
          `${x + width - offset},${y}`,
          `${x + width},${y + height}`,
          `${x},${y + height}`,
        ].join(' '));
        return polygon;
      }
      case 'DoubleCircle': {
        const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
        const outer = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        outer.setAttribute('cx', String(cx));
        outer.setAttribute('cy', String(cy));
        outer.setAttribute('r', String(Math.min(width, height) / 2));
        const inner = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        inner.setAttribute('cx', String(cx));
        inner.setAttribute('cy', String(cy));
        inner.setAttribute('r', String(Math.min(width, height) * 0.3));
        group.appendChild(outer);
        group.appendChild(inner);
        return group;
      }
      case 'HorizontalCylinder': {
        const cap = width * .09;
        const body = document.createElementNS(SVG_NS, 'path');
        body.setAttribute('d',
          `M ${x + cap} ${y} H ${x + width - cap} A ${cap} ${height / 2} 0 0 1 ${x + width - cap} ${y + height} `
          + `H ${x + cap} A ${cap} ${height / 2} 0 0 1 ${x + cap} ${y} Z`);
        const opening = document.createElementNS(SVG_NS, 'path');
        opening.setAttribute('d', `M ${x + cap} ${y} A ${cap} ${height / 2} 0 0 1 ${x + cap} ${y + height}`);
        opening.setAttribute('fill', 'none');
        const group = document.createElementNS(SVG_NS, 'g');
        group.setAttribute('data-node-shape', 'horizontal-cylinder');
        group.append(body, opening);
        return group;
      }
      case 'LinedProcess':
      case 'DividedProcess':
      case 'WindowPane':
      case 'TaggedProcess': {
        const group = document.createElementNS(SVG_NS, 'g');
        const outline = document.createElementNS(SVG_NS, 'rect');
        for (const [key, value] of Object.entries({ x, y, width, height })) outline.setAttribute(key, String(value));
        group.appendChild(outline);
        for (const [a, b] of frameDecoration(shape, bounds)!.lines) {
          const rule = document.createElementNS(SVG_NS, 'line');
          for (const [key, value] of Object.entries({ x1: a.x, y1: a.y, x2: b.x, y2: b.y })) rule.setAttribute(key, String(value));
          group.appendChild(rule);
        }
        return group;
      }
      case 'SmallStart':
      case 'FilledJunction':
      case 'FramedStop':
      case 'CrossedSummary': {
        const r = Math.min(width,height)/2;
        const glyph = document.createElementNS(SVG_NS,'g');
        glyph.setAttribute('data-flow-symbol',shape);
        const circle = (radius: number) => {
          const el = document.createElementNS(SVG_NS,'circle');
          el.setAttribute('cx',String(cx));
          el.setAttribute('cy',String(cy));
          el.setAttribute('r',String(radius));
          return el;
        };
        glyph.appendChild(circle(r));
        if (shape === 'FramedStop') {
          const dot = circle(r*5/14);
          dot.setAttribute('fill',isSafeColorValue(node.style?.stroke) ? node.style.stroke : this.theme.colors.nodeStroke);
          dot.setAttribute('stroke','none');
          glyph.appendChild(dot);
        } else if (shape === 'CrossedSummary') {
          const leg = r/Math.SQRT2;
          for (const sign of [-1,1]) {
            const rule = document.createElementNS(SVG_NS,'line');
            rule.setAttribute('x1',String(cx-leg)); rule.setAttribute('x2',String(cx+leg));
            rule.setAttribute('y1',String(cy-sign*leg)); rule.setAttribute('y2',String(cy+sign*leg));
            glyph.appendChild(rule);
          }
        }
        return glyph;
      }
      case 'FlowForkJoin': {
        const bar = document.createElementNS(SVG_NS,'rect');
        bar.setAttribute('data-flow-symbol',shape);
        for (const [key,value] of Object.entries({x,y,width,height})) bar.setAttribute(key,String(value));
        return bar;
      }
      case 'DelayCap':
      case 'DirectStorage':
      case 'LinedDisk':
      case 'CurvedDisplay':
      case 'StoredData': {
        const device = document.createElementNS(SVG_NS,'g');
        device.setAttribute('data-device-shape',shape);
        const { outline,seams } = deviceGeometry(bounds,shape);
        const shell = document.createElementNS(SVG_NS,'path');
        shell.setAttribute('data-device-outline','');
        shell.setAttribute('d',outline);
        device.appendChild(shell);
        for (const d of seams) {
          const seam = document.createElementNS(SVG_NS,'path');
          seam.setAttribute('data-device-seam','');
          seam.setAttribute('d',d);
          seam.setAttribute('fill','none');
          device.appendChild(seam);
        }
        return device;
      }
      case 'BraceLeft':
      case 'BraceRight':
      case 'BracePair': {
        const group = document.createElementNS(SVG_NS, 'g');
        group.setAttribute('data-annotation-shape', shape);
        for (const side of (shape === 'BracePair' ? ['left', 'right'] : [shape === 'BraceLeft' ? 'left' : 'right']) as ('left' | 'right')[]) {
          const path = document.createElementNS(SVG_NS, 'path');
          path.setAttribute('d', braceStroke(bounds, side));
          path.setAttribute('fill', 'none');
          path.setAttribute('stroke-linecap', 'round');
          group.appendChild(path);
        }
        return group;
      }
      case 'LightningBolt': {
        const outline = document.createElementNS(SVG_NS, 'polygon');
        outline.setAttribute('data-annotation-shape', shape);
        outline.setAttribute('data-flow-symbol', shape);
        outline.setAttribute('points', boltOutline(bounds).map(p => p.x + ',' + p.y).join(' '));
        return outline;
      }
      case 'CollateHourglass':
      case 'ExtractTriangle':
      case 'LoopLimit':
      case 'FlippedTriangle':
      case 'SlopedRectangle': {
        const outline = document.createElementNS(SVG_NS, 'polygon');
        outline.setAttribute('data-workshop-shape', shape);
        outline.setAttribute('points', workshopPolygon(bounds,shape).map(p=>p.x+','+p.y).join(' '));
        return outline;
      }
      case 'StackedProcess': {
        const stack = document.createElementNS(SVG_NS, 'g');
        stack.setAttribute('data-workshop-shape', shape);
        for (const layer of processLayers(bounds)) {
          const frame = document.createElementNS(SVG_NS, 'rect');
          for (const [attr,val] of Object.entries(layer)) frame.setAttribute(attr,String(val));
          stack.appendChild(frame);
        }
        return stack;
      }
      case 'PaperTape': {
        const tape = document.createElementNS(SVG_NS, 'path');
        tape.setAttribute('data-workshop-shape', shape);
        tape.setAttribute('d', tapePath(bounds));
        return tape;
      }
      case 'Document':
      case 'LinedDocument':
      case 'StackedDocument':
      case 'TaggedDocument': {
        const group = document.createElementNS(SVG_NS, 'g');
        group.setAttribute('data-paper-shape', shape);
        const { paths, rule } = paperGeometry(bounds, shape);
        for (const d of paths) {
          const sheet = document.createElementNS(SVG_NS, 'path');
          sheet.setAttribute('d', d);
          sheet.setAttribute('data-paper-sheet', '');
          group.appendChild(sheet);
        }
        if (rule) {
          const mark = document.createElementNS(SVG_NS, 'path');
          mark.setAttribute('d', rule);
          mark.setAttribute('fill', 'none');
          mark.setAttribute('data-paper-rule', '');
          group.appendChild(mark);
        }
        return group;
      }
      case 'TextBlock': {
        const surface = document.createElementNS(SVG_NS, 'rect');
        surface.classList.add('text');
        for (const [key, value] of Object.entries({ x, y, width, height })) surface.setAttribute(key, String(value));
        return surface;
      }
      case 'DataStore': {
        const group = document.createElementNS(SVG_NS, 'g');
        const surface = document.createElementNS(SVG_NS, 'rect');
        for (const [key, value] of Object.entries({ x, y, width, height })) surface.setAttribute(key, String(value));
        surface.setAttribute('stroke', 'none');
        group.appendChild(surface);
        for (const level of [y, y + height]) {
          const rail = document.createElementNS(SVG_NS, 'line');
          for (const [key, value] of Object.entries({ x1: x, y1: level, x2: x + width, y2: level })) rail.setAttribute(key, String(value));
          group.appendChild(rail);
        }
        return group;
      }
      case 'Cylinder': {
        const cap = height * 0.18;
        const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
        const bodyTop = y + cap / 2;
        const bodyBottom = y + height - cap / 2;
        path.setAttribute(
          'd',
          `M ${x} ${bodyTop} A ${width / 2} ${cap / 2} 0 0 1 ${x + width} ${bodyTop} `
          + `L ${x + width} ${bodyBottom} A ${width / 2} ${cap / 2} 0 0 1 ${x} ${bodyBottom} Z`,
        );
        const lid = document.createElementNS('http://www.w3.org/2000/svg', 'path');
        lid.setAttribute(
          'd',
          `M ${x} ${bodyTop} A ${width / 2} ${cap / 2} 0 0 0 ${x + width} ${bodyTop}`,
        );
        lid.setAttribute('fill', 'none');
        const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
        group.appendChild(path);
        group.appendChild(lid);
        return group;
      }
      case 'Asymmetric': {
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        const notch = width * 0.18;
        polygon.setAttribute('points', [
          `${x},${y}`,
          `${x + width - notch},${y}`,
          `${x + width},${cy}`,
          `${x + width - notch},${y + height}`,
          `${x},${y + height}`,
        ].join(' '));
        return polygon;
      }
      case 'Subroutine': {
        const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(x));
        rect.setAttribute('y', String(y));
        rect.setAttribute('width', String(width));
        rect.setAttribute('height', String(height));
        rect.setAttribute('rx', String(this.theme.nodeBorderRadius));
        rect.setAttribute('ry', String(this.theme.nodeBorderRadius));
        const inset = width * 0.09;
        for (const side of [x + inset, x + width - inset]) {
          const rule = document.createElementNS('http://www.w3.org/2000/svg', 'line');
          rule.setAttribute('x1', String(side));
          rule.setAttribute('y1', String(y));
          rule.setAttribute('x2', String(side));
          rule.setAttribute('y2', String(y + height));
          group.appendChild(rule);
        }
        group.insertBefore(rect, group.firstChild);
        return group;
      }
      case 'Bar': {
        const bar = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        if (width < height) {
          bar.setAttribute('x', String(cx - width / 2));
          bar.setAttribute('y', String(y));
          bar.setAttribute('width', String(width));
          bar.setAttribute('height', String(height));
        } else {
          bar.setAttribute('x', String(x));
          bar.setAttribute('y', String(cy - 5));
          bar.setAttribute('width', String(width));
          bar.setAttribute('height', '10');
        }
        bar.setAttribute('rx', '3');
        bar.setAttribute('fill', this.theme.colors.nodeStroke);
        return bar;
      }
      case 'Rectangle':
      default: {
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(x));
        rect.setAttribute('y', String(y));
        rect.setAttribute('width', String(width));
        rect.setAttribute('height', String(height));
        rect.setAttribute('rx', String(this.theme.nodeBorderRadius));
        rect.setAttribute('ry', String(this.theme.nodeBorderRadius));
        return rect;
      }
    }
  }

  private renderEdge(edge: LayoutEdge, nodeMap: Map<string, LayoutNode>, lanes: EdgeLanes, pathOverride?: EdgePathResult): SVGGElement {
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    g.classList.add('edge');

    const sourceNode = nodeMap.get(edge.from);
    const targetNode = nodeMap.get(edge.to);

    if (!sourceNode || !targetNode) return g;

    const endMarkerStyle = edge.end_marker ? markerToArrowStyle(edge.end_marker) : null;
    const fontSize = this.theme.fontSize - 2;
    const rawLabelLines = edge.label_lines?.length ? edge.label_lines : [edge.label ?? ''];
    const fontAwesomeLabel = edge.label ? parseFontAwesomeLabel(rawLabelLines[0] ?? '') : undefined;
    const labelLines = fontAwesomeLabel
      ? rawLabelLines.slice(1).map(stripUnknownFontAwesomeToken)
      : rawLabelLines.map(stripUnknownFontAwesomeToken);
    const firstLineWidth = fontAwesomeLabel
      ? fontSize + (fontAwesomeLabel.text ? 4 + this.measureText(fontAwesomeLabel.text, fontSize) : 0)
      : this.measureText(labelLines[0] ?? '', fontSize);
    const remainingWidths = (fontAwesomeLabel ? labelLines : labelLines.slice(1))
      .map(line => this.measureText(line, fontSize));
    const labelSize = edge.label ? {
      width: Math.max(firstLineWidth, ...remainingWidths) + 8,
      height: fontSize + (rawLabelLines.length - 1) * fontSize * 1.2 + 6,
    } : undefined;
    const { path: edgeResult, label, checkSystemShaft } = pathOverride ? { path: pathOverride, label: undefined, checkSystemShaft: undefined }
      : lanes.route(edge, this.resolveEdgePath(edge, sourceNode, targetNode, endMarkerStyle), labelSize);
    g.setAttribute('data-from', edge.from);
    g.setAttribute('data-to', edge.to);
    if (edge.geometry_version === 3) g.setAttribute('data-gitgraph-fork', '');

    // Draw the edge path (ends at arrow base, not arrow tip)
    const edgeColor = isSafeColorValue(edge.stroke_color) ? edge.stroke_color : this.theme.colors.edgeStroke;
    const pathEl = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    pathEl.setAttribute('d', edgeResult.path);
    checkSystemShaft?.(d => pathEl.setAttribute('d', d));
    pathEl.setAttribute('fill', 'none');
    pathEl.setAttribute('stroke', edgeColor);
    pathEl.setAttribute('stroke-width', edge.stroke_width || String(strokeWidth(edge)));
    pathEl.setAttribute('stroke-linejoin', 'round');
    if (edge.stroke_dasharray) pathEl.setAttribute('stroke-dasharray', edge.stroke_dasharray);

    if (edge.style === 'dotted' && !edge.stroke_dasharray) pathEl.setAttribute('stroke-dasharray', '5,5');
    if (edge.style === 'invisible') pathEl.setAttribute('stroke', 'none');
    g.appendChild(pathEl);

    // Draw the endpoint decorations. An explicit end marker replaces the
    // default arrowhead; a plain 'arrow' edge keeps the theme arrowhead.
    if (edge.end_marker) {
      for (const el of this.createMarkerElements(edge.end_marker, edgeResult, false)) {
        g.appendChild(el);
      }
    } else if (edge.style === 'arrow') {
      for (const arrowEl of this.createArrowElements(this.theme.arrowStyle, edgeResult)) {
        g.appendChild(arrowEl);
      }
    }
    if (edge.start_marker) {
      for (const el of this.createMarkerElements(edge.start_marker, edgeResult, true)) {
        g.appendChild(el);
      }
    }

    if (edge.stroke_color && isSafeColorValue(edge.stroke_color)) {
      for (const marker of Array.from(g.children).slice(1)) {
        marker.setAttribute('stroke', edgeColor);
        if (marker.getAttribute('fill') === this.theme.colors.arrowFill) marker.setAttribute('fill', edgeColor);
      }
    }

    if (edge.label && labelSize) {
      const proposed = label ?? edge.label_anchor ?? edge.label_position ?? this.computeLabelPosition(edgeResult);
      const labelBase = edge.geometry_version === 2 && (sourceNode.hidden || targetNode.hidden)
        ? this.groupEndpointCaption(proposed, labelSize, pathEl, sourceNode, targetNode, nodeMap)
        : proposed;
      const offset = edge.c4_label_offset;
      const authored = offset && Number.isFinite(offset.x) && Number.isFinite(offset.y)
        && Math.abs(offset.x) <= 1024 && Math.abs(offset.y) <= 1024;
      const labelPos = authored ? { x: labelBase.x + offset.x, y: labelBase.y + offset.y } : labelBase;
      const labelColor = isSafeColorValue(edge.c4_label_color) ? edge.c4_label_color : this.theme.colors.edgeLabel;

      const bg = document.createElementNS(SVG_NS, 'rect');
      bg.setAttribute('x', String(labelPos.x - labelSize.width / 2));
      bg.setAttribute('y', String(labelPos.y - labelSize.height / 2));
      bg.setAttribute('width', String(labelSize.width));
      bg.setAttribute('height', String(labelSize.height));
      bg.setAttribute('fill', this.theme.colors.background);
      bg.setAttribute('rx', '2');
      if (authored) {
        bg.setAttribute('data-c4-label-offset', offset.x + ',' + offset.y);
        bg.setAttribute('data-c4-label-base', labelBase.x + ',' + labelBase.y);
        if (edge.c4_slide_label) bg.setAttribute('data-c4-slide-label', '');
      }
      g.appendChild(bg);

      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      title.textContent = fontAwesomeLabel
        ? ([fontAwesomeLabel.text, ...labelLines].filter(Boolean).join('\n') || fontAwesomeLabel.name)
        : labelLines.join('\n');
      g.appendChild(title);
      if (fontAwesomeLabel) {
        this.appendFontAwesomeLabel(g, fontAwesomeLabel, labelLines, labelPos, labelColor, fontSize);
      } else {
        const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        text.setAttribute('text-anchor', 'middle');
        text.setAttribute('fill', labelColor);
        text.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(text, labelLines.join('\n'), labelPos, fontSize, 'center');
        g.appendChild(text);
      }
    }

    return g;
  }

  private groupEndpointCaption(
    original: Point,
    size: { width: number; height: number },
    shaft: SVGPathElement,
    source: LayoutNode,
    target: LayoutNode,
    nodes: ReadonlyMap<string, LayoutNode>,
  ): Point {
    const endpointFrames = [source, target].filter(node => node.hidden).map(paintedBounds);
    const covers = (p: Point, b: Bounds, gap = 0) =>
      p.x - size.width / 2 < b.x + b.width + gap && p.x + size.width / 2 > b.x - gap
      && p.y - size.height / 2 < b.y + b.height + gap && p.y + size.height / 2 > b.y - gap;
    if (!endpointFrames.some(b => covers(original, b)) || typeof shaft.getTotalLength !== 'function') return original;
    const length = shaft.getTotalLength();
    if (!Number.isFinite(length) || length < 2) return original;
    const obstacles = [...endpointFrames, ...[...nodes.values()].filter(node => !node.hidden).map(paintedBounds)];
    // Keep the caption on this relationship and outside its frame. Where
    // the route has no room, keep the original instead of hiding or guessing.
    for (const ratio of [.5, .45, .55, .35, .65, .25, .75, .2, .8]) {
      const at = shaft.getPointAtLength(length * ratio);
      if (Number.isFinite(at.x) && Number.isFinite(at.y) && obstacles.every(b => !covers(at, b, 1))) return at;
    }
    return original;
  }

  /**
   * A configured row change can put the authored caption offset on a card.
   * Keep that offset, but seek a different anchor on the same painted shaft.
   * Leave other labels and all paths untouched when there is no safe anchor.
   */
  private slideC4RowLabelBases(svg: SVGSVGElement, nodeFrames: Bounds[], titles: Bounds[]): void {
    const authored = Array.from(svg.querySelectorAll<SVGRectElement>('rect[data-c4-label-offset]'));
    if (!authored.length || authored.length > 64 || nodeFrames.length > 128) return;
    const groups = Array.from(svg.querySelectorAll<SVGGElement>('g.edge'));
    if (groups.length > 64) return;
    const boxOf = (el: Element): Bounds => ({
      x: Number(el.getAttribute('x')), y: Number(el.getAttribute('y')),
      width: Number(el.getAttribute('width')), height: Number(el.getAttribute('height')),
    });
    const hit = (a: Bounds, b: Bounds, p = 0) =>
      a.x < b.x + b.width + p && a.x + a.width + p > b.x
      && a.y < b.y + b.height + p && a.y + a.height + p > b.y;
    // Keep authored offsets exact. Prefer moving the later label's base;
    // when its route has no safe anchor, try the other label on its own route.
    const later = new Set<SVGRectElement>();
    const earlier = new Set<SVGRectElement>();
    for (const [i, el] of authored.entries()) {
      const box = boxOf(el);
      for (const other of authored.slice(0, i)) {
        if (hit(box, boxOf(other), -2)) { later.add(el); earlier.add(other); }
      }
    }
    const movable = [...new Set([...authored.filter(el => el.hasAttribute('data-c4-slide-label')), ...later, ...earlier])];
    if (!movable.length) return;
    const collisions = (el: SVGRectElement, original: Bounds) =>
      authored.some(other => el !== other && hit(original, boxOf(other), -2));
    const traces: Array<{ group: SVGGElement; path: SVGPathElement; length: number; marks: Bounds[] }> = [];
    const knownLabels = groups.flatMap(g => Array.from(g.querySelectorAll<SVGRectElement>(':scope > rect')));
    for (const group of groups) {
      const path = group.querySelector<SVGPathElement>(':scope > path');
      if (!path || typeof path.getTotalLength !== 'function') return;
      const length = path.getTotalLength();
      if (!Number.isFinite(length) || length < 1) return;
      const marks = Array.from(group.querySelectorAll(':scope > polygon, :scope > polyline')).flatMap(p => {
        const coords = this.parsePoints(p.getAttribute('points') ?? '');
        if (coords.length < 2) return [];
        const x = coords.map(p => p.x), y = coords.map(p => p.y);
        const left = Math.min(...x), top = Math.min(...y);
        return [{ x: left, y: top, width: Math.max(...x) - left, height: Math.max(...y) - top }];
      });
      traces.push({ group, path, length, marks });
    }
    const shaftSamples = (t: typeof traces[number]) => {
      const count = Math.max(2, Math.min(256, Math.ceil(t.length / 4)));
      return Array.from({ length: count + 1 }, (_, i) => {
        const p = t.path.getPointAtLength(t.length * i / count);
        return { x: p.x - 2, y: p.y - 2, width: 4, height: 4 };
      });
    };
    let sampled: Bounds[][] | undefined;
    for (const el of movable) {
      const original = boxOf(el);
      if (!collisions(el, original)
        && !(el.hasAttribute('data-c4-slide-label') && nodeFrames.some(n => hit(original, n)))) continue;
      const active = traces.find(t => t.group === el.parentNode);
      const text = active?.group.querySelector<SVGTextElement>(':scope > text');
      if (!active || !text || typeof active.path.getPointAtLength !== 'function') continue;
      const [dx, dy] = (el.getAttribute('data-c4-label-offset') ?? '').split(',').map(Number);
      const [bx, by] = (el.getAttribute('data-c4-label-base') ?? '').split(',').map(Number);
      if (![dx, dy, bx, by].every(Number.isFinite)) continue;
      const others = [...nodeFrames, ...titles, ...traces.flatMap(t => t.marks),
        ...knownLabels.filter(l => l !== el).map(boxOf)];
      sampled ??= traces.map(shaftSamples);
      const count = Math.max(12, Math.min(160, Math.ceil(active.length / 6)));
      const spots = Array.from({ length: count - 1 }, (_, i) => {
        const point = active.path.getPointAtLength(active.length * (i + 1) / count);
        return { point, cost: Math.hypot(point.x - bx!, point.y - by!) };
      }).filter(s => s.cost <= 140).sort((a, b) => a.cost - b.cost);
      for (const { point } of spots) {
        const candidate = { ...original, x: point.x + dx! - original.width / 2, y: point.y + dy! - original.height / 2 };
        if (others.some(b => hit(candidate, b, 4))
          || sampled.some((points, i) => traces[i] !== active && points.some(p => hit(candidate, p)))) continue;
        const shift = { x: candidate.x - original.x, y: candidate.y - original.y };
        for (const part of [text, ...Array.from(text.querySelectorAll<SVGTSpanElement>('tspan'))]) {
          for (const axis of ['x', 'y'] as const) {
            const v = part.getAttribute(axis);
            if (v !== null && Number.isFinite(Number(v))) part.setAttribute(axis, String(Number(v) + shift[axis]));
          }
        }
        el.setAttribute('x', String(candidate.x));
        el.setAttribute('y', String(candidate.y));
        el.setAttribute('data-c4-label-base', point.x + ',' + point.y);
        el.setAttribute('data-c4-label-reflowed', '');
        break;
      }
    }
    for (const el of movable) el.removeAttribute('data-c4-slide-label');
  }

  private fitC4OffsetLabels(svg: SVGSVGElement, nodeFrames: Bounds[]): void {
    const labels = Array.from(svg.querySelectorAll('rect[data-c4-label-offset]'));
    if (!labels.length) return;
    const d = (svg.getAttribute('viewBox') ?? '').split(/\s+/).map(Number);
    const [x, y, w, h] = d;
    if (d.length !== 4 || d.some(v => !Number.isFinite(v))) return;
    let left = x!, top = y!, right = x! + w!, bottom = y! + h!;
    let collisions = 0;
    for (const el of labels) {
      const a = Number(el.getAttribute('x')), b = Number(el.getAttribute('y'));
      const width = Number(el.getAttribute('width')), height = Number(el.getAttribute('height'));
      if (![a, b, width, height].every(Number.isFinite)) continue;
      if (nodeFrames.some(n => a < n.x + n.width && a + width > n.x && b < n.y + n.height && b + height > n.y)) collisions++;
      left = Math.min(left, a - 8); top = Math.min(top, b - 8);
      right = Math.max(right, a + width + 8); bottom = Math.max(bottom, b + height + 8);
    }
    if (collisions) svg.setAttribute('data-c4-style-overlap', String(collisions));
    if (left === x && top === y && right === x! + w! && bottom === y! + h!) return;
    svg.setAttribute('viewBox', [left, top, right - left, bottom - top].join(' '));
    svg.setAttribute('width', String(right - left));
    svg.setAttribute('height', String(bottom - top));
  }

  private resolveEdgePath(
    edge: LayoutEdge,
    sourceNode: LayoutNode,
    targetNode: LayoutNode,
    markerStyle: ArrowStyle | null = null,
  ): EdgePathResult {
    const explicit = this.computeExplicitEdgePath(edge, sourceNode, targetNode);
    if (explicit) return explicit;

    const arrowStyle = markerStyle ?? (this.edgeHasArrow(edge) ? this.theme.arrowStyle : null);
    return computeEdgePath(
      edge.waypoints,
      sourceNode.bounds,
      targetNode.bounds,
      this.theme.curveStyle,
      this.theme.edgeGap,
      this.theme.arrowSize,
      sourceNode.shape,
      targetNode.shape,
      arrowStyle,
      strokeWidth(edge),
    );
  }

  private computeExplicitEdgePath(
    edge: LayoutEdge,
    sourceNode: LayoutNode,
    targetNode: LayoutNode,
  ): EdgePathResult | undefined {
    if (
      (edge.geometry_version !== 1 && edge.geometry_version !== 2 && edge.geometry_version !== 3) ||
      !edge.source_boundary ||
      !edge.target_boundary ||
      !edge.path_end ||
      edge.final_tangent_angle === undefined ||
      !Number.isFinite(edge.final_tangent_angle)
    ) {
      return undefined;
    }

    const directFlowEdge = edge.geometry_version === 2 && edge.waypoints.length === 2 && this.theme.curveStyle !== 'straight';
    const bar = sourceNode.shape === 'FlowForkJoin' ? sourceNode
      : targetNode.shape === 'FlowForkJoin' ? targetNode : undefined;
    const mainAxis = bar && bar.bounds.width < bar.bounds.height ? 'x' : 'y';
    const rankDelta = targetNode.center[mainAxis] - sourceNode.center[mainAxis];
    const betweenRanks = edge.geometry_version === 2 && edge.waypoints.length === 2 && bar
      && Math.abs(rankDelta) > bar.bounds[mainAxis === 'x' ? 'width' : 'height'];
    const barAngle = mainAxis === 'x' ? (rankDelta >= 0 ? 0 : Math.PI) : Math.sign(rankDelta) * Math.PI / 2;
    let arrowAngle = betweenRanks ? barAngle : directFlowEdge || this.theme.curveStyle === 'step'
      ? terminalAngleAtTargetBoundary(edge.target_boundary, targetNode.bounds, edge.final_tangent_angle)
      : edge.final_tangent_angle;
    let sourceBoundary = directFlowEdge || betweenRanks
      ? flowOutlinePort(sourceNode.bounds, sourceNode.shape, flowAxisBoundary(paintedBounds(sourceNode), arrowAngle, 'source'))
      : edge.source_boundary;
    let targetBoundary = directFlowEdge || betweenRanks
      ? flowOutlinePort(targetNode.bounds, targetNode.shape, flowAxisBoundary(paintedBounds(targetNode), arrowAngle, 'target'))
      : edge.target_boundary;
    // Use a fork bar's facing long edge. Distinct destinations may leave
    // at different slots; incoming relationships may share a valid port.
    if (betweenRanks && bar === sourceNode) {
      const across = mainAxis === 'x' ? 'y' : 'x';
      const span = mainAxis === 'x' ? 'height' : 'width';
      const lo = bar.bounds[across] + 6;
      const hi = bar.bounds[across] + bar.bounds[span] - 6;
      sourceBoundary[across] = Math.max(lo,Math.min(hi,targetNode.center[across]));
    }
    if (betweenRanks && !directFlowEdge) {
      arrowAngle = Math.atan2(targetBoundary.y - sourceBoundary.y, targetBoundary.x - sourceBoundary.x);
    }
    // A direct edge leaves its source along the arrow's axis; any other
    // leaves towards the next waypoint. A start marker is oriented by it.
    const next = edge.waypoints[1] ?? targetBoundary;
    const startAngle = directFlowEdge
      ? arrowAngle
      : Math.atan2(next.y - sourceBoundary.y, next.x - sourceBoundary.x);
    if (edge.source_group) sourceBoundary = groupBorderExit(sourceNode, sourceBoundary);
    if (edge.target_group) targetBoundary = groupBorderExit(targetNode, targetBoundary);
    const ends = endpoints(edge, this.theme, sourceBoundary, targetBoundary, startAngle, arrowAngle);
    return {
      ...ends,
      path: this.buildExplicitPath(edge, ends.shaftStart, ends.pathEnd, arrowAngle, directFlowEdge,
        directFlowEdge && (sourceNode.hidden === true || targetNode.hidden === true)),
    };
  }

  private buildExplicitPath(
    edge: LayoutEdge,
    sourceBoundary: Point,
    pathEnd: Point,
    arrowAngle: number,
    directFlowEdge: boolean,
    frameEndpoint: boolean,
  ): string {
    const points = [
      sourceBoundary,
      ...edge.waypoints.slice(1, -1),
      pathEnd,
    ];
    const flowAxisElbow = directFlowEdge && this.theme.curveStyle === 'step'
      ? {
        x: (edge.waypoints[0]!.x + edge.waypoints[1]!.x) / 2,
        y: (edge.waypoints[0]!.y + edge.waypoints[1]!.y) / 2,
      }
      : undefined;

    if (frameEndpoint && flowAxisElbow) {
      const axis = Math.abs(Math.sin(arrowAngle)) >= Math.abs(Math.cos(arrowAngle)) ? 'y' : 'x';
      const low = Math.min(sourceBoundary[axis], pathEnd[axis]);
      const high = Math.max(sourceBoundary[axis], pathEnd[axis]);
      // A container can be wider than half its center-to-center span.
      // The elbow must still start out of the actual painted face.
      if (flowAxisElbow[axis] <= low + 1 || flowAxisElbow[axis] >= high - 1) flowAxisElbow[axis] = (low + high) / 2;
    }

    if (edge.geometry_version === 3) {
      return this.theme.curveStyle === 'bezier' ? this.buildGitGraphForkPath(points) : this.buildStraightPath(points);
    }

    if (this.theme.curveStyle === 'step') {
      return this.buildStepPath(points, arrowAngle, flowAxisElbow);
    }

    if (this.theme.curveStyle === 'bezier') {
      return directFlowEdge
        ? this.buildFlowAxisBezierPath(points[0]!, points.at(-1)!, arrowAngle, frameEndpoint)
        : this.buildExplicitBezierPath(points, edge.final_tangent_angle);
    }

    return this.buildStraightPath(points);
  }

  private buildGitGraphForkPath(points: Point[]): string {
    const commands = [`M ${points[0].x} ${points[0].y}`];
    // Rounding is bounded to 12 units and stays in the local corner's hull.
    // Preserve the first radial tangent and the last time-axis approach.
    for (let i = 1; i < points.length - 1; i++) {
      const prev = points[i - 1]!, tip = points[i]!, next = points[i + 1]!;
      const a = Math.hypot(prev.x-tip.x, prev.y-tip.y), b = Math.hypot(next.x-tip.x, next.y-tip.y);
      const inset = Math.min(12, a/3, b/3);
      if (inset < .05) {
        commands.push(`L ${tip.x} ${tip.y}`);
        continue;
      }
      const before = { x: tip.x+(prev.x-tip.x)*inset/a, y: tip.y+(prev.y-tip.y)*inset/a };
      const after = { x: tip.x+(next.x-tip.x)*inset/b, y: tip.y+(next.y-tip.y)*inset/b };
      commands.push(`L ${before.x} ${before.y} Q ${tip.x} ${tip.y} ${after.x} ${after.y}`);
    }
    const end = points.at(-1)!;
    return [...commands, `L ${end.x} ${end.y}`].join(' ');
  }

  private buildStraightPath(points: Point[]): string {
    const [start, ...rest] = points;
    return [
      `M ${start.x} ${start.y}`,
      ...rest.map(point => `L ${point.x} ${point.y}`),
    ].join(' ');
  }

  private buildStepPath(points: Point[], finalAngle?: number, flowAxisElbow?: Point): string {
    const [start, ...rest] = points;

    if (flowAxisElbow && rest.length === 1 && finalAngle !== undefined) {
      const end = rest[0]!;
      const terminalVertical = Math.abs(Math.sin(finalAngle)) >= Math.abs(Math.cos(finalAngle));
      if (terminalVertical) {
        if (sameCoordinate(start.x, end.x)) return `M ${start.x} ${start.y} V ${end.y}`;
        return `M ${start.x} ${start.y} V ${flowAxisElbow.y} H ${end.x} V ${end.y}`;
      }
      if (sameCoordinate(start.y, end.y)) return `M ${start.x} ${start.y} H ${end.x}`;
      return `M ${start.x} ${start.y} H ${flowAxisElbow.x} V ${end.y} H ${end.x}`;
    }

    const parts = [`M ${start.x} ${start.y}`];
    let previous = start;

    for (const [index, point] of rest.entries()) {
      const isFinal = index === rest.length - 1;
      const terminalVertical = finalAngle !== undefined && Math.abs(Math.sin(finalAngle)) >= Math.abs(Math.cos(finalAngle));
      if (isFinal && terminalVertical) {
        if (sameCoordinate(previous.x, point.x)) parts.push(`V ${point.y}`);
        else {
          parts.push(`H ${point.x}`);
          parts.push(`V ${point.y}`);
        }
      } else if (isFinal && finalAngle !== undefined) {
        if (sameCoordinate(previous.y, point.y)) parts.push(`H ${point.x}`);
        else {
          parts.push(`V ${point.y}`);
          parts.push(`H ${point.x}`);
        }
      } else if (sameCoordinate(previous.y, point.y)) {
        parts.push(`H ${point.x}`);
      } else if (sameCoordinate(previous.x, point.x)) {
        parts.push(`V ${point.y}`);
      } else {
        parts.push(`H ${(previous.x + point.x) / 2}`);
        parts.push(`V ${point.y}`);
        parts.push(`H ${point.x}`);
      }
      previous = point;
    }

    return parts.join(' ');
  }

  private buildSimpleBezierPath(start: Point, end: Point): string {
    const dx = end.x - start.x;
    const dy = end.y - start.y;
    const dist = Math.sqrt(dx * dx + dy * dy);
    const tension = Math.min(dist * 0.4, 50);
    const isVertical = Math.abs(dy) >= Math.abs(dx);

    if (isVertical) {
      const sign = dy >= 0 ? 1 : -1;
      return `M ${start.x} ${start.y} C ${start.x} ${start.y + tension * sign} ${end.x} ${end.y - tension * sign} ${end.x} ${end.y}`;
    }

    const sign = dx >= 0 ? 1 : -1;
    return `M ${start.x} ${start.y} C ${start.x + tension * sign} ${start.y} ${end.x - tension * sign} ${end.y} ${end.x} ${end.y}`;
  }

  private buildFlowAxisBezierPath(start: Point, end: Point, angle: number, frameEndpoint = false): string {
    const vertical = Math.abs(Math.sin(angle)) >= Math.abs(Math.cos(angle));
    const forward = vertical ? Math.sign(Math.sin(angle)) || 1 : Math.sign(Math.cos(angle)) || 1;
    const distance = vertical ? Math.abs(end.y - start.y) : Math.abs(end.x - start.x);
    const routeDistance = Math.hypot(end.x - start.x, end.y - start.y);
    const limit = frameEndpoint ? distance / 2 : 48;
    const control = Math.min(Math.max(distance * .45, 16), 48, limit);
    const terminalControlDistance = Math.min(Math.max(routeDistance * .25, 32), 48, limit);
    const firstControl = vertical
      ? { x: start.x, y: start.y + forward * control }
      : { x: start.x + forward * control, y: start.y };
    const terminalControl = vertical
      ? { x: end.x, y: end.y - forward * terminalControlDistance }
      : { x: end.x - forward * terminalControlDistance, y: end.y };

    return `M ${start.x} ${start.y} C ${firstControl.x} ${firstControl.y} ${terminalControl.x} ${terminalControl.y} ${end.x} ${end.y}`;
  }

  private buildExplicitBezierPath(points: Point[], finalAngle?: number): string {
    if (points.length === 2) return this.buildSimpleBezierPath(points[0], points[1]);
    const end = points.at(-1)!;
    const beforeEnd = points.at(-2)!;
    const prefix = points.slice(0, -2);
    const commands = [`M ${points[0].x} ${points[0].y}`, ...prefix.slice(1).map(point => `L ${point.x} ${point.y}`)];
    const curveStart = prefix.at(-1)!;
    const routeDx = beforeEnd.x - curveStart.x;
    const routeDy = beforeEnd.y - curveStart.y;
    const routeDistance = Math.hypot(routeDx, routeDy);
    const targetDistance = Math.hypot(end.x - beforeEnd.x, end.y - beforeEnd.y);
    const routeControl = Math.min(Math.max(routeDistance * .45, 16), 48);
    // Keep the terminal handle long enough that the final visible segment has
    // the layout-owned entry direction, even after marker shortening.
    const targetControl = Math.min(Math.max(targetDistance * .45, 32), 48);
    const angle = finalAngle ?? Math.atan2(end.y - beforeEnd.y, end.x - beforeEnd.x);
    const routeAngle = routeDistance > 0
      ? Math.atan2(routeDy, routeDx)
      : angle;
    const cp1 = {
      x: curveStart.x + Math.cos(routeAngle) * routeControl,
      y: curveStart.y + Math.sin(routeAngle) * routeControl,
    };
    const cp2 = {
      x: end.x - Math.cos(angle) * targetControl,
      y: end.y - Math.sin(angle) * targetControl,
    };

    // The final cubic starts at the current SVG pen position, not at the
    // previous route waypoint. Its controls therefore preserve the route's
    // outgoing direction and the layout-supplied target tangent without a
    // reverse hook immediately before the marker.
    commands.push(`C ${cp1.x} ${cp1.y} ${cp2.x} ${cp2.y} ${end.x} ${end.y}`);
    return commands.join(' ');
  }

  private createArrowElements(style: ArrowStyle, edgeResult: EdgePathResult): SVGElement[] {
    switch (style) {
      case 'open': {
        const arrowPoints = this.computeArrowPoints(style, edgeResult);
        const polyline = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
        polyline.setAttribute('points', arrowPoints);
        polyline.setAttribute('fill', 'none');
        polyline.setAttribute('stroke', this.theme.colors.edgeStroke);
        polyline.setAttribute('stroke-width', '1.5');
        return [polyline];
      }
      case 'circle': {
        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        const center = edgeResult.arrowAnchor ?? edgeResult.arrowTip;
        circle.setAttribute('cx', String(center.x));
        circle.setAttribute('cy', String(center.y));
        circle.setAttribute('r', String(this.theme.arrowSize / 2));
        circle.setAttribute('fill', this.theme.colors.arrowFill);
        circle.setAttribute('stroke', this.theme.colors.edgeStroke);
        circle.setAttribute('stroke-width', '1');
        return [circle];
      }
      case 'cross': {
        const center = edgeResult.arrowAnchor ?? edgeResult.arrowTip;
        const half = this.theme.arrowSize / 2;
        const diagonalA = edgeResult.arrowAngle + Math.PI / 4;
        const diagonalB = edgeResult.arrowAngle - Math.PI / 4;
        const endpoints = (angle: number): [Point, Point] => [
          { x: center.x - Math.cos(angle) * half, y: center.y - Math.sin(angle) * half },
          { x: center.x + Math.cos(angle) * half, y: center.y + Math.sin(angle) * half },
        ];
        const [a1, a2] = endpoints(diagonalA);
        const [b1, b2] = endpoints(diagonalB);
        const crossA = this.createArrowLine(a1, a2);
        const crossB = this.createArrowLine(b1, b2);
        return [crossA, crossB];
      }
      case 'filled':
      case 'triangle':
      default: {
        const arrowPoints = this.computeArrowPoints(style, edgeResult);
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        polygon.setAttribute('points', arrowPoints);
        polygon.setAttribute('fill', this.theme.colors.arrowFill);
        polygon.setAttribute('stroke', this.theme.colors.edgeStroke);
        polygon.setAttribute('stroke-width', '1');
        return [polygon];
      }
    }
  }

  private edgeHasArrow(edge: LayoutEdge): boolean {
    return edge.style === 'arrow';
  }

  /**
   * Draw an edge endpoint decoration: filled/hollow arrowheads, circles,
   * crosses, and diamonds, at either end of the path.
   */
  private createMarkerElements(marker: string, edgeResult: EdgePathResult, atStart: boolean): SVGElement[] {
    const baseAngle = (atStart ? edgeResult.startAngle : edgeResult.arrowAngle) ?? 0;
    const angle = atStart ? baseAngle + Math.PI : baseAngle;
    const anchor = atStart
      ? edgeResult.pathStart ?? edgeResult.arrowTip
      : edgeResult.arrowAnchor ?? edgeResult.arrowTip;
    const size = this.theme.arrowSize;
    const half = size / 2;
    const elements: SVGElement[] = [];

    const line = (from: Point, to: Point): SVGLineElement => {
      const el = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      el.setAttribute('x1', String(from.x));
      el.setAttribute('y1', String(from.y));
      el.setAttribute('x2', String(to.x));
      el.setAttribute('y2', String(to.y));
      el.setAttribute('stroke', this.theme.colors.edgeStroke);
      el.setAttribute('stroke-width', '1.5');
      return el;
    };

    switch (marker) {
      case 'arrow':
      case 'triangle': {
        const spread = Math.PI / 6;
        const tip = { x: anchor.x + Math.cos(angle) * half, y: anchor.y + Math.sin(angle) * half };
        const base1 = {
          x: anchor.x + Math.cos(angle + Math.PI - spread) * half,
          y: anchor.y + Math.sin(angle + Math.PI - spread) * half,
        };
        const base2 = {
          x: anchor.x + Math.cos(angle + Math.PI + spread) * half,
          y: anchor.y + Math.sin(angle + Math.PI + spread) * half,
        };
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        polygon.setAttribute('points', `${tip.x},${tip.y} ${base1.x},${base1.y} ${base2.x},${base2.y}`);
        polygon.setAttribute('fill', marker === 'arrow' ? this.theme.colors.arrowFill : this.theme.colors.background);
        polygon.setAttribute('stroke', this.theme.colors.edgeStroke);
        polygon.setAttribute('stroke-width', '1');
        elements.push(polygon);
        break;
      }
      case 'circle': {
        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        circle.setAttribute('cx', String(anchor.x));
        circle.setAttribute('cy', String(anchor.y));
        circle.setAttribute('r', String(half));
        circle.setAttribute('fill', this.theme.colors.background);
        circle.setAttribute('stroke', this.theme.colors.edgeStroke);
        circle.setAttribute('stroke-width', '1.5');
        elements.push(circle);
        break;
      }
      case 'cross': {
        for (const diagonal of [Math.PI / 4, -Math.PI / 4]) {
          const a = angle + diagonal;
          elements.push(line(
            { x: anchor.x - Math.cos(a) * half, y: anchor.y - Math.sin(a) * half },
            { x: anchor.x + Math.cos(a) * half, y: anchor.y + Math.sin(a) * half },
          ));
        }
        break;
      }
      case 'requirement_contains':
      case 'requirement_arrow':
      case 'usecase_open': {
        const group = document.createElementNS(SVG_NS, 'g');
        if (marker === 'usecase_open') group.setAttribute('data-usecase-dependency-arrow', '');
        else {
          group.setAttribute('data-requirement-marker', marker);
          group.setAttribute('data-requirement-end', atStart ? 'source' : 'target');
        }
        const along = (depth: number, lateral: number): Point => ({
          x: anchor.x + Math.cos(angle) * depth - Math.sin(angle) * lateral,
          y: anchor.y + Math.sin(angle) * depth + Math.cos(angle) * lateral,
        });
        if (marker === 'requirement_contains') {
          const r = Math.min(half, 5);
          const circle = document.createElementNS(SVG_NS, 'circle');
          const center = along(-r, 0);
          circle.setAttribute('cx', String(center.x));
          circle.setAttribute('cy', String(center.y));
          circle.setAttribute('r', String(r));
          circle.setAttribute('fill', this.theme.colors.background);
          circle.setAttribute('stroke', this.theme.colors.edgeStroke);
          circle.setAttribute('stroke-width', '1.5');
          group.append(circle, line(along(-r * 2, 0), along(0, 0)), line(along(-r, -r), along(-r, r)));
        } else {
          const tip = edgeResult.arrowTip;
          const base = (lateral: number): Point => ({
            x: tip.x - Math.cos(angle) * size - Math.sin(angle) * lateral,
            y: tip.y - Math.sin(angle) * size + Math.cos(angle) * lateral,
          });
          group.append(line(base(-half), tip), line(base(half), tip));
        }
        elements.push(group);
        break;
      }
      case 'crow_zero_one':
      case 'crow_one':
      case 'crow_many':
      case 'crow_one_or_more': {
        const cardinality = {
          crow_zero_one: '0..1', crow_one: '1', crow_many: '0..*', crow_one_or_more: '1..*',
        }[marker];
        const group = document.createElementNS(SVG_NS, 'g');
        group.setAttribute('data-er-end', atStart ? 'source' : 'target');
        group.setAttribute('data-er-cardinality', cardinality);
        group.setAttribute('data-center-x', String(anchor.x));
        group.setAttribute('data-center-y', String(anchor.y));
        group.setAttribute('stroke', this.theme.colors.edgeStroke);
        group.setAttribute('stroke-width', '1.5');

        // At each entity, the outer glyph is the maximum and the inner glyph the minimum.
        const ux = -Math.cos(angle);
        const uy = -Math.sin(angle);
        const at = (depth: number, lateral = 0): Point => ({
          x: anchor.x + size * (depth * ux - lateral * uy),
          y: anchor.y + size * (depth * uy + lateral * ux),
        });
        const segment = (from: Point, to: Point) => {
          const el = line(from, to);
          el.removeAttribute('stroke');
          el.removeAttribute('stroke-width');
          return el;
        };
        const bar = (depth: number) => {
          const el = segment(at(depth, -.43), at(depth, .43));
          el.setAttribute('data-er-symbol', 'bar');
          return el;
        };
        const many = marker === 'crow_many' || marker === 'crow_one_or_more';
        if (many) {
          const fork = document.createElementNS(SVG_NS, 'g');
          fork.setAttribute('data-er-symbol', 'fork');
          for (const lateral of [-.43, 0, .43]) fork.appendChild(segment(at(.68), at(.12, lateral)));
          group.appendChild(fork);
        } else {
          group.appendChild(bar(.24));
        }
        if (marker === 'crow_zero_one' || marker === 'crow_many') {
          const center = at(1.1);
          const circle = document.createElementNS(SVG_NS, 'circle');
          circle.setAttribute('data-er-symbol', 'circle');
          circle.setAttribute('cx', String(center.x));
          circle.setAttribute('cy', String(center.y));
          circle.setAttribute('r', String(size * .25));
          circle.setAttribute('fill', this.theme.colors.background);
          group.appendChild(circle);
        } else {
          group.appendChild(bar(1.1));
        }
        elements.push(group);
        break;
      }
      case 'diamond': {
        const quarter = half / 2;
        const tip = { x: anchor.x + Math.cos(angle) * half, y: anchor.y + Math.sin(angle) * half };
        const back = { x: anchor.x - Math.cos(angle) * half, y: anchor.y - Math.sin(angle) * half };
        const side1 = { x: anchor.x + Math.cos(angle + Math.PI / 2) * quarter, y: anchor.y + Math.sin(angle + Math.PI / 2) * quarter };
        const side2 = { x: anchor.x + Math.cos(angle - Math.PI / 2) * quarter, y: anchor.y + Math.sin(angle - Math.PI / 2) * quarter };
        const polygon = document.createElementNS('http://www.w3.org/2000/svg', 'polygon');
        polygon.setAttribute('points', [tip, side1, back, side2].map(p => `${p.x},${p.y}`).join(' '));
        polygon.setAttribute('fill', this.theme.colors.background);
        polygon.setAttribute('stroke', this.theme.colors.edgeStroke);
        polygon.setAttribute('stroke-width', '1');
        elements.push(polygon);
        break;
      }
      default:
        break;
    }
    return elements;
  }

  private computeArrowPoints(style: ArrowStyle, edgeResult: EdgePathResult): string {
    return computeArrowPoints(
      edgeResult.arrowTip,
      edgeResult.arrowAngle,
      this.theme.arrowSize,
      style,
    );
  }

  private createArrowLine(from: Point, to: Point): SVGLineElement {
    const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
    line.classList.add('arrow-cross');
    line.setAttribute('x1', String(from.x));
    line.setAttribute('y1', String(from.y));
    line.setAttribute('x2', String(to.x));
    line.setAttribute('y2', String(to.y));
    line.setAttribute('stroke', this.theme.colors.edgeStroke);
    line.setAttribute('stroke-width', '1.5');
    line.setAttribute('stroke-linecap', 'round');
    return line;
  }

  private parsePoints(points: string): Point[] {
    return points.split(' ').map(point => {
      const [x, y] = point.split(',').map(Number);
      return { x, y };
    }).filter(point => Number.isFinite(point.x) && Number.isFinite(point.y));
  }

  /**
   * Paint a sanitized label on an SVG `text` element.
   *
   * `anchor` is the label's own anchor: one line sits on it, and explicit
   * line breaks stack as tspans centered on it. `fontSize` is explicit so the
   * painter never reads presentation attributes it did not set. `vertical`
   * keeps the historical baseline anchoring for chart labels or vertically
   * centers a single line on the anchor where the old helper relied on
   * `dominant-baseline: central`.
   */
  private paintLabelLines(
    text: SVGTextElement,
    label: string,
    anchor: Point,
    fontSize: number,
    vertical: 'baseline' | 'center' = 'baseline',
  ): void {
    text.setAttribute('x', String(anchor.x));
    text.setAttribute('y', String(anchor.y));
    text.setAttribute('font-size', String(fontSize));
    const lines = label.split('\n');
    if (vertical === 'center') text.setAttribute('dominant-baseline', 'central');
    if (lines.length <= 1) {
      text.textContent = lines[0] ?? '';
      return;
    }
    // tspans carry absolute y, so a parent-level dy would shift only the first
    // line; drop it and center the stack on the anchor instead.
    text.removeAttribute('dy');
    const step = fontSize * 1.2;
    const firstY = anchor.y - ((lines.length - 1) * step) / 2;
    for (const [index, line] of lines.entries()) {
      const tspan = document.createElementNS('http://www.w3.org/2000/svg', 'tspan');
      tspan.setAttribute('x', String(anchor.x));
      tspan.setAttribute('y', String(firstY + index * step));
      tspan.textContent = line;
      text.appendChild(tspan);
    }
  }

  private computeLabelPosition(edgeResult: EdgePathResult): Point {
    const pathStart = this.parsePathStart(edgeResult.path);
    if (pathStart && edgeResult.pathEnd) {
      return {
        x: (pathStart.x + edgeResult.pathEnd.x) / 2,
        y: (pathStart.y + edgeResult.pathEnd.y) / 2,
      };
    }
    return edgeResult.pathEnd ?? edgeResult.arrowTip;
  }

  private parsePathStart(path: string): Point | undefined {
    const match = /^M\s+(-?\d+(?:\.\d+)?)\s+(-?\d+(?:\.\d+)?)/.exec(path.trim());
    if (!match) return undefined;
    return {
      x: Number(match[1]),
      y: Number(match[2]),
    };
  }

  private measureText(text: string, fontSize: number, weight?: number): number {
    const fallbackWidth = text.length * fontSize * 0.6;

    try {
      const canvas = SVGRenderer.getCanvas();
      if (!canvas) return fallbackWidth;
      const ctx = canvas.getContext('2d');
      if (!ctx) return fallbackWidth;
      ctx.font = `${weight ? weight + ' ' : ''}${fontSize}px ${this.theme.fontFamily}`;
      return ctx.measureText(text).width;
    } catch {
      return fallbackWidth;
    }
  }

  private static _canvas: HTMLCanvasElement | null = null;

  private static getCanvas(): HTMLCanvasElement | null {
    if (typeof document === 'undefined') return null;
    SVGRenderer._canvas ??= document.createElement('canvas');
    return SVGRenderer._canvas;
  }
}
