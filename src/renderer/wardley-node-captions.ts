import type { Bounds, Point } from '../types/layout';

export interface PositionedWardleyCaption {
  location: Point;
  align: 'start' | 'middle' | 'end';
  bounds: Bounds;
}

export function wardleyOffsetCaption(
  center: Point, offset: Point, width: number, rowCount: number, font: number,
): PositionedWardleyCaption {
  const location = { x: center.x + offset.x, y: center.y + offset.y };
  const align = offset.x < -8 ? 'end' : offset.x > 8 ? 'start' : 'middle';
  const x = location.x - (align === 'end' ? width : align === 'middle' ? width / 2 : 0);
  const stack = (Math.max(1, rowCount) - 1) * font * .6;
  return { location, align, bounds: { x: x - 6, y: location.y - stack - font - 3,
    width: width + 12, height: stack * 2 + font * 1.35 + 6 } };
}

export function wardleyCaptionViewport(width: number, height: number, captions: Bounds[]): Bounds {
  let left = 0, top = 0, right = width, bottom = height;
  for (const b of captions) {
    left = Math.min(left, b.x - 8); top = Math.min(top, b.y - 8);
    right = Math.max(right, b.x + b.width + 8); bottom = Math.max(bottom, b.y + b.height + 8);
  }
  return { x: left, y: top, width: right - left, height: bottom - top };
}

export function wardleyCaptionIntersects(a: Bounds, b: Bounds): boolean {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}
