import type { Bounds, Point } from '../types/layout';

export interface WardleySegment { from: Point; to: Point }
export interface WardleyLabelPosition { bounds: Bounds; origin: Point; leader?: WardleySegment }

/** Keep the same ports; only shorten the two heads on a positive, usable short span. */
export function compactWardleyDualArrows(ports: WardleySegment, centers: WardleySegment): boolean {
  const cx = centers.to.x - centers.from.x, cy = centers.to.y - centers.from.y;
  const distance = Math.hypot(cx, cy);
  if (!distance) return false;
  const dx = ports.to.x - ports.from.x, dy = ports.to.y - ports.from.y;
  const span = (cx * dx + cy * dy) / distance;
  return span >= 14 && span < 24;
}

function overlaps(a: Bounds, b: Bounds): boolean {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

export function wardleySegmentIntersects({ from, to }: WardleySegment, rect: Bounds): boolean {
  let begin = 0, end = 1;
  const dx = to.x - from.x, dy = to.y - from.y;
  const planes = [[-dx, from.x - rect.x], [dx, rect.x + rect.width - from.x],
    [-dy, from.y - rect.y], [dy, rect.y + rect.height - from.y]];
  for (const [p, q] of planes) {
    if (p === 0) {
      if (q < 0) return false;
    } else if (p < 0) begin = Math.max(begin, q / p);
    else end = Math.min(end, q / p);
    if (begin > end) return false;
  }
  return true;
}

export function placeWardleyLinkLabel(
  segment: WardleySegment, size: { width: number; height: number }, plot: Bounds,
  obstacles: Bounds[], otherLinks: WardleySegment[],
): WardleyLabelPosition | undefined {
  const { from, to } = segment, { width, height } = size;
  const dx = to.x - from.x, dy = to.y - from.y, length = Math.hypot(dx, dy);
  if (length < 10) return undefined;
  let nx = -dy / length, ny = dx / length;
  if (ny > 0 || (ny === 0 && nx < 0)) { nx = -nx; ny = -ny; }
  const clearance = Math.abs(nx) * width / 2 + Math.abs(ny) * height / 2 + 5;
  for (const extra of [0, 10, 20]) for (const fraction of [.5, .37, .63, .25, .75]) for (const side of [1, -1]) {
    const origin = { x: from.x + fraction * dx, y: from.y + fraction * dy };
    const distance = (clearance + extra) * side;
    const center = { x: origin.x + nx * distance, y: origin.y + ny * distance };
    const bounds = { x: center.x - width / 2, y: center.y - height / 2, width, height };
    if (bounds.x < plot.x + 5 || bounds.y < plot.y + 5 || bounds.x + width > plot.x + plot.width - 5
      || bounds.y + height > plot.y + plot.height - 5) continue;
    const margin = { x: bounds.x - 3, y: bounds.y - 3, width: width + 6, height: height + 6 };
    if (obstacles.some(box => overlaps(box, margin)) || otherLinks.some(line => wardleySegmentIntersects(line, margin))) continue;
    const target = { x: Math.min(bounds.x + width, Math.max(bounds.x, origin.x)),
      y: Math.min(bounds.y + height, Math.max(bounds.y, origin.y)) };
    const leader = Math.hypot(target.x - origin.x, target.y - origin.y) > 13 ? { from: origin, to: target } : undefined;
    if (leader && (obstacles.some(box => wardleySegmentIntersects(leader, box)) || otherLinks.some(line => wardleySegmentIntersects(leader, lineBounds(line))))) continue;
    return { bounds, origin, leader };
  }
  return undefined;
}

function lineBounds(line: WardleySegment): Bounds {
  return { x: Math.min(line.from.x, line.to.x), y: Math.min(line.from.y, line.to.y),
    width: Math.abs(line.from.x - line.to.x), height: Math.abs(line.from.y - line.to.y) };
}
