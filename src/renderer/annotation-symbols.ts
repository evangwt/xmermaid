import type { Bounds, NodeShape, Point } from '../types/layout';

export function braceCaption(shape: NodeShape, center: Point): Point {
  if (shape === 'BraceLeft') return { ...center, x: center.x + 9 };
  if (shape === 'BraceRight') return { ...center, x: center.x - 9 };
  return center;
}

export function braceStroke(b: Bounds, side: 'left' | 'right'): string {
  const sign = side === 'left' ? 1 : -1;
  const tip = side === 'left' ? b.x : b.x + b.width;
  const shoulder = tip + sign * 12;
  const stem = tip + sign * 6;
  const top = b.y + 1, bottom = b.y + b.height - 1, mid = b.y + b.height / 2;
  return `M ${shoulder} ${top} Q ${stem} ${top} ${stem} ${top + 7}
L ${stem} ${mid - 7} Q ${stem} ${mid} ${tip} ${mid}
Q ${stem} ${mid} ${stem} ${mid + 7} L ${stem} ${bottom - 7}
Q ${stem} ${bottom} ${shoulder} ${bottom}`;
}

// Keep this silhouette in sync with the WASM port calculation.
export function boltOutline(b: Bounds): Point[] {
  return [[1, 0], [0, .57], [.6, .57], [0, 1], [1, .43], [.4, .43]]
    .map(([u, v]) => ({ x: b.x + u * b.width, y: b.y + v * b.height }));
}
