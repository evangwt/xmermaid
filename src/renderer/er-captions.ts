import type { Bounds, Point } from '../types/layout';

const ns = 'http://www.w3.org/2000/svg';
const EPS = .05;
const number = (element: Element, key: string) => Number(element.getAttribute(key));
const rectangle = (el: Element): Bounds => ({
  x: number(el, 'x'), y: number(el, 'y'), width: number(el, 'width'), height: number(el, 'height'),
});
const bounds = (points: Point[]): Bounds => {
  const xs = points.map(p => p.x), ys = points.map(p => p.y);
  return { x: Math.min(...xs), y: Math.min(...ys), width: Math.max(...xs) - Math.min(...xs), height: Math.max(...ys) - Math.min(...ys) };
};
const intersects = (a: Bounds, b: Bounds, pad = 0) => a.x < b.x + b.width + pad && b.x < a.x + a.width + pad
  && a.y < b.y + b.height + pad && b.y < a.y + a.height + pad;

// Each Bézier lies inside its control-point hull. Reserving the bounding box of
// each hull is conservative, and works before attachment or in DOM-only export.
function pathHulls(path: SVGPathElement): Bounds[] | undefined {
  const bits = (path.getAttribute('d') ?? '').trim().split(/\s+/);
  if (bits.shift() !== 'M') return;
  let i = 0;
  const coordinate = () => Number(bits[i++]);
  const point = () => ({ x: coordinate(), y: coordinate() });
  let previous = point();
  const result: Bounds[] = [];
  while (i < bits.length) {
    let steps: Point[];
    switch (bits[i++]) {
      case 'L': steps = [point()]; break;
      case 'H': steps = [{ x: coordinate(), y: previous.y }]; break;
      case 'V': steps = [{ x: previous.x, y: coordinate() }]; break;
      case 'Q': steps = [point(), point()]; break;
      case 'C': steps = [point(), point(), point()]; break;
      default: return;
    }
    if (![previous, ...steps].every(p => Number.isFinite(p.x) && Number.isFinite(p.y))) return;
    result.push(bounds([previous, ...steps]));
    previous = steps.at(-1)!;
  }
  return result.length ? result : undefined;
}

function markerBounds(edge: SVGGElement): Bounds[] {
  return Array.from(edge.querySelectorAll('g[data-er-end] line, g[data-er-end] circle')).map(el => {
    if (el.localName === 'line') return bounds([{ x: number(el, 'x1'), y: number(el, 'y1') }, { x: number(el, 'x2'), y: number(el, 'y2') }]);
    const x = number(el, 'cx'), y = number(el, 'cy'), r = number(el, 'r');
    return { x: x - r, y: y - r, width: r * 2, height: r * 2 };
  });
}

export function avoidErCaptionMasks(svg: SVGSVGElement, nodes: Bounds[], stroke: string): void {
  const groups = Array.from(svg.querySelectorAll<SVGGElement>('g.edge'));
  if (!groups.length || groups.length > 128) return;
  // Bound this isolated visual repair. No edited geometry is emitted if any
  // obstacle path has an unsupported representation.
  const markers = groups.map(markerBounds).flat();
  const routes = groups.map(group => {
    const p = group.querySelector<SVGPathElement>(':scope > path');
    return p && pathHulls(p);
  });
  const boxes = groups.map(group => group.querySelector<SVGRectElement>(':scope > rect'));
  const [vx, vy, vw, vh] = (svg.getAttribute('viewBox') ?? '').split(/\s+/).map(Number);
  if ([vx, vy, vw, vh].some(v => !Number.isFinite(v))) return;

  let unresolved = 0;
  for (const [i, label] of boxes.entries()) {
    if (!label) continue;
    const old = rectangle(label);
    if (!markers.some(mark => intersects(old, mark, 1))) continue;
    const group = groups[i]!, route = routes[i];
    const text = group.querySelector<SVGTextElement>(':scope > text');
    const from = group.querySelector('[data-er-end="source"]'), to = group.querySelector('[data-er-end="target"]');
    if (routes.some(r => !r) || !route || !text || !from || !to) { unresolved++; continue; }
    const a = { x: number(from, 'data-center-x'), y: number(from, 'data-center-y') };
    const z = { x: number(to, 'data-center-x'), y: number(to, 'data-center-y') };
    const horizontal = Math.abs(a.y - z.y) < EPS && route.every(b => b.height < EPS && Math.abs(b.y - a.y) < EPS);
    const vertical = Math.abs(a.x - z.x) < EPS && route.every(b => b.width < EPS && Math.abs(b.x - a.x) < EPS);
    if (!horizontal && !vertical) { unresolved++; continue; }
    const cx = old.x + old.width / 2, cy = old.y + old.height / 2;
    const attach = horizontal ? { x: cx, y: a.y } : { x: a.x, y: cy };
    const along = horizontal ? 'x' : 'y';
    if (Math.min(a[along], z[along]) + 15 > attach[along] || Math.max(a[along], z[along]) - 15 < attach[along]) { unresolved++; continue; }
    const obstacles = [
      ...nodes, ...markers, ...routes.flatMap((r, j) => i === j ? [] : r ?? []),
      ...boxes.flatMap((box, j) => i === j || !box ? [] : [rectangle(box)]),
      ...Array.from(svg.querySelectorAll('line[data-er-caption-leader]')).map(el => bounds([
        { x: number(el, 'x1'), y: number(el, 'y1') }, { x: number(el, 'x2'), y: number(el, 'y2') },
      ])),
    ];
    let placed = false;
    for (const clearance of [8, 13, 19, 26]) {
      for (const sign of [-1, 1]) {
        const end = horizontal ? { x: cx, y: a.y + sign * clearance } : { x: a.x + sign * clearance, y: cy };
        const next = horizontal
          ? { ...old, y: end.y - (sign < 0 ? old.height : 0) }
          : { ...old, x: end.x - (sign < 0 ? old.width : 0) };
        const leaderBox = bounds([attach, end]);
        if (next.x < vx! + 1 || next.y < vy! + 1 || next.x + next.width > vx! + vw! - 1 || next.y + next.height > vy! + vh! - 1
          || obstacles.some(b => intersects(next, b, 2) || intersects(leaderBox, b, 1.25))
          || route.some(b => intersects(next, b, 2))) continue;
        const shift = { x: next.x - old.x, y: next.y - old.y };
        for (const dim of ['x', 'y'] as const) {
          if (!shift[dim]) continue;
          label.setAttribute(dim, String(next[dim]));
          for (const line of [text, ...Array.from(text.querySelectorAll('tspan'))]) {
            if (line.hasAttribute(dim)) line.setAttribute(dim, String(number(line, dim) + shift[dim]));
          }
        }
        const leader = document.createElementNS(ns, 'line');
        for (const [attr, value] of Object.entries({ x1: attach.x, y1: attach.y, x2: end.x, y2: end.y })) leader.setAttribute(attr, String(value));
        leader.setAttribute('stroke', stroke);
        leader.setAttribute('stroke-width', '1');
        leader.setAttribute('data-er-caption-leader', '');
        group.insertBefore(leader, label);
        placed = true;
        break;
      }
      if (placed) break;
    }
    if (!placed) unresolved++;
  }
  if (unresolved) svg.setAttribute('data-er-caption-collisions', String(unresolved));
}
