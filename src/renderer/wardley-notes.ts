import type { Bounds, Point } from '../types/layout';
import { wardleyCaptionIntersects } from './wardley-node-captions';
import { wardleySegmentIntersects, type WardleySegment } from './wardley-links';

type NoteSize = { position: Point; width: number; height: number };
interface NotePlacement { box: Bounds; badge?: Bounds; guide?: WardleySegment; }
const moved = (at: Point, x: number, y: number): Point => ({ x: at.x + x, y: at.y + y });
const inset = (b: Bounds, pad: number): Bounds => ({ x: b.x - pad, y: b.y - pad, width: b.width + 2 * pad, height: b.height + 2 * pad });
const contains = (b: Bounds, a: Bounds) => a.x >= b.x && a.y >= b.y && a.x + a.width <= b.x + b.width && a.y + a.height <= b.y + b.height;
const closest = (b: Bounds, p: Point) => ({ x: Math.max(b.x, Math.min(p.x, b.x + b.width)), y: Math.max(b.y, Math.min(p.y, b.y + b.height)) });
const around = (p: Point, radius: number): Bounds => ({ x: p.x - radius, y: p.y - radius, width: radius * 2, height: radius * 2 });
const directions = [[1,-1],[1,1],[-1,-1],[-1,1],[0,-1],[0,1],[1,0],[-1,0]] as const;

function cross(a: WardleySegment, b: WardleySegment): boolean {
  const side = (p: Point, q: Point, r: Point) => (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
  const ap = side(a.from, a.to, b.from), aq = side(a.from, a.to, b.to);
  const bp = side(b.from, b.to, a.from), bq = side(b.from, b.to, a.to);
  return ap * aq < 0 && bp * bq < 0;
}

/** Authored pins do not move. Give a crowded pin a numbered caption outside the plot. */
export function placeWardleyNotes(
  notes: NoteSize[], plot: Bounds, obstacles: Bounds[], edges: WardleySegment[], canvasHeight: number,
): NotePlacement[] {
  const reserved = [...obstacles];
  const guides = [...edges];
  const pins = notes.map(n => around(n.position, 5));
  let marginY = canvasHeight + 12;
  return notes.map(({ position, width, height }, index) => {
    const samePin = pins.some((pin, i) => i !== index && contains(pin, around(position, 0)));
    const roomy = (box: Bounds) => !reserved.some(other => wardleyCaptionIntersects(inset(box, 3), other)) &&
      !pins.some(other => wardleyCaptionIntersects(inset(box, 2), other)) &&
      !guides.some(edge => wardleySegmentIntersects(edge, inset(box, 3)));
    if (!samePin && !obstacles.some(o => contains(o, around(position, 0)))) {
      for (const space of [12, 25, 42]) for (const [dx, dy] of directions) {
        const corner = moved(position, dx ? (dx < 0 ? -width - space : space) : -width / 2,
          dy ? (dy < 0 ? -height - space : space) : -height / 2);
        const box = { ...corner, width, height };
        if (!contains(inset(plot, -5), box) || !roomy(box)) continue;
        const guide = { from: position, to: closest(box, position) };
        if (reserved.some(o => wardleySegmentIntersects(guide, o)) || guides.some(other => cross(guide, other))) continue;
        reserved.push(box);guides.push(guide);
        return { box, guide };
      }
    }
    const badgeW = Math.max(25, String(index + 1).length * 7 + 17), badgeH = 15;
    let badge: Bounds | undefined;
    for (const space of [8, 16, 28, 46, 68, 105]) {
      for (const [dx, dy] of directions) {
        const p = moved(position, dx ? (dx < 0 ? -badgeW - space : space) : -badgeW / 2,
          dy ? (dy < 0 ? -badgeH - space : space) : -badgeH / 2);
        const box = { ...p, width: badgeW, height: badgeH };
        if (contains(inset(plot, -2), box) && roomy(box)) { badge = box; break; }
      }
      if (badge) break;
    }
    // If even a tiny badge cannot fit, keep label and exact coordinates in the
    // margin rather than covering unrelated data. The pin remains in the plot.
    if (badge) reserved.push(badge);
    const box = { x: plot.x, y: marginY, width: width + badgeW + 2, height };
    marginY += height + 9;
    return { box, badge };
  });
}
