import { shortBlockPaths } from './block';
import type { Bounds, LayoutResult, LayoutNode, LayoutEdge, LayoutIcon, Point, BlockLayout } from '../types/layout';
import type { ArrowStyle, RenderTheme } from '../types/theme';
import { EdgeLanes, endpoints, paintedBounds, strokeWidth } from './lanes';
import { DEFAULT_THEME } from '../types/theme';
import {
  computeEdgePath,
  computeArrowPoints,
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

/** Gap between a container's title icon and the title text. */
const SUBGRAPH_TITLE_ICON_GAP = 6;
/** Font size of the text painted inside a text icon tile. */
const ICON_TEXT_FONT_SIZE = 12;

function sameColor(a: string, b: string): boolean {
  return a.trim().toLowerCase() === b.trim().toLowerCase();
}

/**
 * Black or white, whichever reads on `color`. Used only when a theme gives a
 * tile and its drawing the same color, so the glyph stays visible whatever
 * the theme's text color happens to be.
 */
function contrastInk(color: string): string {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
  if (!match) return '#ffffff';
  const hex = match[1]!;
  const channels = (hex.length === 3
    ? [hex[0]! + hex[0]!, hex[1]! + hex[1]!, hex[2]! + hex[2]!]
    : [hex.slice(0, 2), hex.slice(2, 4), hex.slice(4, 6)])
    .map(channel => parseInt(channel, 16) / 255);
  const linear = channels.map(channel => (channel! <= 0.03928 ? channel! / 12.92 : ((channel! + 0.055) / 1.055) ** 2.4));
  const luminance = 0.2126 * linear[0]! + 0.7152 * linear[1]! + 0.0722 * linear[2]!;
  return luminance > 0.5 ? '#000000' : '#ffffff';
}

function sameCoordinate(a: number, b: number): boolean {
  return Math.abs(a - b) < 1e-6;
}

function markerToArrowStyle(marker: string): ArrowStyle {
  switch (marker) {
    case 'arrow': return 'filled';
    case 'triangle': return 'triangle';
    case 'circle': return 'circle';
    case 'cross': return 'cross';
    default: return 'circle';
  }
}

/** True for crow's-foot glyphs whose prongs extend past the anchor. */
function isCrowMarker(marker: string): boolean {
  return marker.startsWith('crow_');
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
    // (gantt sets it today; its layout reserves the title band). The pie
    // renderer draws its own title inside renderPie.
    if (!layout.pie_slices?.length && layout.pie_title) {
      const chartTitle = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      chartTitle.classList.add('chart-title');
      chartTitle.setAttribute('text-anchor', 'middle');
      chartTitle.setAttribute('fill', this.theme.colors.nodeText);
      chartTitle.setAttribute('font-family', this.theme.fontFamily);
      chartTitle.setAttribute('font-weight', '700');
      this.paintLabelLines(chartTitle, layout.pie_title, { x: layout.dimensions.width / 2, y: 26 }, this.theme.fontSize + 2);
      svg.appendChild(chartTitle);
    }

    // Draw subgraph container boxes beneath edges and nodes.
    for (const box of layout.subgraph_boxes ?? []) {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('subgraph-box');
      rect.setAttribute('x', String(box.bounds.x));
      rect.setAttribute('y', String(box.bounds.y));
      rect.setAttribute('width', String(box.bounds.width));
      rect.setAttribute('height', String(box.bounds.height));
      rect.setAttribute('rx', '8');
      rect.setAttribute('fill', this.theme.colors.nodeFill);
      rect.setAttribute('fill-opacity', '0.15');
      rect.setAttribute('stroke', this.theme.colors.edgeStroke);
      rect.setAttribute('stroke-dasharray', '6,4');
      rect.setAttribute('stroke-width', '1.5');
      svg.appendChild(rect);
      if (box.icon) svg.appendChild(this.createIconTile(box.icon));
      if (box.label) {
        const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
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
      }
    }

    // Build node index for bounds lookup
    const nodeMap = new Map<string, LayoutNode>();
    for (const node of layout.nodes) {
      nodeMap.set(node.id, node);
    }

    // Only reserve the title: members must connect through the border.
    const titles = (layout.subgraph_boxes ?? []).filter(b => b.label).map(b => ({
      x: b.bounds.x + 10, y: b.bounds.y + 4,
      width: this.measureText(b.label, this.theme.fontSize) + (b.icon?.bounds.width ?? 0) + 10, height: 20,
    }));
    const lanes = new EdgeLanes(nodeMap, this.theme, titles, layout.edges.length, diagramType);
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

    // Render nodes on top (hidden nodes only exist for edge geometry)
    for (const node of layout.nodes) {
      if (node.hidden) continue;
      const group = this.renderNode(node, diagramType === 'gantt' && node.shape === 'Diamond');
      svg.appendChild(group);
    }

    return svg;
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

    const addText = (value: string, x: number, y: number, anchor: string) => {
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('text-anchor', anchor);
      text.setAttribute('fill', this.theme.colors.nodeText);
      text.setAttribute('font-family', this.theme.fontFamily);
      this.paintLabelLines(text, value, { x, y }, Math.max(10, this.theme.fontSize - 2));
      group.appendChild(text);
    };
    if (chart.title) addText(chart.title, chart.plot.x, chart.plot.y - 18, 'start');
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

    chart.series.forEach(series => {
      if (series.kind === 'bar') {
        series.bars.forEach(bar => {
          const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
          rect.classList.add('xychart-bar');
          rect.setAttribute('x', String(bar.x));
          rect.setAttribute('y', String(bar.y));
          rect.setAttribute('width', String(bar.width));
          rect.setAttribute('height', String(bar.height));
          rect.setAttribute('rx', String(Math.min(4, bar.width / 4)));
          rect.setAttribute('fill', this.theme.colors.nodeFill);
          rect.setAttribute('stroke', this.theme.colors.nodeStroke);
          rect.setAttribute('stroke-width', '1.5');
          group.appendChild(rect);
        });
      } else if (series.points.length) {
        const line = document.createElementNS('http://www.w3.org/2000/svg', 'polyline');
        line.classList.add('xychart-line');
        line.setAttribute('points', series.points.map(point => `${point.x},${point.y}`).join(' '));
        line.setAttribute('fill', 'none');
        line.setAttribute('stroke', this.theme.colors.edgeStroke);
        line.setAttribute('stroke-width', '2.5');
        line.setAttribute('stroke-linecap', 'round');
        line.setAttribute('stroke-linejoin', 'round');
        group.appendChild(line);
      }
    });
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
    for (const cell of cells) {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.classList.add('quadrant-cell');
      rect.setAttribute('x', String(cell.x));
      rect.setAttribute('y', String(cell.y));
      rect.setAttribute('width', String(halfWidth));
      rect.setAttribute('height', String(halfHeight));
      rect.setAttribute('fill', this.theme.colors.subgraphFill);
      rect.setAttribute('fill-opacity', cell.opacity);
      group.appendChild(rect);
      if (cell.label) this.appendQuadrantText(group, cell.label, cell.x + 12, cell.y + 22, 'start', this.theme.colors.edgeLabel, Math.max(10, this.theme.fontSize - 2));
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
    if (chart.x_axis) {
      this.appendQuadrantText(group, chart.x_axis[0], chart.plot.x, chart.plot.y + chart.plot.height + 22, 'start', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
      this.appendQuadrantText(group, chart.x_axis[1], chart.plot.x + chart.plot.width, chart.plot.y + chart.plot.height + 22, 'end', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
    }
    if (chart.y_axis) {
      this.appendQuadrantText(group, chart.y_axis[0], chart.plot.x - 12, chart.plot.y + chart.plot.height, 'end', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
      this.appendQuadrantText(group, chart.y_axis[1], chart.plot.x - 12, chart.plot.y + 10, 'end', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2));
    }
    for (const point of chart.points) {
      const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
      circle.classList.add('quadrant-point');
      circle.setAttribute('cx', String(point.center.x));
      circle.setAttribute('cy', String(point.center.y));
      circle.setAttribute('r', String(point.radius ?? 5.5));
      circle.setAttribute('fill', point.fill_color ?? this.theme.colors.arrowFill);
      circle.setAttribute('stroke', point.stroke_color ?? this.theme.colors.background);
      circle.setAttribute('stroke-width', String(point.stroke_width ?? 2));
      const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      description.textContent = point.label;
      circle.appendChild(description);
      group.appendChild(circle);
      const overlapsHeader = cells.some(cell => cell.label && point.center.y - 8 >= cell.y + 8
        && point.center.y - 8 <= cell.y + 36 && point.center.x >= cell.x
        && point.center.x <= cell.x + this.measureText(cell.label, this.theme.fontSize) + 16);
      this.appendQuadrantText(group, point.label, point.center.x + 8, point.center.y + (overlapsHeader ? 18 : -8), 'start', this.theme.colors.nodeText, Math.max(10, this.theme.fontSize - 2), 'quadrant-point-label');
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
    const collectNodes = (blocks: BlockLayout[]): void => {
      for (const block of blocks) if (block.children?.length && block.id) containers.add(block.id);
      for (const block of blocks) {
        if (block.id) {
          nodeMap.set(block.id, {
            id: block.id,
            label: block.label,
            label_lines: block.label.split('\n'),
            center: { x: block.bounds.x + block.bounds.width / 2, y: block.bounds.y + block.bounds.height / 2 },
            bounds: block.bounds,
            shape: block.shape ?? 'RoundedRect',
          });
        }
        if (block.children?.length) collectNodes(block.children);
      }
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
    const lanes = new EdgeLanes(leaves, this.theme, [], layout.edges.length);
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
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('treemap');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = 'Treemap';
    group.appendChild(title);
    const leafPalette = [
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
      rect.setAttribute('stroke', this.theme.colors.nodeStroke);
      rect.setAttribute('stroke-width', node.is_leaf ? '1.25' : '1.5');
      if (node.is_leaf) {
        rect.setAttribute('fill', leafPalette[leafIndex % leafPalette.length]!);
        rect.setAttribute('fill-opacity', '.84');
        leafIndex += 1;
      } else {
        rect.setAttribute('fill', this.theme.colors.subgraphFill);
        rect.setAttribute('fill-opacity', '.18');
      }
      const description = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      description.textContent = `${node.label}: ${node.value}`;
      rect.appendChild(description);
      cell.appendChild(rect);
      if (node.bounds.width >= 56 && node.bounds.height >= 28) {
        const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        text.classList.add(node.is_leaf ? 'treemap-leaf-label' : 'treemap-group-label');
        text.setAttribute('fill', node.is_leaf ? this.theme.colors.nodeText : this.theme.colors.edgeLabel);
        text.setAttribute('font-family', this.theme.fontFamily);
        text.setAttribute('font-weight', node.is_leaf ? '600' : '700');
        this.paintLabelLines(text, node.is_leaf ? `${node.label} · ${node.value}` : node.label, { x: node.bounds.x + 8, y: node.bounds.y + (node.is_leaf ? 19 : 16) }, Math.max(10, this.theme.fontSize - (node.is_leaf ? 1 : 2)));
        cell.appendChild(text);
      }
      group.appendChild(cell);
    }
    svg.appendChild(group);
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
    svg.appendChild(group);
  }

  private renderPacket(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.packet!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    group.classList.add('packet');
    const accessibleTitle = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    accessibleTitle.textContent = chart.title || 'Packet diagram';
    group.appendChild(accessibleTitle);

    if (chart.title) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      title.classList.add('packet-title');
      title.setAttribute('text-anchor', 'middle');
      title.setAttribute('fill', this.theme.colors.nodeText);
      title.setAttribute('font-family', this.theme.fontFamily);
      title.setAttribute('font-weight', '700');
      this.paintLabelLines(title, chart.title, { x: layout.dimensions.width / 2, y: 56 }, this.theme.fontSize + 3);
      group.appendChild(title);
    }

    const palette = [this.theme.colors.nodeFill, this.theme.colors.subgraphFill, this.theme.colors.arrowFill, this.theme.colors.nodeStroke];
    chart.fields.forEach((field, fieldIndex) => {
      const fieldGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      fieldGroup.classList.add('packet-field');
      field.segments.forEach((bounds, segmentIndex) => {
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

        if (segmentIndex === 0 && bounds.width >= 54) {
          const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
          label.classList.add('packet-field-label');
          label.setAttribute('text-anchor', 'middle');
          label.setAttribute('dominant-baseline', 'middle');
          label.setAttribute('fill', this.theme.colors.nodeText);
          label.setAttribute('font-family', this.theme.fontFamily);
          label.setAttribute('font-weight', '600');
          this.paintLabelLines(label, field.label, { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }, Math.max(10, this.theme.fontSize - 1));
          fieldGroup.appendChild(label);
        }
      });
      group.appendChild(fieldGroup);
    });
    svg.appendChild(group);
  }

  private renderVenn(svg: SVGSVGElement, layout: LayoutResult): void {
    const chart = layout.venn!;
    const group = document.createElementNS('http://www.w3.org/2000/svg', 'g'); group.classList.add('venn');
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title'); title.textContent = chart.title || 'Venn diagram'; group.appendChild(title);
    const palette = ['#8b5cf6', '#38bdf8', '#f472b6', '#fbbf24'];
    chart.sets.forEach((set, index) => {
      const setGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); setGroup.classList.add('venn-set');
      const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle'); circle.setAttribute('cx', String(set.center.x)); circle.setAttribute('cy', String(set.center.y)); circle.setAttribute('r', String(set.radius)); circle.setAttribute('fill', palette[index % palette.length]!); circle.setAttribute('fill-opacity', '.25'); circle.setAttribute('stroke', palette[index % palette.length]!); circle.setAttribute('stroke-width', '2'); setGroup.appendChild(circle);
      const label = document.createElementNS('http://www.w3.org/2000/svg', 'text'); label.classList.add('venn-set-label'); label.setAttribute('text-anchor', 'middle'); label.setAttribute('fill', this.theme.colors.nodeText); label.setAttribute('font-family', this.theme.fontFamily); label.setAttribute('font-weight', '700'); this.paintLabelLines(label, set.label, { x: set.center.x, y: set.center.y - set.radius * .58 }, this.theme.fontSize); setGroup.appendChild(label); group.appendChild(setGroup);
    });
    const occupied: Bounds[] = [];
    for (const union of chart.unions) {
      const label = document.createElementNS(SVG_NS, 'text');
      label.classList.add('venn-union-label');
      label.setAttribute('text-anchor', 'middle');
      label.setAttribute('dominant-baseline', 'middle');
      label.setAttribute('fill', this.theme.colors.nodeText);
      label.setAttribute('font-family', this.theme.fontFamily);
      label.setAttribute('font-weight', '700');
      const size = this.theme.fontSize + 1;
      const width = this.measureText(union.label, size) * 1.16;
      const step = size + 8;
      const x = union.position.x;
      const free = (y: number) => !occupied.some(b =>
        Math.abs(b.x - x) < (b.width + width) / 2 + 5 && Math.abs(b.y - y) < step);
      const y = [0, -1, 1, -2, 2].map(n => union.position.y + n * step).find(free) ?? union.position.y;
      occupied.push({ x, y, width, height: step });
      this.paintLabelLines(label, union.label, { x, y }, size);
      group.appendChild(label);
    }
    if (chart.title) { const text = document.createElementNS('http://www.w3.org/2000/svg', 'text'); text.classList.add('venn-title'); text.setAttribute('text-anchor', 'middle'); text.setAttribute('fill', this.theme.colors.nodeText); text.setAttribute('font-family', this.theme.fontFamily); text.setAttribute('font-weight', '700'); this.paintLabelLines(text, chart.title, { x: layout.dimensions.width / 2, y: 58 }, this.theme.fontSize + 3); group.appendChild(text); }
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
    marker.setAttribute('id', 'cynefin-arrow'); marker.setAttribute('viewBox', '0 0 10 10'); marker.setAttribute('refX', '8'); marker.setAttribute('refY', '5'); marker.setAttribute('markerWidth', '5'); marker.setAttribute('markerHeight', '5'); marker.setAttribute('orient', 'auto');
    const markerPath = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    markerPath.setAttribute('d', 'M 0 0 L 10 5 L 0 10 z'); markerPath.setAttribute('fill', this.theme.colors.edgeStroke);
    marker.appendChild(markerPath); defs.appendChild(marker); group.appendChild(defs);

    const domains = new Map(chart.domains.map(domain => [domain.id, domain]));
    const text = (value: string, x: number, y: number, className: string, size: number, weight = '500') => {
      const element = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      element.classList.add(className);
      element.setAttribute('text-anchor', 'middle');
      element.setAttribute('fill', this.theme.colors.nodeText); element.setAttribute('font-family', this.theme.fontFamily);
      element.setAttribute('font-weight', weight);
      this.paintLabelLines(element, value, { x, y }, size);
      group.appendChild(element);
    };

    for (const domain of chart.domains) {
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
      group.appendChild(element);
      text(domain.label, domain.bounds.x + domain.bounds.width / 2, domain.bounds.y + 31, 'cynefin-domain-label', Math.max(11, this.theme.fontSize - 1), '700');
    }

    for (const transition of chart.transitions) {
      const from = domains.get(transition.from); const to = domains.get(transition.to);
      if (!from || !to) continue;
      const start = { x: from.bounds.x + from.bounds.width / 2, y: from.bounds.y + from.bounds.height / 2 };
      const end = { x: to.bounds.x + to.bounds.width / 2, y: to.bounds.y + to.bounds.height / 2 };
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'path'); line.classList.add('cynefin-transition');
      line.setAttribute('d', `M ${start.x} ${start.y} L ${end.x} ${end.y}`); line.setAttribute('fill', 'none'); line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-opacity', '.68'); line.setAttribute('stroke-width', '1.5'); line.setAttribute('marker-end', 'url(#cynefin-arrow)'); group.appendChild(line);
      if (transition.label) {
        // Both diagonals pass through the central domain: keep their labels
        // on the source-side third, not on the central node.
        const fraction = start.x !== end.x && start.y !== end.y ? .26 : .5;
        text(transition.label, start.x + (end.x - start.x) * fraction, start.y + (end.y - start.y) * fraction - 6,
          'cynefin-transition-label', Math.max(10, this.theme.fontSize - 3));
      }
    }

    for (const domain of chart.domains) {
      // Items stack from a fixed top anchor and advance by each item's real
      // height plus the 8px gap: single-line items keep the historical 34px
      // pitch, multi-line items grow the pitch instead of overlapping the
      // next item (the confusion domain's old 24px pitch overlapped even
      // single-line items by 2px).
      let itemCursorY = domain.bounds.y + (domain.id === 'confusion' ? 40 : 49);
      for (const item of domain.items) {
        const itemGroup = document.createElementNS('http://www.w3.org/2000/svg', 'g'); itemGroup.classList.add('cynefin-item');
        const itemLines = item.label.split('\n');
        const longest = Math.max(...itemLines.map(line => this.measureText(line, this.theme.fontSize - 2)));
        const width = Math.min(domain.bounds.width - 36, Math.max(108, longest + 26));
        const itemHeight = Math.max(26, itemLines.length * 15 + 9);
        const center = { x: domain.bounds.x + domain.bounds.width / 2, y: itemCursorY + itemHeight / 2 };
        itemCursorY += itemHeight + 8;
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(center.x - width / 2)); rect.setAttribute('y', String(center.y - itemHeight / 2)); rect.setAttribute('width', String(width)); rect.setAttribute('height', String(itemHeight)); rect.setAttribute('rx', '8');
        rect.setAttribute('fill', this.theme.colors.nodeFill); rect.setAttribute('stroke', this.theme.colors.nodeStroke); rect.setAttribute('stroke-width', '1'); itemGroup.appendChild(rect);
        const label = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        label.setAttribute('text-anchor', 'middle');
        label.setAttribute('fill', this.theme.colors.nodeText); label.setAttribute('font-family', this.theme.fontFamily);
        this.paintLabelLines(label, item.label, { x: center.x, y: center.y + 4 }, Math.max(10, this.theme.fontSize - 2)); itemGroup.appendChild(label);
        group.appendChild(itemGroup);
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

    const componentMap = new Map(chart.components.map(component => [component.id, component]));
    const defs = document.createElementNS('http://www.w3.org/2000/svg', 'defs');
    const marker = document.createElementNS('http://www.w3.org/2000/svg', 'marker');
    marker.setAttribute('id', 'wardley-arrow'); marker.setAttribute('viewBox', '0 0 10 10'); marker.setAttribute('refX', '9'); marker.setAttribute('refY', '5'); marker.setAttribute('markerWidth', '6'); marker.setAttribute('markerHeight', '6'); marker.setAttribute('orient', 'auto-start-reverse');
    const markerPath = document.createElementNS('http://www.w3.org/2000/svg', 'path'); markerPath.setAttribute('d', 'M 0 0 L 10 5 L 0 10 z'); markerPath.setAttribute('fill', this.theme.colors.edgeStroke); marker.appendChild(markerPath); defs.appendChild(marker); group.appendChild(defs);
    for (const dependency of chart.dependencies) {
      const from = componentMap.get(dependency.from); const to = componentMap.get(dependency.to);
      if (!from || !to) continue;
      const source = this.wardleyBoundary(from, to.center);
      const target = this.wardleyBoundary(to, from.center);
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line'); line.classList.add('wardley-dependency');
      line.setAttribute('x1', String(source.x)); line.setAttribute('y1', String(source.y)); line.setAttribute('x2', String(target.x)); line.setAttribute('y2', String(target.y));
      line.setAttribute('stroke', this.theme.colors.edgeStroke); line.setAttribute('stroke-width', '1.5'); line.setAttribute('marker-end', 'url(#wardley-arrow)'); group.appendChild(line);
    }
    for (const component of chart.components) {
      const item = document.createElementNS('http://www.w3.org/2000/svg', 'g'); item.classList.add(component.anchor ? 'wardley-anchor' : 'wardley-component');
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title'); title.textContent = component.label; item.appendChild(title);
      if (component.anchor) {
        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle'); circle.setAttribute('cx', String(component.center.x)); circle.setAttribute('cy', String(component.center.y)); circle.setAttribute('r', '8'); circle.setAttribute('fill', this.theme.colors.nodeStroke); item.appendChild(circle);
      } else {
        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect'); rect.setAttribute('x', String(component.center.x - 48)); rect.setAttribute('y', String(component.center.y - 16)); rect.setAttribute('width', '96'); rect.setAttribute('height', '32'); rect.setAttribute('rx', String(Math.min(this.theme.nodeBorderRadius, 8))); rect.setAttribute('fill', this.theme.colors.nodeFill); rect.setAttribute('stroke', this.theme.colors.nodeStroke); rect.setAttribute('stroke-width', '1.5'); item.appendChild(rect);
      }
      const label = document.createElementNS('http://www.w3.org/2000/svg', 'text'); label.classList.add('wardley-component-label');
      label.setAttribute('text-anchor', 'middle'); label.setAttribute('fill', this.theme.colors.nodeText); label.setAttribute('font-family', this.theme.fontFamily); label.setAttribute('font-weight', component.anchor ? '700' : '600');
      this.paintLabelLines(label, component.label, { x: component.center.x, y: component.center.y + (component.anchor ? -13 : 5) }, Math.max(10, this.theme.fontSize - 1)); item.appendChild(label); group.appendChild(item);
    }
    // Hand-built layouts (tests, integrations) may omit the array.
    for (const evolution of chart.evolutions ?? []) {
      const arrow = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      arrow.classList.add('wardley-evolution');
      arrow.setAttribute('x1', String(evolution.from.x)); arrow.setAttribute('y1', String(evolution.from.y));
      arrow.setAttribute('x2', String(evolution.to.x)); arrow.setAttribute('y2', String(evolution.to.y));
      arrow.setAttribute('stroke', this.theme.colors.edgeStroke); arrow.setAttribute('stroke-width', '1.5');
      arrow.setAttribute('stroke-dasharray', '6 5'); arrow.setAttribute('marker-end', 'url(#wardley-arrow)');
      group.appendChild(arrow);
      if (evolution.label) {
        const evolutionLabel = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        evolutionLabel.classList.add('wardley-evolution-label');
        evolutionLabel.setAttribute('text-anchor', 'middle');
        evolutionLabel.setAttribute('fill', this.theme.colors.nodeText);
        evolutionLabel.setAttribute('font-family', this.theme.fontFamily);
        evolutionLabel.setAttribute('font-style', 'italic');
        this.paintLabelLines(evolutionLabel, evolution.label, { x: (evolution.from.x + evolution.to.x) / 2, y: evolution.from.y - 12 }, Math.max(10, this.theme.fontSize - 1));
        group.appendChild(evolutionLabel);
      }
    }
    if (chart.title) {
      const title = document.createElementNS('http://www.w3.org/2000/svg', 'text'); title.classList.add('wardley-title');
      title.setAttribute('fill', this.theme.colors.nodeText); title.setAttribute('font-family', this.theme.fontFamily); title.setAttribute('font-weight', '700');
      this.paintLabelLines(title, chart.title, { x: chart.plot.x, y: chart.plot.y - 20 }, this.theme.fontSize + 4); group.appendChild(title);
    }
    svg.appendChild(group);
  }

  private wardleyBoundary(component: { center: Point; anchor: boolean }, toward: Point): Point {
    const dx = toward.x - component.center.x;
    const dy = toward.y - component.center.y;
    const distance = Math.hypot(dx, dy);
    if (!distance) return component.center;
    if (component.anchor) {
      return { x: component.center.x + dx / distance * 8, y: component.center.y + dy / distance * 8 };
    }

    const scale = 1 / Math.max(Math.abs(dx) / 48, Math.abs(dy) / 16);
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
    this.paintLabelLines(text, value, { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }, size, 'center');
    group.appendChild(text);
  }

  private renderNode(node: LayoutNode, milestone = false): SVGGElement {
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    g.classList.add('node');
    g.setAttribute('id', `node-${node.id}`);

    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = node.label;
    g.appendChild(title);

    const shape = this.createNodeShape(node);
    shape.setAttribute('fill', isSafeColorValue(node.style?.fill) ? node.style.fill : this.theme.colors.nodeFill);
    shape.setAttribute('stroke', isSafeColorValue(node.style?.stroke) ? node.style.stroke : this.theme.colors.nodeStroke);
    shape.setAttribute('stroke-width', node.style?.stroke_width ?? '1.5');
    if (node.style?.stroke_dasharray) shape.setAttribute('stroke-dasharray', node.style.stroke_dasharray);
    g.appendChild(shape);

    const labelLines = node.label_lines?.length ? node.label_lines : [node.label];
    const fill = isSafeColorValue(node.style?.color) ? node.style.color : this.theme.colors.nodeText;
    if (node.icon) g.appendChild(this.createIconTile(node.icon));
    // The icon token, when a label carries one, starts the first line. It is
    // read from that line whatever follows it: with a line break after it the
    // label used to skip this branch and paint the raw token as text. A node
    // that already has a layout icon keeps its label as plain text.
    const fontAwesomeLabel = node.icon ? undefined : parseFontAwesomeLabel(labelLines[0] ?? '');
    if (fontAwesomeLabel) {
      this.appendFontAwesomeLabel(g, fontAwesomeLabel, labelLines.slice(1), node.center, fill);
    } else {
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('text-anchor', 'middle');
      text.setAttribute('fill', fill);
      text.setAttribute('font-family', this.theme.fontFamily);
      // A layout icon sits above the caption, which is centered in the room
      // between the tile and the node edge.
      if (milestone) text.setAttribute('text-anchor', 'start');
      const captionCenter = milestone ? { x: node.bounds.x + node.bounds.width + 10, y: node.center.y } : node.icon
        ? {
          x: node.center.x,
          y: (node.icon.bounds.y + node.icon.bounds.height + node.bounds.y + node.bounds.height) / 2,
        }
        : node.center;
      this.paintLabelLines(text, labelLines.map(stripUnknownFontAwesomeToken).join('\n'), captionCenter, this.theme.fontSize, 'center');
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
  ): void {
    const iconSize = this.theme.fontSize;
    const gap = label.text ? 4 : 0;
    const textWidth = label.text ? this.measureText(label.text, this.theme.fontSize) : 0;
    const totalWidth = iconSize + gap + textWidth;
    const startX = center.x - totalWidth / 2;
    // Same line step as `paintLabelLines`: the whole stack is centered on
    // the anchor, so the icon line moves up by half of what is below it.
    const step = this.theme.fontSize * 1.2;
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
      this.paintLabelLines(text, label.text, { x: startX + iconSize + gap + textWidth / 2, y: firstLineY }, this.theme.fontSize, 'center');
      group.appendChild(text);
    }
    if (linesBelow.length === 0) return;

    const rest = document.createElementNS(SVG_NS, 'text');
    rest.setAttribute('text-anchor', 'middle');
    rest.setAttribute('fill', fill);
    rest.setAttribute('font-family', this.theme.fontFamily);
    const belowCenter = firstLineY + step + ((linesBelow.length - 1) * step) / 2;
    this.paintLabelLines(rest, linesBelow.map(stripUnknownFontAwesomeToken).join('\n'), { x: center.x, y: belowCenter }, this.theme.fontSize, 'center');
    group.appendChild(rest);
  }

  private createNodeShape(node: LayoutNode): SVGElement {
    const { bounds, shape } = node;
    const { x, y, width, height } = bounds;
    const cx = node.center.x;
    const cy = node.center.y;

    switch (shape) {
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
        bar.setAttribute('x', String(x));
        bar.setAttribute('y', String(cy - 5));
        bar.setAttribute('width', String(width));
        bar.setAttribute('height', '10');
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
    const labelLines = edge.label_lines?.length ? edge.label_lines : [edge.label ?? ''];
    const labelSize = edge.label ? {
      width: Math.max(...labelLines.map(line => this.measureText(line, fontSize))) + 8,
      height: fontSize + (labelLines.length - 1) * fontSize * 1.2 + 6,
    } : undefined;
    const { path: edgeResult, label } = pathOverride ? { path: pathOverride, label: undefined }
      : lanes.route(edge, this.resolveEdgePath(edge, sourceNode, targetNode, endMarkerStyle), labelSize);
    g.setAttribute('data-from', edge.from);
    g.setAttribute('data-to', edge.to);

    // Draw the edge path (ends at arrow base, not arrow tip)
    const edgeColor = isSafeColorValue(edge.stroke_color) ? edge.stroke_color : this.theme.colors.edgeStroke;
    const pathEl = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    pathEl.setAttribute('d', edgeResult.path);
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
      const labelPos = label ?? edge.label_anchor ?? edge.label_position ?? this.computeLabelPosition(edgeResult);
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('text-anchor', 'middle');
      text.setAttribute('fill', this.theme.colors.edgeLabel);
      text.setAttribute('font-family', this.theme.fontFamily);

      const bg = document.createElementNS(SVG_NS, 'rect');
      bg.setAttribute('x', String(labelPos.x - labelSize.width / 2));
      bg.setAttribute('y', String(labelPos.y - labelSize.height / 2));
      bg.setAttribute('width', String(labelSize.width));
      bg.setAttribute('height', String(labelSize.height));
      bg.setAttribute('fill', this.theme.colors.background);
      bg.setAttribute('rx', '2');
      g.appendChild(bg);

      const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
      title.textContent = edge.label;
      g.appendChild(title);
      this.paintLabelLines(text, labelLines.join('\n'), labelPos, fontSize, 'center');
      g.appendChild(text);
    }

    return g;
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
      (edge.geometry_version !== 1 && edge.geometry_version !== 2) ||
      !edge.source_boundary ||
      !edge.target_boundary ||
      !edge.path_end ||
      edge.final_tangent_angle === undefined ||
      !Number.isFinite(edge.final_tangent_angle)
    ) {
      return undefined;
    }

    const directFlowEdge = edge.geometry_version === 2 && edge.waypoints.length === 2 && this.theme.curveStyle !== 'straight';
    const arrowAngle = directFlowEdge || this.theme.curveStyle === 'step'
      ? terminalAngleAtTargetBoundary(edge.target_boundary, targetNode.bounds, edge.final_tangent_angle)
      : edge.final_tangent_angle;
    let sourceBoundary = directFlowEdge
      ? flowAxisBoundary(paintedBounds(sourceNode), arrowAngle, 'source')
      : edge.source_boundary;
    let targetBoundary = directFlowEdge
      ? flowAxisBoundary(paintedBounds(targetNode), arrowAngle, 'target')
      : edge.target_boundary;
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
      path: this.buildExplicitPath(edge, ends.shaftStart, ends.pathEnd, arrowAngle, directFlowEdge),
    };
  }

  private buildExplicitPath(
    edge: LayoutEdge,
    sourceBoundary: Point,
    pathEnd: Point,
    arrowAngle: number,
    directFlowEdge: boolean,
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

    if (this.theme.curveStyle === 'step') {
      return this.buildStepPath(points, arrowAngle, flowAxisElbow);
    }

    if (this.theme.curveStyle === 'bezier') {
      return directFlowEdge
        ? this.buildFlowAxisBezierPath(points[0]!, points.at(-1)!, arrowAngle)
        : this.buildExplicitBezierPath(points, edge.final_tangent_angle);
    }

    return this.buildStraightPath(points);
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

  private buildFlowAxisBezierPath(start: Point, end: Point, angle: number): string {
    const vertical = Math.abs(Math.sin(angle)) >= Math.abs(Math.cos(angle));
    const forward = vertical ? Math.sign(Math.sin(angle)) || 1 : Math.sign(Math.cos(angle)) || 1;
    const distance = vertical ? Math.abs(end.y - start.y) : Math.abs(end.x - start.x);
    const routeDistance = Math.hypot(end.x - start.x, end.y - start.y);
    const control = Math.min(Math.max(distance * .45, 16), 48);
    const terminalControlDistance = Math.min(Math.max(routeDistance * .25, 32), 48);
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
      case 'crow_zero_one':
      case 'crow_one':
      case 'crow_many':
      case 'crow_one_or_more': {
        // Crow's-foot glyphs point back along the edge from the anchor.
        const back = angle + Math.PI;
        const prong = (spread: number, length: number): SVGLineElement => {
          const a = back + spread;
          return line(
            anchor,
            { x: anchor.x + Math.cos(a) * length, y: anchor.y + Math.sin(a) * length },
          );
        };
        // Fork prongs for "many" sides.
        if (marker === 'crow_many' || marker === 'crow_one_or_more') {
          elements.push(prong(-0.5, size), prong(0, size), prong(0.5, size));
        }
        // Single prong for "one".
        if (marker === 'crow_one' || marker === 'crow_one_or_more') {
          elements.push(prong(0, size));
        }
        // Zero-or-one adds a circle after the prong.
        if (marker === 'crow_zero_one') {
          elements.push(prong(0, size * 0.7));
          const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
          const center = {
            x: anchor.x + Math.cos(back) * size * 0.55,
            y: anchor.y + Math.sin(back) * size * 0.55,
          };
          circle.setAttribute('cx', String(center.x));
          circle.setAttribute('cy', String(center.y));
          circle.setAttribute('r', String(half * 0.6));
          circle.setAttribute('fill', this.theme.colors.background);
          circle.setAttribute('stroke', this.theme.colors.edgeStroke);
          circle.setAttribute('stroke-width', '1.5');
          elements.push(circle);
        }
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

  private measureText(text: string, fontSize: number): number {
    const fallbackWidth = text.length * fontSize * 0.6;

    try {
      const canvas = SVGRenderer.getCanvas();
      if (!canvas) return fallbackWidth;
      const ctx = canvas.getContext('2d');
      if (!ctx) return fallbackWidth;
      ctx.font = `${fontSize}px ${this.theme.fontFamily}`;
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
