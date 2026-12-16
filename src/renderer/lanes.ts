import type { Bounds, LayoutEdge, LayoutNode, Point } from '../types/layout';
import type { RenderTheme } from '../types/theme';
import { computeArrowPlacement, flowOutlinePort, type EdgePathResult } from './edge';

type Size = Pick<Bounds, 'width' | 'height'>;
type Track = { edge: LayoutEdge; points: Point[]; label?: Bounds; arrowTip?: Point; startPort?: Point };
export type BlockContainerObstacle = { id: string; bounds: Bounds; members: Set<string> };
export type Drawing = {
  path: EdgePathResult;
  label?: Point;
  checkSystemShaft?: (paint: (path: string) => void) => void;
};

type SystemShaft = {
  track: Track;
  path: EdgePathResult;
  source: Bounds;
  target: Bounds;
  paint: (path: string) => void;
};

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
  if (n.shape === 'Bar') return b.width < b.height ? box(n.center, { width: b.width, height: b.height }) : box(n.center, { width: b.width, height: 10 });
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
  private readonly systemShafts: SystemShaft[] = [];
  private readonly systemRepairs = new Map<Track, Point[]>();
  private readonly obstacles: Bounds[];
  private readonly frames = new Map<string, Bounds>();
  private readonly active: boolean;

  constructor(private nodes: Map<string, LayoutNode>, private theme: RenderTheme, titles: Bounds[], count: number,
              private readonly family = '', private readonly usecaseSystems: Bounds[] = [],
              private readonly blockContainers: BlockContainerObstacle[] = []) {
    for (const n of nodes.values()) if (!n.hidden) this.frames.set(n.id, paintedBounds(n));
    this.obstacles = [...this.frames.values(), ...titles];
    // Bound the interactive search on very large input; simple geometry and
    // explicit endpoint fixes still apply without an unbounded graph search.
    this.active = count <= 240 && this.obstacles.length <= 240;
  }

  reserve(edge: LayoutEdge, path: EdgePathResult) {
    if (this.active) this.tracks.push({ edge, points: trace(path.path), arrowTip: this.trackedPort(edge, path), startPort: this.trackedStartPort(edge, path) });
  }

  private trackedPort(edge: LayoutEdge, path: EdgePathResult): Point | undefined {
    return edge.style === 'arrow' || this.family === 'requirement' ? path.arrowTip : undefined;
  }

  private trackedStartPort(edge: LayoutEdge, path: EdgePathResult): Point | undefined {
    return this.family === 'requirement' && edge.start_marker ? path.pathStart : undefined;
  }

  fit(svg: SVGSVGElement) {
    // Check repair candidates only once the unrelated baseline tracks exist.
    for (const shaft of this.systemShafts) {
      const fix = this.avoidSystemCrossing(shaft);
      if (!fix) continue;
      shaft.paint(fix.path);
      this.systemRepairs.set(shaft.track, fix.points);
    }
    const w = Number(svg.getAttribute('width')), h = Number(svg.getAttribute('height'));
    let x = 0, y = 0, right = w, bottom = h;
    const pad = 8 + this.theme.arrowSize / 2;
    function extend(p: Point) {
      x = Math.min(x, Math.floor(p.x - pad)); y = Math.min(y, Math.floor(p.y - pad));
      right = Math.max(right, Math.ceil(p.x + pad)); bottom = Math.max(bottom, Math.ceil(p.y + pad));
    }
    for (const repair of this.systemRepairs.values()) repair.forEach(extend);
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

  // Usecase system boxes own their declared members. An edge may cross
  // either endpoint's frame, but that exception does not extend to other
  // systems. Repair only an actual crossing of the already drawn shaft.
  private avoidSystemCrossing({ track, path, source, target }: SystemShaft):
    { path: string; points: Point[] } | undefined {
    const points = track.points;
    if (path.startAngle === undefined || !this.usecaseSystems.length
      || this.obstacles.length > 96 || this.usecaseSystems.length > 32) return;
    const encloses = (a: Bounds, b: Bounds) => a.x <= b.x && a.y <= b.y
      && a.x + a.width >= b.x + b.width && a.y + a.height >= b.y + b.height;
    const unrelated = this.usecaseSystems.filter(b => !encloses(b, source) && !encloses(b, target));
    if (!unrelated.some(b => intersects(points, b, -.75))) return;

    const start = points[0], end = points.at(-1)!;
    const extend = (p: Point, tangent: number, length: number) => ({
      x: p.x + Math.cos(tangent) * length, y: p.y + Math.sin(tangent) * length,
    });
    // When the routed shaft changes, the original arrow markers and their
    // angles still belong to precisely the same ports.
    const a = extend(start, path.startAngle, 12), z = extend(end, path.arrowAngle, -12);
    const railObstacles = [...this.obstacles, ...unrelated];
    const otherTracks = this.tracks.filter(t => t !== track);
    const clear = (route: Point[]) => !railObstacles.some(b =>
      intersects(route, b, b === source || b === target ? -.75 : 7))
      && !otherTracks.some(t => t.label && intersects(route, t.label, 5));
    const sharesShaft = (route: Point[]) => {
      for (let i = 1; i < route.length; i++) {
        const p = route[i-1], q = route[i];
        const along = Math.abs(p.x-q.x) >= Math.abs(p.y-q.y) ? 'x' : 'y';
        const across = along === 'x' ? 'y' : 'x';
        if (Math.abs(p[across]-q[across]) > 1) continue;
        const lo = Math.min(p[along], q[along]), hi = Math.max(p[along], q[along]);
        for (const other of otherTracks) {
          const trace = this.systemRepairs.get(other) ?? other.points;
          let overlap = 0;
          for (let j = 1; j < trace.length; j++) {
            const a = trace[j-1], b = trace[j];
            if (Math.abs(a[across]-b[across]) > 1
              || Math.abs(a[across]-p[across]) >= 4 || Math.abs(b[across]-p[across]) >= 4) continue;
            overlap += Math.max(0, Math.min(hi,Math.max(a[along],b[along])) - Math.max(lo,Math.min(a[along],b[along])));
            if (overlap >= 7) return true;
          }
        }
      }
      return false;
    };
    if (!clear([start, a]) || !clear([z, end])) return;
    const rails = (axis: 'x' | 'y') => {
      const width = axis === 'x' ? 'width' : 'height';
      const near = (n: number) => Math.abs(n - a[axis]) + Math.abs(n - z[axis]);
      return [...new Set([a[axis], z[axis], ...railObstacles.flatMap(b => [
        b[axis] - 10, b[axis] + b[width] + 10,
      ])])].sort((u,v) => near(u) - near(v) || u - v).slice(0, 18);
    };
    let best: { points: Point[]; cost: number } | undefined;
    const consider = (interior: Point[]) => {
      const route = [start, a, ...interior, z, end].filter((p,i,list) => !i || distance(p, list[i-1]) > 1e-6);
      const cost = route.reduce((total,p,i) => total + (i ? distance(route[i-1], p) + 9 : 0), 0);
      if ((best && cost >= best.cost) || !clear(route) || sharesShaft(route)) return;
      best = { points: route, cost };
    };
    for (const x of rails('x')) for (const y of rails('y')) {
      consider([{ x, y: a.y }, { x, y }, { x: z.x, y }]);
      consider([{ x: a.x, y }, { x, y }, { x, y: z.y }]);
    }
    if (!best) return;
    const xy = (p: Point) => p.x + ' ' + p.y;
    const route = best.points;
    let drawing = 'M ' + xy(route[0]);
    for (let i = 1; i < route.length; i++) {
      const [p, next] = [route[i], route[i+1]];
      if (this.theme.curveStyle === 'bezier' && next) {
        const prev = route[i-1];
        const incoming = distance(p, prev), outgoing = distance(p, next);
        // The fillet stays within four units of its corner, inside the
        // seven-unit obstacle clearance proven for the underlying route.
        const r = Math.min(4, incoming / 3, outgoing / 3);
        drawing += ' L ' + xy(mix(p, prev, r/incoming)) + ' Q ' + xy(p) + ' ' + xy(mix(p, next, r/outgoing));
      } else drawing += ' L ' + xy(p);
    }
    return { path: drawing, points: route };
  }

  route(edge: LayoutEdge, base: EdgePathResult, size?: Size): Drawing {
    const from = this.nodes.get(edge.from), to = this.nodes.get(edge.to);
    const hiddenFrom = (this.family === 'flowchart' || this.family === 'state') && from?.hidden ? paintedBounds(from) : undefined;
    const hiddenTo = (this.family === 'flowchart' || this.family === 'state') && to?.hidden ? paintedBounds(to) : undefined;
    const compoundEndpoint = !!(hiddenFrom || hiddenTo);
    const source = this.frames.get(edge.from) ?? hiddenFrom;
    const target = this.frames.get(edge.to) ?? hiddenTo;
    const preferred = edge.label_anchor ?? edge.label_position;
    if (!source || !target || edge.source_group || edge.target_group || edge.style === 'invisible'
      || !edge.geometry_version || ((edge.geometry_version === 1 || edge.geometry_version === 3) && edge.source_boundary)) return { path: base };
    let points = trace(base.path);
    if (points.length < 2) return { path: base };
    const self = edge.from === edge.to;
    const remember = (path: EdgePathResult, label?: Bounds): Drawing => {
      const track = { edge, points, label, arrowTip: this.trackedPort(edge, path), startPort: this.trackedStartPort(edge, path) };
      if (this.active) this.tracks.push(track);
      // The current repair only moves undecorated text-free shafts; a
      // labelled relationship would also need a verified caption position.
      const checkSystemShaft: Drawing['checkSystemShaft'] =
        this.active && !self && !size && this.family === 'usecase' && this.usecaseSystems.length
          ? paint => this.systemShafts.push({ track, path, source, target, paint }) : undefined;
      return { path, label: label && { x: label.x + label.width / 2, y: label.y + label.height / 2 }, checkSystemShaft };
    };
    if (!this.active && !self) return { path: base };
    const duplicate = this.tracks.some(t => (t.edge.from === edge.from && t.edge.to === edge.to)
      || (t.edge.from === edge.to && t.edge.to === edge.from));
    // A group is an obstacle only for the edge leaving or entering it.
    // Else its members must remain free to connect through its painted border.
    const unrelatedContainers = this.blockContainers.length
      ? this.blockContainers
        .filter(c => c.id !== edge.from && c.id !== edge.to && !c.members.has(edge.from) && !c.members.has(edge.to))
        .map(c => c.bounds)
      : [];
    const localObstacles = compoundEndpoint || unrelatedContainers.length
      ? [...this.obstacles, ...[hiddenFrom, hiddenTo].filter((b): b is Bounds => !!b), ...unrelatedContainers]
      : this.obstacles;
    const blocked = (p: Point[]) => localObstacles.some(b =>
      intersects(p, b, b === source || b === target ? -.75 : 4))
      || this.tracks.some(t => t.label && intersects(p, t.label, 2));
    // Caller-specified geometry may deliberately live outside node space.
    // Don't reinterpret a detached custom route as an ordinary graph edge.
    const outOfFrame = (p: Point, b: Bounds) =>
      p.x < b.x - 1 || p.y < b.y - 1 || p.x > b.x + b.width + 1 || p.y > b.y + b.height + 1;
    if ((edge.source_boundary && outOfFrame(edge.source_boundary, this.nodes.get(edge.from)!.bounds))
      || (edge.target_boundary && outOfFrame(edge.target_boundary, this.nodes.get(edge.to)!.bounds))) return { path: base };
    const unrelated = this.obstacles.some(b => b !== source && b !== target && intersects(points, b, compoundEndpoint ? -1 : 4))
      || unrelatedContainers.some(b => intersects(points, b, 4));
    if (!self && !duplicate && !size && !unrelated && edge.waypoints.length === 2
      && this.frames.size === 2) return remember(base);
    if (this.family === 'architecture' && size && !unrelated && !self) return remember(base, size && preferred ? box(preferred, size) : undefined);
    // A shared fork trunk in step mode carries all branch captions.
    const shared = !edge.start_marker && this.theme.curveStyle === 'step' && !duplicate && edge.waypoints.length === 2
      && Math.abs(points[0].x - points.at(-1)!.x) > 1 && Math.abs(points[0].y - points.at(-1)!.y) > 1
      ? edge.from : undefined;
    const originalLabel = size && this.labelAt(points, size, preferred, shared);
    if (compoundEndpoint && !unrelated && !duplicate && (!size || originalLabel)) {
      return remember(base, originalLabel);
    }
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
    const spare = this.theme.arrowSize + 4;
    // A caption identifies one relationship; don't let another arrowhead
    // disappear behind it when the two relationships share a destination.
    const splitTarget = this.family === 'requirement' || (this.family === 'block' && size && edge.style === 'arrow');
    const otherHeads = splitTarget
      ? this.tracks.flatMap(t => {
        const pts: Point[] = [];
        if (t.edge.to === edge.to && t.arrowTip) pts.push(t.arrowTip);
        if (this.family === 'requirement' && t.edge.from === edge.to && t.startPort) pts.push(t.startPort);
        return pts;
      }) : [];
    const otherStarts = this.family === 'requirement' && edge.start_marker
      ? this.tracks.flatMap(t => {
        const pts: Point[] = [];
        if (t.edge.to === edge.from && t.arrowTip) pts.push(t.arrowTip);
        if (t.edge.from === edge.from && t.startPort) pts.push(t.startPort);
        return pts;
      }) : [];
    const occupiedTip = (p: Point) => otherHeads.some(t => distance(t, p) < spare - 0.1);
    const occupiedStart = (p: Point) => otherStarts.some(t => distance(t, p) < spare - 0.1);
    if (!self && !duplicate && !cutsTarget && !occupiedTip(base.arrowTip) && !(base.pathStart && occupiedStart(base.pathStart)) && !blocked(points) && (!size || originalLabel)) {
      return remember(base, originalLabel);
    }

    let best: { cost: number; route: Point[]; label?: Bounds } | undefined;
    const clearance = Math.max(24, this.theme.edgeGap + this.theme.arrowSize + 6);
    const consider = (route: Point[], allowShift = true) => {
      const last = route.length - 1;
      if (otherStarts.length) {
        const startPt = route[0], nextPt = route[1];
        if (occupiedStart(startPt)) {
          const shape = this.nodes.get(edge.from)?.shape;
          if (allowShift && last >= 2 && (shape === 'Rectangle' || shape === 'RoundedRect')) {
            const axis = Math.abs(nextPt.x - startPt.x) < 1e-6 ? 'y' : 'x';
            const across = axis === 'x' ? 'y' : 'x';
            const breadth = across === 'x' ? 'width' : 'height';
            if (Math.abs(route[2][axis] - nextPt[axis]) < 1e-6) {
              for (const offset of [-spare, spare, -2 * spare, 2 * spare]) {
                const coordinate = startPt[across] + offset;
                const rim = this.theme.arrowSize / 2 + this.theme.nodeBorderRadius + 1;
                if (coordinate < source[across] + rim || coordinate > source[across] + source[breadth] - rim) continue;
                consider([{ ...startPt, [across]: coordinate }, { ...nextPt, [across]: coordinate }, ...route.slice(2)], false);
              }
            }
          }
          return;
        }
      }
      if (otherHeads.length) {
        const prev = route[last - 1], tip = route[last];
        const direction = angle(prev, tip);
        const edgePort = this.family === 'requirement' ? tip
          : computeArrowPlacement(tip, direction, this.theme.arrowSize, this.theme.edgeGap, this.theme.arrowStyle).arrowTip;
        if (occupiedTip(edgePort)) {
          const shape = this.nodes.get(edge.to)?.shape;
          // Only shift an axis-aligned port on rectangular faces. The previous
          // leg stays on its perpendicular rail; never skew the last leg
          // into a sibling or move a port off a curved/pointed node.
          if (allowShift && last >= 2 && (shape === 'Rectangle' || shape === 'RoundedRect')) {
            const axis = Math.abs(prev.x - tip.x) < 1e-6 ? 'y' : 'x';
            const across = axis === 'x' ? 'y' : 'x';
            const breadth = across === 'x' ? 'width' : 'height';
            if (Math.abs(route[last - 2][axis] - prev[axis]) < 1e-6) {
              for (const offset of [-spare, spare, -2 * spare, 2 * spare]) {
                const coordinate = tip[across] + offset;
                const rim = this.theme.arrowSize / 2 + this.theme.nodeBorderRadius + 1;
                if (coordinate < target[across] + rim || coordinate > target[across] + target[breadth] - rim) continue;
                consider([...route.slice(0, -2), { ...prev, [across]: coordinate }, { ...tip, [across]: coordinate }], false);
              }
            }
          }
          return;
        }
      }
      let cost = 16 * (last - 1);
      for (let i = 1; i <= last; i++) {
        const d = distance(route[i - 1], route[i]);
        if (d < (i === 1 || i === last ? clearance : 8)) return;
        cost += d;
      }
      if (blocked(route)) return;
      const labelPenalty = size ? 5000 : 0;
      if (best && cost >= best.cost) return;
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
      if (size && !label) cost += labelPenalty;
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
        const labelSpan = size ? (dim === 'x' ? size.width : size.height) : 0;
        const uGaps = [clearance + 2, clearance + 24, clearance + 48];
        if (labelSpan > 0) uGaps.push(clearance + labelSpan / 2 + 24, clearance + labelSpan + 36);
        for (const gap of uGaps) {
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
        const labelAcross = size ? (across === 'x' ? size.width : size.height) : 0;
        let minAcross = Infinity;
        let maxAcross = -Infinity;
        for (const b of localObstacles) {
          minAcross = Math.min(minAcross, b[across]);
          maxAcross = Math.max(maxAcross, b[across] + b[breadth]);
          rails.add(b[across] - 8);
          rails.add(b[across] + b[breadth] + 8);
          rails.add(b[across] - 16);
          rails.add(b[across] + b[breadth] + 16);
          if (labelAcross > 0) {
            rails.add(b[across] - labelAcross / 2 - 6);
            rails.add(b[across] + b[breadth] + labelAcross / 2 + 6);
          }
        }
        if (labelAcross > 0 && Number.isFinite(minAcross) && Number.isFinite(maxAcross)) {
          rails.add(minAcross - labelAcross / 2 - 12);
          rails.add(maxAcross + labelAcross / 2 + 12);
        }
        const score = (v: number) => Math.abs(v - a[across]) + Math.abs(v - z[across]);
        const outerRails = labelAcross > 0 && Number.isFinite(minAcross) && Number.isFinite(maxAcross)
          ? [minAcross - labelAcross / 2 - 12, maxAcross + labelAcross / 2 + 12] : [];
        const ordered = [...new Set([
          ...[...rails].sort((u, v) => score(u) - score(v)).slice(0, 30),
          ...outerRails,
        ])];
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
    const resolvedLabel = label ?? (size ? this.fallbackLabelOnRoute(route, size) : undefined);
    const last = route.length - 1;
    // Search against the conservative rectangular obstacles, then attach
    // the chosen straight stubs to the actual polygon contour.
    const sourcePort = flowOutlinePort(source, this.nodes.get(edge.from)?.shape, route[0]);
    const targetPort = flowOutlinePort(target, this.nodes.get(edge.to)?.shape, route[last]);
    const ends = endpoints(edge, this.theme, sourcePort, targetPort, angle(sourcePort, route[1]), angle(route[last - 1], targetPort));
    points = [ends.shaftStart, ...route.slice(1, last), ends.pathEnd];
    return remember({ ...ends, path: rounded(points, this.theme) }, resolvedLabel);
  }

  private fallbackLabelOnRoute(route: Point[], size: Size): Bounds | undefined {
    let best: { r: Bounds; penalty: number } | undefined;
    let total = 0;
    const lengths = route.map((p, i) => (i ? distance(p, route[i - 1]) : 0));
    const half = lengths.reduce((a, b) => a + b, 0) / 2;
    for (let i = 1; i < route.length; i++) {
      const samples = Math.min(24, Math.max(1, Math.ceil(lengths[i] / 16)));
      for (let j = 0; j < samples; j++) {
        const f = (j + 0.5) / samples;
        const r = box(mix(route[i - 1], route[i], f), size);
        let overlapArea = 0;
        for (const obstacle of this.obstacles) {
          const ox = Math.max(0, Math.min(r.x + r.width, obstacle.x + obstacle.width) - Math.max(r.x, obstacle.x));
          const oy = Math.max(0, Math.min(r.y + r.height, obstacle.y + obstacle.height) - Math.max(r.y, obstacle.y));
          overlapArea += ox * oy;
        }
        const penalty = overlapArea * 100 + Math.abs(total + f * lengths[i] - half);
        if (!best || penalty < best.penalty) best = { r, penalty };
      }
      total += lengths[i];
    }
    return best?.r;
  }
}

