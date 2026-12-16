import type { Bounds, Point, RailroadLayout, RailroadRouteLayout, RailroadTrackLayout } from '../types/layout';
import type { RenderTheme } from '../types/theme';

const NS = 'http://www.w3.org/2000/svg';

function element<K extends keyof SVGElementTagNameMap>(
  tag: K, attrs: Record<string, string | number>, text?: string,
): SVGElementTagNameMap[K] {
  const node = document.createElementNS(NS, tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  if (text !== undefined) node.textContent = text;
  return node;
}

function rail(from: Point, to: Point, stroke: string, cls = 'railroad-rail'): SVGLineElement {
  return element('line', { class: cls, x1: from.x, y1: from.y, x2: to.x, y2: to.y, stroke,
    'stroke-width': 1.5, 'stroke-linecap': 'round' });
}

function boxAttrs(bounds: Bounds): Record<string, number> {
  return { x: bounds.x, y: bounds.y, width: bounds.width, height: bounds.height };
}

const ROUTE_LABEL = { bypass: 'Skip optional item', repeat: 'Return to repeat item' };

function variation(route: RailroadRouteLayout, index: number, stroke: string): SVGGElement {
  const { start, finish, rail_y: y } = route;
  const dir = Math.sign(finish.x - start.x);
  const middle = (start.x + finish.x) / 2;
  const g = element('g', { class: 'railroad-variation', 'data-railroad-atom': index });
  g.appendChild(element('title', {}, ROUTE_LABEL[route.kind]));
  g.appendChild(element('path', {
    'data-railroad-route': route.kind,
    d: `M ${start.x} ${start.y} C ${start.x + dir * 12} ${start.y} ${start.x + dir * 8} ${y} ${start.x + dir * 22} ${y} L ${finish.x - dir * 22} ${y} C ${finish.x - dir * 8} ${y} ${finish.x - dir * 12} ${finish.y} ${finish.x} ${finish.y}`,
    fill: 'none', stroke, 'stroke-width': 1.5,
  }));
  const tail = middle - dir * 4;
  g.appendChild(element('path', { class: 'railroad-route-arrow',
    d: `M ${tail} ${y - 3.25} L ${middle} ${y} L ${tail} ${y + 3.25}`,
    fill: 'none', stroke, 'stroke-width': 1.5, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }));
  return g;
}

function renderTracks(parent: SVGGElement, alternatives: RailroadTrackLayout[], theme: RenderTheme): void {
  const font = theme.fontFamily;
  for (const [index, branch] of alternatives.entries()) {
    const lane = element('g', { class: 'railroad-alternative', 'data-railroad-alternative': index + 1 });
    for (const [a, b] of branch.rails) lane.appendChild(rail(a, b, theme.colors.edgeStroke));
    for (const [atomIndex, token] of branch.tokens.entries()) {
      for (const route of token.routes ?? []) lane.appendChild(variation(route, atomIndex, theme.colors.edgeStroke));
      if (token.group) {
        const { entry, exit, split_x: split, join_x: join, alternatives: nested } = token.group;
        const group = element('g', { class: 'railroad-group', 'data-railroad-kind': 'group' });
        if (token.quantifier) group.setAttribute('data-railroad-quantifier', token.quantifier);
        group.appendChild(element('title', {}, token.quantifier
          ? 'Group (' + token.quantifier.replaceAll('_', ' ') + ')' : 'Group'));
        group.appendChild(rail(entry, { x: split, y: entry.y }, theme.colors.edgeStroke, 'railroad-group-entry'));
        group.appendChild(rail({ x: join, y: exit.y }, exit, theme.colors.edgeStroke, 'railroad-group-exit'));
        const last = nested.at(-1);
        if (last && nested.length > 1) {
          group.appendChild(rail({ x: split, y: entry.y }, { x: split, y: last.y }, theme.colors.edgeStroke, 'railroad-group-fork'));
          group.appendChild(rail({ x: join, y: exit.y }, { x: join, y: last.y }, theme.colors.edgeStroke, 'railroad-group-join'));
        }
        renderTracks(group, nested, theme);
        lane.appendChild(group);
        continue;
      }
      const terminal = token.kind === 'terminal';
      const item = element('g', { class: 'railroad-token railroad-' + token.kind,
        'data-railroad-kind': token.kind, 'data-railroad-value': token.value });
      const label = terminal ? 'Terminal: ' + JSON.stringify(token.value) : 'Rule reference: ' + token.value;
      if (token.quantifier) item.setAttribute('data-railroad-quantifier', token.quantifier);
      item.appendChild(element('title', {}, token.quantifier ? label + ' (' + token.quantifier.replaceAll('_', ' ') + ')' : label));
      const b = token.bounds;
      item.appendChild(element('rect', { ...boxAttrs(b), rx: terminal ? b.height / 2 : 4,
        stroke: theme.colors.nodeStroke, 'stroke-width': 1.25, fill: terminal ? theme.colors.nodeFill : theme.colors.subgraphFill }));
      const caption = element('text', { x: b.x + b.width / 2, y: b.y + b.height / 2 + 4.4,
        fill: theme.colors.nodeText, 'text-anchor': 'middle', 'font-family': font, 'font-size': 13, 'font-weight': terminal ? 500 : 650 },
      token.caption);
      caption.setAttributeNS('http://www.w3.org/XML/1998/namespace', 'xml:space', 'preserve');
      item.appendChild(caption);
      lane.appendChild(item);
    }
    parent.appendChild(lane);
  }
}

export function renderRailroad(svg: SVGSVGElement, chart: RailroadLayout, theme: RenderTheme): void {
  const map = element('g', { class: 'railroad', 'data-railroad-notation': 'ebnf' });
  const font = theme.fontFamily;
  map.appendChild(element('title', {}, chart.title || 'Railroad grammar'));
  if (chart.title) {
    map.appendChild(element('text', { class: 'railroad-title', x: chart.title_at.x, y: chart.title_at.y,
      fill: theme.colors.nodeText, 'font-family': font, 'font-size': 19, 'font-weight': 700 }, chart.title));
  }

  for (const rule of chart.rules) {
    const group = element('g', { class: 'railroad-rule', 'data-railroad-rule': rule.name });
    group.appendChild(element('title', {}, 'Rule: ' + rule.name));
    group.appendChild(element('text', { class: 'railroad-rule-name', x: rule.heading.x, y: rule.heading.y,
      fill: theme.colors.nodeText, 'font-family': font, 'font-size': 14, 'font-weight': 700 }, rule.name));
    group.appendChild(rail(rule.start, { x: rule.split_x, y: rule.start.y }, theme.colors.edgeStroke, 'railroad-entry-connector'));
    group.appendChild(rail({ x: rule.join_x, y: rule.finish.y }, rule.finish, theme.colors.edgeStroke, 'railroad-exit-connector'));
    const last = rule.alternatives.at(-1);
    if (last && rule.alternatives.length > 1) {
      group.appendChild(rail({ x: rule.split_x, y: rule.start.y }, { x: rule.split_x, y: last.y }, theme.colors.edgeStroke, 'railroad-fork'));
      group.appendChild(rail({ x: rule.join_x, y: rule.finish.y }, { x: rule.join_x, y: last.y }, theme.colors.edgeStroke, 'railroad-join'));
    }

    renderTracks(group, rule.alternatives, theme);
    group.appendChild(element('circle', { class: 'railroad-start', cx: rule.start.x, cy: rule.start.y,
      r: 4.25, fill: theme.colors.edgeStroke }));
    for (const offset of [0, 4]) {
      const x = rule.finish.x + offset, y = rule.finish.y;
      group.appendChild(rail({ x, y: y - 5 }, { x, y: y + 5 }, theme.colors.edgeStroke, 'railroad-finish'));
    }
    map.appendChild(group);
  }
  svg.appendChild(map);
}
