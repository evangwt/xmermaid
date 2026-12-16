
import type { LayoutEdge, LayoutResult } from './types/layout';
import type { SourceRange } from './types/diagnostics';

export interface ExplicitGrid {
  range: SourceRange;
  rowGap: number;
  colGap: number;
  cells: Map<string, { row: number; col: number }>;
  error?: string;
}

interface Line {
  text: string;
  start: number;
  line: number;
  indent: number;
}

const property = /^([\w-]+|'[\w-]+'|"[\w-]+")\s*:\s*(.*)$/;

function part(line: Line): [string, string] {
  const match = property.exec(line.text);
  return [match?.[1]?.replace(/^['"]|['"]$/g, '') ?? '', match?.[2]?.trim() ?? ''];
}

function scoped(lines: Line[], owner: Line): Line[] {
  const start = lines.indexOf(owner) + 1;
  const stop = lines.findIndex((l, i) => i >= start && l.indent <= owner.indent);
  const descendants = lines.slice(start, stop < 0 ? undefined : stop);
  const indent = descendants[0]?.indent;
  return descendants.filter(l => l.indent === indent);
}

export function readExplicitGrid(source: string): ExplicitGrid | undefined {
  let offset = 0;
  const lines = source.split('\n').map((raw, i) => {
    const text = raw.trim();
    const indent = raw.length - raw.trimStart().length;
    const result = { text, start: offset + indent, line: i + 1, indent };
    offset += raw.length + 1;
    return result;
  }).filter(l => l.text && !l.text.startsWith('#') && !l.text.startsWith('%%'));
  if (lines[0]?.text !== '---') return undefined;
  const close = lines.findIndex((l, i) => i > 0 && l.text === '---');
  if (close < 0) return undefined;
  const yaml = lines.slice(1, close);
  const base = Math.min(...yaml.map(l => l.indent));
  const config = yaml.find(l => l.indent === base && part(l)[0] === 'config');
  if (!config) return undefined;
  const configEntries = scoped(yaml, config);
  const scalar = configEntries.find(l => part(l)[0] === 'layout');
  const compact = part(config)[1];
  const gridName = /^(?:grid|"grid"|'grid')(?:\s+#.*)?$/;
  const wantsInline = /(?:^|[{,])\s*["']?layout["']?\s*:\s*(?:"grid"|'grid'|grid)(?=\s*[,}])/.test(compact);
  if (!(scalar && gridName.test(part(scalar)[1])) && !wantsInline) return undefined;
  const site = scalar ?? config;
  const range = { startOffset: site.start, endOffset: site.start + site.text.length, startLine: site.line, endLine: site.line, startColumn: site.indent + 1, endColumn: site.indent + site.text.length + 1 };
  const info: ExplicitGrid = { range, rowGap: 50, colGap: 50, cells: new Map() };
  const fail = (error: string) => ({ ...info, error });
  if (wantsInline) return fail('Use a structured grid placement map; inline configuration is not supported.');
  const fields = configEntries.filter(l => part(l)[0] === 'grid');
  const grid = fields[0];
  if (!grid || fields.length !== 1 || part(grid)[1]) return fail('Every node needs an explicit row and column in config.grid.placements.');
  const entries = scoped(yaml, grid);
  const seen = new Set<string>();
  for (const entry of entries) {
    const [key, content] = part(entry);
    if (seen.has(key)) return fail('Duplicate grid field: ' + key);
    seen.add(key);
    if (key === 'rowGap' || key === 'columnGap') {
      const value = content.replace(/\s+#.*$/, '');
      if (!/^\d+(?:\.\d+)?$/.test(value) || !Number.isFinite(Number(value)) || Number(value) > 1000) return fail('Invalid grid spacing: ' + key);
      if (key === 'rowGap') info.rowGap = Number(value); else info.colGap = Number(value);
    } else if (key !== 'placements') {
      return fail('Unsupported grid field: ' + (key || entry.text));
    }
  }
  const placements = entries.find(l => part(l)[0] === 'placements');
  if (!placements || part(placements)[1]) return fail('Every node needs an explicit row and column.');
  for (const entry of scoped(yaml, placements)) {
    const [id, content] = part(entry);
    const record = /^\{(.*)\}(?:\s+#.*)?$/.exec(content);
    if (!id || info.cells.has(id) || !record || id.startsWith('__')) return fail('Invalid or duplicate grid placement for: ' + id);
    const fields = new Map<string, number>();
    for (const field of record[1]!.split(',')) {
      const p = /^\s*(row|column)\s*:\s*([+-]?\d+(?:\.0+)?)\s*$/.exec(field);
      if (!p || fields.has(p[1]!) || !Number.isSafeInteger(Number(p[2]))) return fail('Grid row and column must be unquoted safe integers: ' + id);
      fields.set(p[1]!, Number(p[2]));
    }
    if (fields.size !== 2 || scoped(yaml, entry).length) return fail('Only complete single-cell placement is supported: ' + id);
    info.cells.set(id, { row: fields.get('row')!, col: fields.get('column')! });
  }
  if (!info.cells.size) return fail('Grid placement map is empty.');
  return info;
}

export function placeExplicitGrid(layout: LayoutResult, cfg: ExplicitGrid, padding: number): LayoutResult | string {
  if (!layout.nodes.length || layout.subgraph_boxes?.length || cfg.cells.size !== layout.nodes.length) {
    return 'Grid needs a complete explicit map for flat nodes; nested groups and automatic placement are not supported.';
  }
  const occupied = new Set<string>();
  const rows = new Map<number, number>();
  const cols = new Map<number, number>();
  for (const node of layout.nodes) {
    const cell = cfg.cells.get(node.id);
    if (!cell || node.hidden) return 'No explicit grid placement for node: ' + node.id;
    const key = cell.row + ':' + cell.col;
    if (occupied.has(key)) return 'Shared grid cells are not supported yet: ' + node.id;
    occupied.add(key);
    rows.set(cell.row, Math.max(rows.get(cell.row) ?? 0, node.bounds.height));
    cols.set(cell.col, Math.max(cols.get(cell.col) ?? 0, node.bounds.width));
  }
  function offsets(spans: Map<number, number>, gap: number): Map<number, number> {
    let offset = padding;
    return new Map([...spans.keys()].sort((a,b)=>a-b).map(track => {
      const current = offset;
      offset += spans.get(track)! + gap;
      return [track, current] as const;
    }));
  }
  const top = offsets(rows, cfg.rowGap), left = offsets(cols, cfg.colGap);
  const nodes = layout.nodes.map(node => {
    const cell = cfg.cells.get(node.id)!;
    const { width, height } = node.bounds;
    const x = left.get(cell.col)! + (cols.get(cell.col)! - width) / 2;
    const y = top.get(cell.row)! + (rows.get(cell.row)! - height) / 2;
    return { ...node, bounds: { x, y, width, height }, center: { x: x + width/2, y: y + height/2 }, icon: node.icon && {
      ...node.icon, bounds: { ...node.icon.bounds, x: node.icon.bounds.x + x - node.bounds.x, y: node.icon.bounds.y + y - node.bounds.y },
    } };
  });
  const byId = new Map(nodes.map(n => [n.id, n]));
  const edges: LayoutEdge[] = [];
  for (const old of layout.edges) {
    const from = byId.get(old.from), to = byId.get(old.to);
    if (!from || !to || from === to || old.source_group || old.target_group) return 'Only direct flat grid edges are supported.';
    const f=cfg.cells.get(old.from)!,t=cfg.cells.get(old.to)!;
    if (f.row !== t.row && f.col !== t.col) return 'Diagonal grid routing is not supported: ' + old.from + ' → ' + old.to;
    const blocked = [...cfg.cells].some(([id, c]) => id !== old.from && id !== old.to
      && (f.row === t.row ? c.row === f.row && c.col > Math.min(f.col,t.col) && c.col < Math.max(f.col,t.col)
        : c.col === f.col && c.row > Math.min(f.row,t.row) && c.row < Math.max(f.row,t.row)));
    if (blocked) return 'Grid edge would cross an unrelated cell: ' + old.from + ' → ' + old.to;
    // Discard all stale pre-grid geometry, but never the original relation,
    // cardinalities, styles, direction, or label.
    const { source_boundary, target_boundary, path_end, final_tangent_angle, label_anchor, label_position, ...semantics } = old;
    edges.push({ ...semantics, waypoints: [from.center, to.center], geometry_version: 1 });
  }
  return { ...layout, nodes, edges, dimensions: {
    width: nodes.reduce((last,n)=>Math.max(last,n.bounds.x+n.bounds.width),0)+padding,
    height: nodes.reduce((last,n)=>Math.max(last,n.bounds.y+n.bounds.height),0)+padding,
  } };
}

