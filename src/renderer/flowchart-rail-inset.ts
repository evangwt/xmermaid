import type { Bounds, LayoutNode, LayoutSubgraphBox, Point } from '../types';

export interface FlowRailFrame {
  box: LayoutSubgraphBox;
  rect: SVGRectElement;
  title?: SVGTextElement;
  titleWidth?: number;
}

interface Trace {
  group: SVGGElement;
  from: string;
  to: string;
  points: Point[];
  label?: Bounds;
}

const right = (b: Bounds) => b.x + b.width;
const bottom = (b: Bounds) => b.y + b.height;
const overlaps = (a: Bounds, b: Bounds) =>
  a.x < right(b) && b.x < right(a) && a.y < bottom(b) && b.y < bottom(a);
const contains = (a: Bounds, b: Bounds, gap = 0) =>
  a.x + gap <= b.x && a.y + gap <= b.y && right(a) - gap >= right(b) && bottom(a) - gap >= bottom(b);
const touches = (box: Bounds, p: Point, gap = 0) =>
  p.x >= box.x - gap && p.x <= right(box) + gap && p.y >= box.y - gap && p.y <= bottom(box) + gap;

function readRect(el: Element): Bounds {
  return {
    x: Number(el.getAttribute('x')),
    y: Number(el.getAttribute('y')),
    width: Number(el.getAttribute('width')),
    height: Number(el.getAttribute('height')),
  };
}

// Use the actual routed shaft after labels, arrow ports, and edge lanes settle.
// An authored group member can belong to an enclosing group as well as its own.
export function expandFlowchartFrameTops(svg: SVGSVGElement, frames: FlowRailFrame[], nodes: ReadonlyMap<string, LayoutNode>): void {
  if (frames.length > 24 || nodes.size > 160) return;
  const groups = Array.from(svg.querySelectorAll<SVGGElement>(':scope > g.edge[data-from][data-to]'));
  if (groups.length > 160) return;
  if (new Set(frames.map(f => f.box.id)).size !== frames.length) return;
  const members = frames.map(f => new Set(f.box.member_ids ?? []));
  const activeLabels = groups.map(g => g.querySelector(':scope > rect')).map(el => el ? readRect(el) : undefined);
  const owners = groups.map(g => members.map((m, i) => m.has(g.dataset.from!) && m.has(g.dataset.to!) ? i : -1).filter(i => i >= 0));
  if (!owners.some((indices, i) => indices.some(index => {
    const label = activeLabels[i], frame = frames[index]!.box.bounds;
    return label && label.y < frame.y && bottom(label) >= frame.y && label.x < right(frame) && right(label) > frame.x;
  }))) return;

  const traces: Trace[] = [];
  for (const [i, g] of groups.entries()) {
    const path = g.querySelector<SVGPathElement>(':scope > path');
    if (!path || typeof path.getTotalLength !== 'function') return;
    const length = path.getTotalLength();
    if (!Number.isFinite(length) || length > 1200) return;
    const count = Math.max(1, Math.ceil(length / 3));
    const points: Point[] = [];
    if (path.getAttribute('stroke') !== 'none') for (let step = 0; step <= count; step++) {
      const { x, y } = path.getPointAtLength(length * step / count);
      if (!Number.isFinite(x) || !Number.isFinite(y)) return;
      points.push({ x, y });
    }
    traces.push({ group: g, from: g.dataset.from!, to: g.dataset.to!, points, label: activeLabels[i] });
  }
  const viewY = Number(svg.getAttribute('viewBox')?.split(/\s+/)[1]);
  if (!Number.isFinite(viewY)) return;

  for (const [index, f] of frames.entries()) {
    const m = members[index]!, original = readRect(f.rect);
    if (m.size < 2 || f.box.icon || [...m].some(id => !nodes.has(id))) continue;
    // Edges addressed to the frame itself have real frame-bound ports. Do not move them.
    if (traces.some(t => t.from === f.box.id || t.to === f.box.id)) continue;
    const inner = traces.filter(t => m.has(t.from) && m.has(t.to));
    const crossing = inner.filter(t => t.label && t.label.y < original.y && bottom(t.label) >= original.y
      && t.label.x >= original.x + 8 && right(t.label) <= right(original) - 8);
    if (!crossing.length) continue;
    const highest = Math.min(...crossing.flatMap(t => [t.label!.y, ...t.points.map(p => p.y)]));
    const top = Math.floor(highest - 8);
    const delta = original.y - top;
    if (delta < 3 || delta > 32 || top < viewY + 6) continue;

    const grown = { ...original, y: top, height: original.height + delta };
    const added = { ...grown, height: delta + 2 };
    if ([...nodes.values()].some(n => !n.hidden && !m.has(n.id) && overlaps(added, n.bounds))) continue;
    if (frames.some((other, j) => {
      if (index === j) return false;
      const b = readRect(other.rect);
      if (!overlaps(added, b)) return false;
      const am = members[j]!;
      const parent = am.size > m.size && [...m].every(id => am.has(id)) && contains(b, original);
      return !parent || !contains(b, grown, 4);
    })) continue;
    const foreign = traces.filter(t => !m.has(t.from) || !m.has(t.to));
    if (foreign.some(t => (t.label && overlaps(added, t.label)) ||
      (!m.has(t.from) && !m.has(t.to) && t.points.some(p => touches(added, p, 2))))) continue;
    const title = f.title;
    if (title) {
      const textX = Number(title.getAttribute('x'));
      const textY = Number(title.getAttribute('y')) - delta;
      const heading = { x: textX - 2, y: textY - 14, width: f.titleWidth ?? 0, height: 20 };
      if (!contains(grown, heading) ||
        traces.some(t => (t.label && overlaps(heading, t.label)) || t.points.some(p => touches(heading, p, 2)))) continue;
      title.setAttribute('y', String(textY));
    }
    f.rect.setAttribute('y', String(top));
    f.rect.setAttribute('height', String(grown.height));
  }
  insetFixedFrameCaptions(svg, frames, members, nodes, traces);
}

function paintClearance(box: Bounds, gap: number): Bounds {
  return { x: box.x - gap, y: box.y - gap, width: box.width + 2 * gap, height: box.height + 2 * gap };
}

// Both sides remain on one continuous span of the same shaft. Do not turn
// the caption into a floating annotation or move it onto another relation.
function crossesInlineCaption(points: Point[], box: Bounds): boolean {
  let first = Infinity, last = -Infinity;
  for (const point of points) {
    if (point.y < box.y + 1.5 || point.y > bottom(box) - 1.5) {
      first = Infinity;
      last = -Infinity;
      continue;
    }
    first = Math.min(first, point.x);
    last = Math.max(last, point.x);
    if (first <= box.x + 2 && last >= right(box) - 2) return true;
  }
  return false;
}

function markerBounds(traces: Trace[]): Bounds[] | null {
  const boxes: Bounds[] = [];
  for (const trace of traces) {
    for (const mark of Array.from(trace.group.querySelectorAll<SVGGraphicsElement>(
      ':scope > polygon, :scope > polyline, :scope > line, :scope > circle, :scope > g',
    ))) {
      if (typeof mark.getBBox !== 'function') return null;
      try {
        const b = mark.getBBox();
        if (![b.x, b.y, b.width, b.height].every(Number.isFinite)) return null;
        boxes.push(b);
      } catch {
        return null;
      }
    }
  }
  return boxes;
}

function headingBounds(frame: FlowRailFrame): Bounds | null {
  const title = frame.title;
  if (!title) return null;
  return {
    x: Number(title.getAttribute('x')) - 2, y: Number(title.getAttribute('y')) - 14,
    width: frame.titleWidth ?? 0, height: 20,
  };
}

function insetFixedFrameCaptions(
  svg: SVGSVGElement, frames: FlowRailFrame[], members: Set<string>[],
  nodes: ReadonlyMap<string, LayoutNode>, traces: Trace[],
): void {
  const namedEndpoints = new Set(traces.flatMap(t => [t.from, t.to]));
  const fixed = frames.map((f, i) => ({ f, members: members[i]!, bounds: readRect(f.rect) }))
    .filter(x => !x.f.box.icon && namedEndpoints.has(x.f.box.id) && [...x.members].every(id => nodes.has(id)));
  if (!fixed.length) return;

  const boxes = frames.map(f => readRect(f.rect));
  const headings = frames.flatMap(f => [headingBounds(f), f.box.icon?.bounds])
    .filter((b): b is Bounds => b != null);
  const vertices = [...nodes.values()].filter(n => !n.hidden).map(n => n.bounds);
  const [x, y, width, height] = (svg.getAttribute('viewBox') ?? '').trim().split(/\s+/).map(Number);
  if (![x, y, width, height].every(Number.isFinite)) return;
  const view = { x: x!, y: y!, width: width!, height: height! };
  let decorations: Bounds[] | null | undefined;

  for (const trace of traces) {
    const current = trace.label;
    if (!current) continue;
    const owners = fixed.filter(o => o.members.has(trace.from) && o.members.has(trace.to)
      && current.y < o.bounds.y && bottom(current) >= o.bounds.y)
      .sort((a, b) => a.bounds.width * a.bounds.height - b.bounds.width * b.bounds.height);
    for (const owner of owners) {
      const y = owner.bounds.y + 4;
      const dy = y - current.y;
      if (dy > Math.min(8, current.height * .4)) continue;
      const next = { ...current, y };
      if (!contains(owner.bounds, next, 4) || !contains(view, next, 4) || !crossesInlineCaption(trace.points, next)) continue;
      const probe = paintClearance(next, 2);
      if (headings.some(b => overlaps(probe, b)) || vertices.some(b => overlaps(probe, b))
        || boxes.some(b => overlaps(probe, b) && !contains(b, next, 2))
        || traces.some(t => t !== trace && ((t.label && overlaps(probe, t.label))
          || t.points.some(p => touches(probe, p))))) continue;
      decorations ??= markerBounds(traces);
      if (!decorations || decorations.some(b => overlaps(probe, b))) continue;

      const backing = trace.group.querySelector(':scope > rect');
      const text = trace.group.querySelector(':scope > text');
      if (!backing || !text?.hasAttribute('y')) continue;
      const positions = [text, ...Array.from(text.querySelectorAll('tspan[y]'))]
        .map(e => [e, Number(e.getAttribute('y'))] as const);
      if (positions.some(([, y]) => !Number.isFinite(y))) continue;
      backing.setAttribute('y', String(y));
      for (const [part, y] of positions) part.setAttribute('y', String(y + dy));
      trace.label = next;
      break;
    }
  }
}
