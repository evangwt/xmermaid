import type { DirectoryTreeLayout } from '../types/layout';
import type { RenderTheme } from '../types/theme';

const NS = 'http://www.w3.org/2000/svg';
const DIR_ICON = 'M1.5 12.5V3h4.1L7.3 5H14v7.5z';
const FILE_ICON = 'M3 1h6l4 4v9H3z M9 1v4h4';

function element<K extends keyof SVGElementTagNameMap>(
  tag: K, attrs: Record<string, string | number>,
): SVGElementTagNameMap[K] {
  const node = document.createElementNS(NS, tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  return node;
}

export function renderDirectoryTree(
  svg: SVGSVGElement, tree: DirectoryTreeLayout, theme: RenderTheme,
  measure: (text: string, size: number, weight: number) => number,
  wrap: (text: string, width: number, measure: (text: string) => number) => string[],
): void {
  const side = 24, indent = 24;
  const size = Math.max(14, theme.fontSize), pitch = size + 6;
  const paintWidth = (text: string, fontSize: number, weight: number) =>
    Math.max(measure(text, fontSize, weight), Array.from(text).length * fontSize * .51) * 1.09;

  const text = (className: string, value: string, x: number, y: number,
                fontSize: number, weight: number, italic = false) => {
    const node = element('text', { class: className, x, y, fill: italic ? theme.colors.edgeLabel : theme.colors.nodeText,
      'font-family': theme.fontFamily, 'font-size': fontSize, 'font-weight': weight,
      'font-style': italic ? 'italic' : 'normal', 'xml:space': 'preserve' });
    node.textContent = value;
    return node;
  };
  const group = element('g', { class: 'directory-tree' });
  const branches = element('g', { class: 'directory-tree-branches', stroke: theme.colors.edgeStroke,
    opacity: .62, 'stroke-width': 1.2, 'stroke-linecap': 'round', fill: 'none' });
  const rows = element('g', { class: 'directory-tree-rows' });
  group.append(branches, rows);
  let y = side, right = 252;
  if (tree.title) {
    const titleWidth = (s: string) => paintWidth(s, size + 3, 650);
    for (const line of wrap(tree.title, 490, titleWidth)) {
      rows.append(text('directory-tree-title', line, side, y + size + 3, size + 3, 650));
      y += pitch + 2;
      right = Math.max(right, side + titleWidth(line));
    }
    y += 10;
  }
  const positions: { depth: number; x: number; end: number }[] = [];
  const ends = new Map<number, number>();
  for (const [index, row] of tree.rows.entries()) {
    const parent = row.parent === null ? undefined : positions[row.parent];
    const depth = parent ? parent.depth + 1 : 0;
    const x = side + depth * indent;
    const nameX = x + (row.icon ? 20 : 0);
    const weight = row.directory ? 650 : 400;
    const nameWidth = (s: string) => paintWidth(s, size, weight);
    const noteSize = Math.max(12, size - 1);
    const noteWidth = (s: string) => paintWidth(s, noteSize, 400);
    const name = wrap(row.label, 342, nameWidth);
    const note = row.description ? wrap(row.description, 330, noteWidth) : [];
    const inline = name.length === 1 && note.length === 1
      && nameWidth(name[0]!) + 16 + noteWidth(note[0]!) <= 440;
    const noteX = inline ? nameX + nameWidth(name[0]!) + 16 : nameX;
    const lineCount = name.length + (inline ? 0 : note.length);
    const rowHeight = 8 + pitch * lineCount;
    const center = y + 4 + pitch / 2;
    positions.push({ depth, x, end: y + rowHeight });
    const rowRight = Math.max(
      nameX + Math.max(...name.map(nameWidth)), noteX + (note.length ? Math.max(...note.map(noteWidth)) : 0),
    );
    right = Math.max(right, rowRight);
    const item = element('g', { class: 'directory-tree-row', 'data-row': index, 'data-depth': depth,
      'data-parent': row.parent ?? '', 'data-directory': String(row.directory) });
    if (row.highlight) {
      item.append(element('rect', { class: 'directory-tree-highlight', x: x - 3, y: y + 1, width: rowRight - x + 11,
        height: rowHeight - 2, rx: 5, fill: theme.colors.nodeStroke, 'fill-opacity': .12 }));
      right = Math.max(right, rowRight + 8);
    }
    if (row.icon) {
      item.append(element('path', { class: 'directory-tree-icon', 'data-icon': row.icon,
        d: row.icon === 'folder' ? DIR_ICON : FILE_ICON, transform: `translate(${x},${center - 7.5})`,
        stroke: theme.colors.nodeText, 'stroke-width': 1.15, 'stroke-linejoin': 'round', fill: 'none' }));
    }
    const baseline = center + size * .33;
    name.forEach((line, k) => item.append(text('directory-tree-name', line, nameX, baseline + k * pitch, size, weight)));
    note.forEach((line, k) => item.append(text('directory-tree-description', line, noteX,
      baseline + (inline ? 0 : (name.length + k) * pitch), noteSize, 400, true)));
    rows.append(item);
    if (parent && row.parent !== null) {
      const trunk = parent.x + 6;
      branches.append(element('path', { class: 'directory-tree-branch', 'data-parent': row.parent, 'data-row': index,
        d: `M ${trunk} ${center} H ${x - 4}` }));
      ends.set(row.parent, center);
    }
    y += rowHeight;
  }
  for (const [index, end] of ends) {
    const parent = positions[index]!;
    const x = parent.x + 6;
    branches.append(element('path', { class: 'directory-tree-trunk', 'data-parent': index,
      d: `M ${x} ${parent.end - 1} V ${end}` }));
  }
  const width = Math.ceil(right + side), height = Math.ceil(y + side);
  svg.setAttribute('width', String(width));
  svg.setAttribute('height', String(height));
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  svg.append(group);
}
