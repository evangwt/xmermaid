
import type { Bounds, Point, VennSetLayout } from '../types/layout';

const CLEARANCE = 4;
const STEP = 4;

export function vennRegionLabel(
  sets: readonly VennSetLayout[],
  members: readonly string[],
  width: number,
  height: number,
  preferred: Point,
  occupied: readonly Bounds[],
): Bounds | undefined {
  const includes = new Set(members);
  const wanted = sets.filter(s => includes.has(s.id));
  if (!wanted.length || !Number.isFinite(width + height) || width <= 0 || height <= 0) return undefined;
  const rx = width / 2;
  const ry = height / 2;
  const left = Math.max(...wanted.map(s => s.center.x - s.radius)) + rx + CLEARANCE;
  const right = Math.min(...wanted.map(s => s.center.x + s.radius)) - rx - CLEARANCE;
  const top = Math.max(...wanted.map(s => s.center.y - s.radius)) + ry + CLEARANCE;
  const bottom = Math.min(...wanted.map(s => s.center.y + s.radius)) - ry - CLEARANCE;
  if (![left, right, top, bottom].every(Number.isFinite) || left > right || top > bottom) return undefined;
  let best: Bounds | undefined;
  let bestScore = -Infinity;
  // Search only the intersection's bounding box. All four label corners must
  // fit in member circles; the nearest point of the box must miss every other.
  const test = (x: number, y: number): void => {
    const box = { x: x - rx, y: y - ry, width, height };
    if (occupied.some(b => box.x < b.x + b.width + CLEARANCE && box.x + width + CLEARANCE > b.x
      && box.y < b.y + b.height + CLEARANCE && box.y + height + CLEARANCE > b.y)) return;
    let clearance = Infinity;
    for (const s of sets) {
      const dx = Math.abs(x - s.center.x), dy = Math.abs(y - s.center.y);
      const distance = includes.has(s.id)
        ? s.radius - Math.hypot(dx + rx, dy + ry)
        : Math.hypot(Math.max(0, dx - rx), Math.max(0, dy - ry)) - s.radius;
      if (distance < CLEARANCE) return;
      clearance = Math.min(clearance, distance);
    }
    const score = clearance - 0.11 * Math.hypot(x - preferred.x, y - preferred.y);
    if (score > bestScore) { best = box; bestScore = score; }
  };
  test(preferred.x, preferred.y);
  for (let y = top; y <= bottom; y += STEP) {
    for (let x = left; x <= right; x += STEP) test(x, y);
  }
  return best;
}

