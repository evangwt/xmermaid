import type { BlockLayout, LayoutEdge, LayoutNode } from '../types/layout';
import type { RenderTheme } from '../types/theme';
import { computeArrowPlacement, type EdgePathResult } from './edge';

// A plain Block cell may have just 20 px of breathing space. Cutting the
// normal gap from both ends can leave the shaft pointing back at its source.
// Only redraw *entire* unambiguous groups of adjacent sibling links.
export function shortBlockPaths(
  blocks: BlockLayout[],
  edges: LayoutEdge[],
  nodes: Map<string, LayoutNode>,
  theme: RenderTheme,
): Map<number, EdgePathResult> {
  const paths = new Map<number, EdgePathResult>();
  const siblings = new Map<string, BlockLayout[] | null>();
  function collect(cells: BlockLayout[]): void {
    for (const b of cells) {
      siblings.set(b.id, siblings.has(b.id) || b.children?.length ? null : cells);
      if (b.children?.length) collect(b.children);
    }
  }
  collect(blocks);
  const pairs = new Map<string, number[]>();
  edges.forEach(({from, to}, index) => {
    if (from === to || !siblings.get(from) || siblings.get(from) !== siblings.get(to)) return;
    const key = JSON.stringify(from < to ? [from, to] : [to, from]);
    const indices = pairs.get(key) ?? [];
    indices.push(index);
    pairs.set(key, indices);
  });

  const size = theme.arrowSize;
  const gap = theme.edgeGap;
  if (!(size > 0 && gap >= 0 && Number.isFinite(gap))) return paths;
  const axial = ['cross', 'circle'].includes(theme.arrowStyle) ? size : size * Math.cos(Math.PI / 6);
  for (const indices of pairs.values()) {
    if (indices.length > 2 || !indices.every(index => {
      const e = edges[index];
      return e.style === 'arrow' && !e.label && !e.label_lines?.length &&
        !e.label_position && !e.label_anchor && !e.end_marker && !e.start_marker &&
        !e.source_boundary && !e.target_boundary && !e.path_end &&
        !e.source_group && !e.target_group && !e.stroke_width && !e.stroke_dasharray &&
        e.geometry_version !== 2 && e.waypoints.length === 2 &&
        [e.from, e.to].every((id, i) => {
          const c = nodes.get(id)?.center;
          return c && c.x === e.waypoints[i].x && c.y === e.waypoints[i].y;
        });
    })) continue;

    const first = edges[indices[0]];
    const a = nodes.get(first.from)!;
    const b = nodes.get(first.to)!;
    const vertical = a.center.x === b.center.x;
    if (!vertical && a.center.y !== b.center.y) continue;
    const main = vertical ? 'y' : 'x';
    const side = vertical ? 'x' : 'y';
    const length = vertical ? 'height' : 'width';
    const span = vertical ? 'width' : 'height';
    const distance = Math.abs(a.center[main] - b.center[main])
      - (a.bounds[length] + b.bounds[length]) / 2;
    // The parser's adjacent leaves are separated by exactly one grid gap.
    if (Math.abs(distance - 20) > 1e-6 || distance < axial + 6) continue;
    const offset = indices.length === 2 ? (size + 4) / 2 : 0;
    if (offset + size / 2 + 3 > Math.min(a.bounds[span], b.bounds[span]) / 2) continue;
    const margin = Math.min(gap, (distance - axial - 4) / 2);
    if (!offset && margin === gap) continue;

    indices.forEach((index, lane) => {
      const source = nodes.get(edges[index].from)!;
      const target = nodes.get(edges[index].to)!;
      const direction = Math.sign(target.center[main] - source.center[main]);
      const at = source.center[side] + (lane === 0 ? -offset : offset);
      const point = (v: number) => vertical ? { x: at, y: v } : { x: v, y: at };
      const start = point(source.center[main] + direction * (source.bounds[length] / 2 + margin));
      const end = point(target.center[main] - direction * target.bounds[length] / 2);
      const angle = Math.atan2(end.y - start.y, end.x - start.x);
      const marker = computeArrowPlacement(end, angle, size, margin, theme.arrowStyle);
      paths.set(index, {
        ...marker, arrowAngle: angle, startAngle: angle, pathStart: start,
        path: 'M ' + start.x + ' ' + start.y + ' L ' + marker.pathEnd.x + ' ' + marker.pathEnd.y,
      });
    });
  }
  return paths;
}
