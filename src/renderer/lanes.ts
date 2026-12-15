import type { Bounds, LayoutEdge, LayoutNode, Point } from '../types/layout';
import type { RenderTheme } from '../types/theme';
import { computeArrowPlacement, type EdgePathResult } from './edge';

type Size = Pick<Bounds, 'width' | 'height'>;
type Track = { edge: LayoutEdge; points: Point[]; label?: Bounds };
export type Drawing = { path: EdgePathResult; label?: Point };

const distance = (a: Point, b: Point) => Math.hypot(b.x - a.x, b.y - a.y);
const angle = (a: Point, b: Point) => Math.atan2(b.y - a.y, b.x - a.x);
const mix = (a: Point, b: Point, t: number) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
const box = (center: Point, size: Size): Bounds => ({
  x: center.x - size.width / 2, y: center.y - size.height / 2, ...size,
});
const overlaps = (a: Bounds, b: Bounds, gap = 2) =>
  a.x < b.x + b.width + gap && b.x < a.x + a.width + gap
  && a.y < b.y + b.height + gap && b.y < a.y + a.height + gap;

export function paintedBounds(n: LayoutNode): Bounds {
  const b = n.bounds;
  if (n.shape === 'Circle' || n.shape === 'DoubleCircle') {
    const side = Math.min(b.width, b.height);
    return box(n.center, { width: side, height: side });
  }
  if (n.shape === 'Bar') return box(n.center, { width: b.width, height: 10 });
  return b;
}

export function strokeWidth(e: LayoutEdge): number {
  const w = parseFloat(e.stroke_width ?? '');
  return Number.isFinite(w) && w > 0 ? w : e.style === 'thick' ? 3 : 1.5;
}

// Explicit UML and flowchart decorations use a center-based glyph. A themed
// arrow uses a tip-based glyph. Mixing these conventions buries half the
// glyph in the node, particularly on dotted lines and bidirectional links.
export function endpoints(edge: LayoutEdge, theme: RenderTheme, source: Point, target: Point, start: number, end: number) {
  const { edgeGap, arrowSize } = theme;
  function marker(p: Point, direction: number, kind?: string) {
    if (!kind || kind.startsWith('crow_')) return { anchor: p, shaft: p };
    const half = arrowSize / 2;
    const offset = (length: number) => ({
      x: p.x + Math.cos(direction) * length, y: p.y + Math.sin(direction) * length,
    });
    const back = kind === 'cross' ? 0 : kind === 'circle' || kind === 'diamond' ? half : half * Math.cos(Math.PI / 6);
    return { anchor: offset(edgeGap + half), shaft: offset(edgeGap + half + Math.max(0, back - strokeWidth(edge) / 2)) };
  }
  const a = marker(source, start, edge.start_marker);
  const z = marker(target, end + Math.PI, edge.end_marker);
  const placement = edge.style === 'arrow' && !edge.end_marker
    ? computeArrowPlacement(target, end, arrowSize, edgeGap, theme.arrowStyle, strokeWidth(edge))
    : { arrowTip: target, arrowAnchor: z.anchor, pathEnd: z.shaft };
  return { ...placement, arrowAngle: end, startAngle: start, pathStart: a.anchor, shaftStart: a.shaft };
}

// Only the renderer's own M/L/H/V/C commands enter here. Do not rely on
// getBBox or getPointAtLength: rendering must work before SVG attachment.
function trace(path: string): Point[] {
  const parts = path.split(/\s+/);
  const out: Point[] = [];
  let i = 0;
  const point = () => ({ x: Number(parts[i++]), y: Number(parts[i++]) });
  while (i < parts.length) {
    const prev = out.at(-1)!;
    switch (parts[i++]) {
      case 'M': case 'L': out.push(point()); break;
      case 'H': out.push({ x: Number(parts[i++]), y: prev.y }); break;
      case 'V': out.push({ y: Number(parts[i++]), x: prev.x }); break;
      case 'C': {
        const a = point(), b = point(), c = point();
        for (let j = 1; j <= 16; j++) {
          const t = j / 16, q = mix(a, b, t);
          out.push(mix(mix(mix(prev, a, t), q, t), mix(q, mix(b, c, t), t), t));
        }
        break;
      }
      default: return [];
    }
  }
  return out;
}

// Slab intersection, so a long horizontal/vertical leg cannot jump over a
// narrow obstacle. Negative padding ignores contact at the exact port.
function intersects(points: Point[], b: Bounds, pad = 0): boolean {
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1], z = points[i];
    let lo = 0, hi = 1;
    for (const dim of ['x', 'y'] as const) {
      const min = b[dim] - pad, max = b[dim] + (dim === 'x' ? b.width : b.height) + pad;
      const delta = z[dim] - a[dim];
      if (Math.abs(delta) < 1e-6) {
        if (a[dim] < min || a[dim] > max) { hi = -1; break; }
      } else {
        const f = (min - a[dim]) / delta, g = (max - a[dim]) / delta;
        lo = Math.max(lo, Math.min(f, g));
        hi = Math.min(hi, Math.max(f, g));
      }
    }
    if (lo <= hi) return true;
  }
  return false;
}

function rounded(points: Point[], theme: RenderTheme): string {
  const xy = (p: Point) => p.x + ' ' + p.y;
  let d = 'M ' + xy(points[0]);
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1], p = points[i], b = points[i + 1];
    if (theme.curveStyle === 'bezier' && b) {
      const r = Math.min(10, distance(p, a) / 2.2, distance(p, b) / 2.2);
      d += ' L ' + xy(mix(p, a, r / distance(p, a))) + ' Q ' + xy(p) + ' ' + xy(mix(p, b, r / distance(p, b)));
    } else if (theme.curveStyle === 'straight') d += ' L ' + xy(p);
    else d += Math.abs(a.x - p.x) < 1e-6 ? ' V ' + p.y : ' H ' + p.x;
  }
  return d;
}

// Local, deterministic repair. Untouched layouts retain their original
// geometry. Prefer a short clear channel, then a wider outside rail.
export class EdgeLanes {
  private tracks: Track[] = [];
  private readonly obstacles: Bounds[];
  private readonly frames = new Map<string, Bounds>();
  private readonly active: boolean;

  constructor(private nodes: Map<string, LayoutNode>, private theme: RenderTheme, titles: Bounds[], count: number, private readonly family = '') {
    for (const n of nodes.values()) if (!n.hidden) this.frames.set(n.id, paintedBounds(n));
    this.obstacles = [...this.frames.values(), ...titles];
    // Bound the interactive search on very large input; simple geometry and
    // explicit endpoint fixes still apply without an unbounded graph search.
    this.active = count <= 240 && this.obstacles.length <= 240;
  }

  reserve(edge: LayoutEdge, path: EdgePathResult) {
    if (this.active) this.tracks.push({ edge, points: trace(path.path) });
  }

  fit(svg: SVGSVGElement) {
    const w = Number(svg.getAttribute('width')), h = Number(svg.getAttribute('height'));
    let x = 0, y = 0, right = w, bottom = h;
    const pad = 8 + this.theme.arrowSize / 2;
    function extend(p: Point) {
      x = Math.min(x, Math.floor(p.x - pad)); y = Math.min(y, Math.floor(p.y - pad));
      right = Math.max(right, Math.ceil(p.x + pad)); bottom = Math.max(bottom, Math.ceil(p.y + pad));
    }
    for (const track of this.tracks) {
      track.points.forEach(extend);
      if (track.label) {
        const r = track.label;
        extend(r); extend({ x: r.x + r.width, y: r.y + r.height });
      }
    }
    if (!x && !y && right === w && bottom === h) return;
    svg.setAttribute('viewBox', [x, y, right - x, bottom - y].join(' '));
    svg.setAttribute('width', String(right - x));
    svg.setAttribute('height', String(bottom - y));
  }

  private labelAt(points: Point[], size: Size, preferred?: Point, sharedSource?: string): Bounds | undefined {
    const fits = (r: Bounds) => !this.obstacles.some(b => overlaps(r, b))
      && !this.tracks.some(t => (t.label && overlaps(r, t.label)) || (sharedSource !== t.edge.from && intersects(t.points, r, 1)));
    if (preferred) {
      const r = box(preferred, size);
      if (intersects(points, r, -1) && fits(r)) return r;
    }
    const candidates: { r: Bounds; cost: number }[] = [];
    let len = 0;
    const lengths = points.map((p, i) => i ? distance(p, points[i - 1]) : 0);
    const half = lengths.reduce((a, b) => a + b, 0) / 2;
    for (let i = 1; i < points.length; i++) {
      const n = Math.min(24, Math.max(1, Math.ceil(lengths[i] / 16)));
      for (let j = 0; j < n; j++) {
        const f = (j + .5) / n;
        const r = box(mix(points[i - 1], points[i], f), size);
        candidates.push({ r, cost: Math.abs(len + f * lengths[i] - half) });
      }
      len += lengths[i];
    }
    return candidates.sort((a, b) => a.cost - b.cost).find(c => fits(c.r))?.r;
  }

  route(edge: LayoutEdge, base: EdgePathResult, size?: Size): Drawing {
    const source = this.frames.get(edge.from), target = this.frames.get(edge.to);
    const preferred = edge.label_anchor ?? edge.label_position;
    if (!source || !target || edge.source_group || edge.target_group || edge.style === 'invisible'
      || !edge.geometry_version || (edge.geometry_version === 1 && edge.source_boundary)) return { path: base };
    let points = trace(base.path);
    if (points.length < 2) return { path: base };
    const self = edge.from === edge.to;
    const remember = (path: EdgePathResult, label?: Bounds) => {
      if (this.active) this.tracks.push({ edge, points, label });
      return { path, label: label && { x: label.x + label.width / 2, y: label.y + label.height / 2 } };
    };
    if (!this.active && !self) return { path: base };
    const duplicate = this.tracks.some(t => (t.edge.from === edge.from && t.edge.to === edge.to)
      || (t.edge.from === edge.to && t.edge.to === edge.from));
    const blocked = (p: Point[]) => this.obstacles.some(b =>
      intersects(p, b, b === source || b === target ? -.75 : 4))
      || this.tracks.some(t => t.label && intersects(p, t.label, 2));
    // Caller-specified geometry may deliberately live outside node space.
    // Don't reinterpret a detached custom route as an ordinary graph edge.
    const outOfFrame = (p: Point, b: Bounds) =>
      p.x < b.x - 1 || p.y < b.y - 1 || p.x > b.x + b.width + 1 || p.y > b.y + b.height + 1;
    if ((edge.source_boundary && outOfFrame(edge.source_boundary, this.nodes.get(edge.from)!.bounds))
      || (edge.target_boundary && outOfFrame(edge.target_boundary, this.nodes.get(edge.to)!.bounds))) return { path: base };
    const unrelated = this.obstacles.some(b => b !== source && b !== target && intersects(points, b, 4));
    if (!self && !duplicate && !size && !unrelated && edge.waypoints.length === 2
      && this.frames.size === 2) return remember(base);
    if (this.family === 'architecture' && size && !unrelated && !self) return remember(base, size && preferred ? box(preferred, size) : undefined);
    // A shared fork trunk in step mode carries all branch captions.
    const shared = !edge.start_marker && this.theme.curveStyle === 'step' && !duplicate && edge.waypoints.length === 2
      && Math.abs(points[0].x - points.at(-1)!.x) > 1 && Math.abs(points[0].y - points.at(-1)!.y) > 1
      ? edge.from : undefined;
    const originalLabel = size && this.labelAt(points, size, preferred, shared);
    // Arrow wings can enter the face on acute diagonals even when the
    // shaft clears it. Re-route only a decoration that actually intrudes.
    const markerCutsFrame = (p: Point, direction: number, rect: Bounds) => {
      const wing = (d: number) => ({
        x: p.x - Math.cos(direction + d) * this.theme.arrowSize,
        y: p.y - Math.sin(direction + d) * this.theme.arrowSize,
      });
      return intersects([wing(-Math.PI / 6), p, wing(Math.PI / 6)], rect, .5);
    };
    const cutsTarget = edge.style === 'arrow' && !edge.end_marker
      && markerCutsFrame(base.arrowTip, base.arrowAngle, target);
    if (!self && !duplicate && !cutsTarget && !blocked(points) && (!size || originalLabel)) return remember(base, originalLabel);

    let best: { cost: number; route: Point[]; label?: Bounds } | undefined;
    const clearance = Math.max(24, this.theme.edgeGap + this.theme.arrowSize + 6);
    const consider = (route: Point[]) => {
      const last = route.length - 1;
      let cost = 16 * (last - 1);
      for (let i = 1; i <= last; i++) {
        const d = distance(route[i - 1], route[i]);
        if (d < (i === 1 || i === last ? clearance : 8)) return;
        cost += d;
      }
      if ((best && cost >= best.cost) || blocked(route)) return;
      for (const track of this.tracks) {
        // Penalize shared shafts, not a single point where edges meet.
        for (let i = 1; i < route.length; i++) {
          const p = route[i - 1], q = route[i], x = Math.min(p.x, q.x), y = Math.min(p.y, q.y);
          const rail = { x, y, width: Math.abs(p.x - q.x), height: Math.abs(p.y - q.y) };
          if (!intersects(track.points, rail, 3)) continue;
          const middle = mix(p, q, .5);
          cost += intersects(track.points, box(middle, { width: 8, height: 8 })) ? 180 : 26;
        }
      }
      if (best && cost >= best.cost) return;
      const label = size && this.labelAt(route, size);
      if (size && !label) cost += 5000;
      if (!best || cost < best.cost) best = { cost, route, label };
    };
    const center = (b: Bounds) => ({ x: b.x + b.width / 2, y: b.y + b.height / 2 });
    const a = center(source), z = center(target);
    for (const dim of ['x', 'y'] as const) {
      const across = dim === 'x' ? 'y' : 'x';
      const length = dim === 'x' ? 'width' : 'height';
      for (const side of [1, -1]) {
        const port = { ...a, [dim]: a[dim] + side * source[length] / 2 };
        if (self) {
          for (const turn of [-1, 1]) {
            const end = { ...a, [across]: a[across] + turn * source[dim === 'x' ? 'height' : 'width'] / 2 };
            for (const gap of [clearance + 6, clearance + 32]) {
              const out = { ...port, [dim]: port[dim] + side * gap };
              const back = { ...end, [across]: end[across] + turn * gap };
              consider([port, out, { ...out, [across]: back[across] }, back, end]);
            }
          }
          continue;
        }
        const laneEnd = (sign: number) => ({ ...z, [dim]: z[dim] + sign * target[length] / 2 });
        const dst = laneEnd(side);
        for (const gap of [clearance + 2, clearance + 24, clearance + 48]) {
          const lane = side * Math.max(side * port[dim], side * dst[dim]) + side * gap;
          consider([port, { ...port, [dim]: lane }, { ...dst, [dim]: lane }, dst]);
        }
        // Facing ports: use the clear strip between the two ranks.
        const end = laneEnd(-side);
        if (side * (end[dim] - port[dim]) >= 2 * clearance) {
          const lane = (port[dim] + end[dim]) / 2;
          consider([port, { ...port, [dim]: lane }, { ...end, [dim]: lane }, end]);
        }
        if (side * (z[dim] - port[dim]) > clearance) {
          const near = Math.sign(a[across] - z[across]);
          const to = { ...z, [across]: z[across] + near * target[dim === 'x' ? 'height' : 'width'] / 2 };
          if (near * (a[across] - to[across]) > clearance) consider([port, { ...port, [dim]: z[dim] }, to]);
        }
      }
    }
    // A U or L detour cannot leave a tight column if both horizontal
    // exits are occupied. Bridge two short port stubs through an open
    // inter-rank gutter. Try only the nearest unique gutters per axis.
    if ((!best || (size && !best.label)) && !self) {
      for (const dim of ['x', 'y'] as const) {
        const across = dim === 'x' ? 'y' : 'x';
        const span = dim === 'x' ? 'width' : 'height';
        const breadth = dim === 'x' ? 'height' : 'width';
        const rails = new Set<number>();
        for (const b of this.obstacles) {
          rails.add(b[across] - 8);
          rails.add(b[across] + b[breadth] + 8);
          rails.add(b[across] - 16);
          rails.add(b[across] + b[breadth] + 16);
        }
        const score = (v: number) => Math.abs(v - a[across]) + Math.abs(v - z[across]);
        const ordered = [...rails].sort((u, v) => score(u) - score(v)).slice(0, 30);
        for (const side of [-1, 1]) {
          const start = { ...a, [dim]: a[dim] + side * source[span] / 2 };
          for (const dest of [-1, 1]) {
            const end = { ...z, [dim]: z[dim] + dest * target[span] / 2 };
            for (const gap of [clearance, clearance + 12]) {
              const from = { ...start, [dim]: start[dim] + side * gap };
              const to = { ...end, [dim]: end[dim] + dest * gap };
              if (blocked([start, from]) || blocked([to, end])) continue;
              for (const line of ordered) {
                consider([start, from, { ...from, [across]: line }, { ...to, [across]: line }, to, end]);
              }
            }
          }
        }
      }
    }
    if (!best) return remember(base, originalLabel);
    const { route, label } = best;
    const last = route.length - 1;
    const ends = endpoints(edge, this.theme, route[0], route[last], angle(route[0], route[1]), angle(route[last - 1], route[last]));
    points = [ends.shaftStart, ...route.slice(1, last), ends.pathEnd];
    return remember({ ...ends, path: rounded(points, this.theme) }, label);
  }
}

