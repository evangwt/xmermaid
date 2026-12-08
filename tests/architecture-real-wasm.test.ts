import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import { icons as fontAwesome } from '@iconify-json/fa';
import initWasmPackage, {
  get_diagram_type as getDiagramType,
  parse_dsl as parseDsl,
  render_with_config as renderWithConfig,
} from '../pkg/xmermaid_wasm.js';
import * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';
import { detectUnsupportedFeatures } from '../src/support';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
});

interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

type Icon = { kind: 'glyph'; name: string; bounds: Rect } | { kind: 'text'; text: string; bounds: Rect };

interface Layout {
  nodes: (Rect & {
    id: string;
    bounds: Rect;
    label: string;
    shape: string;
    style?: { stroke_dasharray?: string };
    icon?: Icon;
  })[];
  edges: {
    from: string;
    to: string;
    style: string;
    start_marker?: string;
    label?: string;
    label_anchor?: Point;
    source_group?: boolean;
    target_group?: boolean;
  }[];
  subgraph_boxes?: (Rect & { id: string; label: string; icon?: Icon })[];
  dimensions: { width: number; height: number };
  acc_title?: string;
}

interface Point {
  x: number;
  y: number;
}

const layoutFor = (source: string): Layout => renderWithConfig(source, null) as Layout;
const nodeOf = (layout: Layout, id: string) => layout.nodes.find(node => node.id === id)!;
const lines = (...lines: string[]) => lines.join('\n');
const number = (value: string | null | undefined): number => Number(value);
const inside = (outer: Rect, inner: Rect) => inner.x >= outer.x && inner.y >= outer.y
  && inner.x + inner.width <= outer.x + outer.width && inner.y + inner.height <= outer.y + outer.height;
/** The box the layout reports for a group, flattened to its bounds. */
const boxOf = (layout: Layout, id: string) => {
  const box = layout.subgraph_boxes?.find(candidate => candidate.id === id);
  return box && { ...box, ...box.bounds };
};
/** The first point of an SVG path, as the renderer writes `M x y`. */
const pathStart = (path: string): Point => {
  const match = /^M (\S+) (\S+)/.exec(path);
  if (!match) throw new Error(`not a path: ${path}`);
  return { x: number(match[1]), y: number(match[2]) };
};
/** Every coordinate of an element's points, flattened. */
const coordinates = (element: Element): number[] =>
  (element.getAttribute('points') ?? '').split(/[ ,]+/).filter(Boolean).map(Number);
const edgesOf = (svg: SVGSVGElement) => [...svg.querySelectorAll('g.edge')];

async function render(source: string): Promise<SVGSVGElement> {
  const renderer = new XMermaid({ container: document.createElement('div') });
  const result = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });
  return result.svg;
}

const withEveryIcon = lines(
  'architecture-beta',
  '  service db(database)[Database]',
  '  service api(server)[API]',
  '  service drive(disk)[Disk]',
  '  service net(internet)[Internet]',
  '  service cloud(cloud)[Cloud]',
  '  service lambda(logos:aws-lambda)[Lambda]',
  '  service x(whatever)[Unknown]',
  '  db:R --> L:api',
);

/** The drawing shapes inside the glyph of a tile, as `tag:data`. */
function drawn(svg: SVGSVGElement, name: string): (string | null)[] {
  const glyph = svg.querySelector(`g.icon-tile[data-icon="${name}"] svg`);
  if (!glyph) return [];
  return [...glyph.querySelectorAll('path, ellipse, circle, line, rect, polygon')]
    .map(shape => `${shape.tagName.toLowerCase()}:${shape.getAttribute('d') ?? shape.getAttribute('cx')}`);
}

/** Every drawing shape of a glyph body, as `drawn` spells them. */
function glyphShapes(name: string): (string | null)[] {
  const body = fontAwesome.icons[name as 'globe']!.body;
  return [...body.matchAll(/<(path|ellipse|circle|line|rect|polygon)\b[^>]*?(?:d="([^"]+)"|cx="([^"]+)")/g)]
    .map(([, tag, d, cx]) => `${tag}:${d ?? cx}`);
}

describe('Architecture Diagram real WASM contract', () => {
  it('parses, identifies, and lays out declared services with direct relationships', () => {
    const source = 'architecture-beta\n  service db(database)[Database]\n  service api(server)[API]\n  db:R --> L:api';
    const astJson = parseDsl(source);
    const ast = JSON.parse(astJson);
    const layout = renderWithConfig(source, null) as {
      nodes: { id: string; label: string }[];
      edges: { from: string; to: string; style: string }[];
    };

    expect(ast).toMatchObject({ type: 'architecture', services: [{ id: 'db' }, { id: 'api' }] });
    expect(getDiagramType(astJson)).toBe('architecture');
    expect(layout.nodes).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: 'db', label: 'Database' }),
      expect.objectContaining({ id: 'api', label: 'API' }),
    ]));
    expect(layout.edges).toEqual([expect.objectContaining({ from: 'db', to: 'api', style: 'arrow' })]);
  });

  it('records align hints and places group junctions inside their container', () => {
    const source = [
      'architecture-beta',
      '  group g(cloud)[Group]',
      '  junction j in g',
      '  service a(server)[A] in g',
      '  service b(server)[B]',
      '  align row a j',
      '  a:R --> L:j',
    ].join('\n');
    const astJson = parseDsl(source);
    const ast = JSON.parse(astJson) as {
      alignments: { direction: string; members: string[] }[];
      junctions: { id: string; group?: string }[];
    };
    expect(ast.alignments).toEqual([{ direction: 'row', members: ['a', 'j'] }]);
    expect(ast.junctions).toEqual([{ id: 'j', group: 'g' }]);

    const layout = renderWithConfig(source, null) as {
      nodes: { id: string }[];
      subgraph_boxes?: { id: string; label: string }[];
    };
    // The junction and the service share one container box.
    expect(layout.subgraph_boxes).toEqual([
      expect.objectContaining({ id: 'g', label: 'Group' }),
    ]);
    expect(layout.nodes.map(node => node.id).sort()).toEqual(['a', 'b', 'j']);
  });

  it('parses optional icons, icon text, quoted titles, and nested groups', () => {
    const ast = JSON.parse(parseDsl(lines(
      'architecture-beta',
      '  group outer(cloud)[Outer]',
      '  group inner[Inner] in outer',
      '  service a(server)',
      '  service b "DB"[Database] in inner',
      '  service c[Just a title]',
      '  service d(server)["API (public)"] in outer',
      '  a:R --> L:b',
    )));

    expect(ast.groups).toEqual([
      { id: 'outer', icon: 'cloud', label: 'Outer' },
      { id: 'inner', label: 'Inner', group: 'outer' },
    ]);
    expect(ast.services).toEqual([
      { id: 'a', icon: 'server', label: '' },
      { id: 'b', icon_text: 'DB', label: 'Database', group: 'inner' },
      { id: 'c', label: 'Just a title' },
      { id: 'd', icon: 'server', label: 'API (public)', group: 'outer' },
    ]);
  });

  it('gives every service icon a 28 pixel tile the caption is centered under', () => {
    const layout = layoutFor(withEveryIcon);
    const viewBox = { x: 0, y: 0, width: layout.dimensions.width, height: layout.dimensions.height };

    for (const id of ['db', 'api', 'drive', 'net', 'cloud', 'lambda', 'x']) {
      const node = nodeOf(layout, id);
      const { x, y, width, height } = node.bounds;
      expect(node.icon?.kind, id).toBe('glyph');
      expect(node.icon?.bounds.width, id).toBe(28);
      expect(node.icon?.bounds.height, id).toBe(28);
      // Centered on the node, starting one label padding below its top.
      expect(node.icon!.bounds.x + 14, id).toBeCloseTo(x + width / 2, 6);
      expect(inside(node.bounds, node.icon!.bounds), id).toBe(true);
      expect(inside(viewBox, node.bounds), `${id} inside the viewport`).toBe(true);
      // 10 + 28 + 10 + 14 + 10 for a one-line caption.
      expect(height, id).toBeCloseTo(node.shape === 'Cylinder' ? 72 / 0.82 : 72, 6);
      expect(y + height, id).toBeLessThanOrEqual(viewBox.height);
    }
    // A cylinder keeps its tile below the lid.
    const db = nodeOf(layout, 'db');
    expect(db.shape).toBe('Cylinder');
    expect(db.icon!.bounds.y).toBeCloseTo(db.bounds.y + db.bounds.height * 0.18 + 10, 6);
    expect(nodeOf(layout, 'api').shape).toBe('RoundedRect');
  });

  it('draws the five built-in icons, a placeholder for any other name, and the icon text', async () => {
    const svg = await render(lines(
      withEveryIcon,
      '  service text "DB"[Icon text]',
      '  service long "a very long icon text value"[Long]',
    ));

    const tiles = [...svg.querySelectorAll('g.icon-tile')];
    expect(tiles.map(tile => tile.getAttribute('data-icon'))).toEqual([
      'database', 'server', 'disk', 'internet', 'cloud', 'logos:aws-lambda', 'whatever', null, null,
    ]);
    // The same meaning, drawn with the Font Awesome 4 glyph for it.
    expect(drawn(svg, 'database')).toEqual(glyphShapes('database'));
    expect(drawn(svg, 'server')).toEqual(glyphShapes('server'));
    expect(drawn(svg, 'disk')).toEqual(glyphShapes('hdd-o'));
    expect(drawn(svg, 'internet')).toEqual(glyphShapes('globe'));
    expect(drawn(svg, 'cloud')).toEqual(glyphShapes('cloud'));
    // The plate inverts its host: the theme's stroke under the theme's fill.
    expect(svg.querySelector('g.icon-tile[data-icon="database"] > rect')?.getAttribute('fill')).toBe(LIGHT_THEME.colors.nodeStroke);
    expect(svg.querySelector('g.icon-tile[data-icon="database"] svg')?.getAttribute('fill')).toBe(LIGHT_THEME.colors.nodeFill);
    // Mermaid answers an icon it has no artwork for with a question mark.
    expect(svg.querySelector('g.icon-tile[data-icon="logos:aws-lambda"] svg')).toBeNull();
    expect(svg.querySelector('g.icon-tile[data-icon="logos:aws-lambda"] text')?.textContent).toBe('?');
    expect(svg.querySelector('g.icon-tile[data-icon="whatever"] text')?.textContent).toBe('?');

    const textTiles = tiles.filter(tile => tile.getAttribute('data-icon') === null);
    expect(textTiles.map(tile => tile.querySelector('text')?.textContent)).toEqual(['DB', expect.stringMatching(/^a very long.*…$/)]);
  });

  it('centers the caption between the tile and the node edge', async () => {
    const source = lines(
      'architecture-beta',
      '  service api(server)[API<br/>Gateway]',
      '  service plain[Just a title]',
      '  api:R --> L:plain',
    );
    const svg = await render(source);
    const layout = layoutFor(source);

    const api = nodeOf(layout, 'api');
    const apiText = [...svg.querySelectorAll('#node-api text')].find(text => text.textContent !== '');
    const captionLines = [...apiText!.querySelectorAll('tspan')].map(span => number(span.getAttribute('y')));
    // Two lines one font step apart, centered midway between the tile bottom
    // and the node bottom.
    expect(captionLines).toHaveLength(2);
    expect(captionLines[1]! - captionLines[0]).toBeCloseTo(number(apiText!.getAttribute('font-size')) * 1.2, 6);
    const tileBottom = api.icon!.bounds.y + api.icon!.bounds.height;
    const nodeBottom = api.bounds.y + api.bounds.height;
    expect((captionLines[0]! + captionLines[1]!) / 2).toBeCloseTo((tileBottom + nodeBottom) / 2, 6);
    expect(apiText?.getAttribute('x')).toBe(String(api.bounds.x + api.bounds.width / 2));

    // A service without an icon is an ordinary labeled node.
    const plain = nodeOf(layout, 'plain');
    expect(plain.icon).toBeUndefined();
    expect(plain.label).toBe('Just a title');
    expect(svg.querySelector('#node-plain g.icon-tile')).toBeNull();
    expect(svg.querySelector('#node-plain text')?.textContent).toBe('Just a title');
  });

  it('nests group boxes inside each other and inside the viewport', async () => {
    const source = lines(
      'architecture-beta',
      '  group outer(cloud)[Outer]',
      '  group inner(server)[Inner] in outer',
      '  service a(server)[A] in inner',
      '  service b(server)[B] in outer',
      '  service c(server)[C]',
      '  a:R --> L:b',
      '  a:T --> B:outer',
    );
    const layout = layoutFor(source);
    const svg = await render(source);
    const viewBox = { x: 0, y: 0, width: layout.dimensions.width, height: layout.dimensions.height };

    const boxes = ['outer', 'inner'].map(id => boxOf(layout, id)!);
    const [outer, inner] = boxes;
    expect(inside(outer!, inner!)).toBe(true);
    expect(inside(inner!, nodeOf(layout, 'a').bounds)).toBe(true);
    expect(inside(outer!, nodeOf(layout, 'b').bounds)).toBe(true);
    // The outer title strip stays clear of the inner box.
    expect(inner!.y).toBeGreaterThanOrEqual(outer!.y + 32);
    for (const box of boxes) expect(inside(viewBox, box), `${box.id} inside the viewport`).toBe(true);
    for (const id of ['a', 'b', 'c']) expect(inside(viewBox, nodeOf(layout, id).bounds), `${id} inside the viewport`).toBe(true);

    // The parent is painted first so the child box sits on top of it.
    const rects = [...svg.querySelectorAll('rect.subgraph-box')];
    expect(rects).toHaveLength(2);
    expect(number(rects[0]!.getAttribute('height'))).toBeGreaterThan(number(rects[1]!.getAttribute('height')));
    // Each box carries its own icon at the start of its title strip.
    for (const [index, id] of (['outer', 'inner'] as const).entries()) {
      const box = boxes[index]!;
      expect(box.icon?.bounds).toEqual({ x: box.x + 8, y: box.y + 8, width: 16, height: 16 });
      expect(svg.querySelectorAll('g.icon-tile')[index]?.getAttribute('data-icon')).toBe(box.icon?.kind === 'glyph' ? box.icon.name : null);
    }
    // Both relationships are drawn.
    expect(svg.querySelectorAll('g.edge').length).toBeGreaterThanOrEqual(2);
  });

  it('draws a group icon at the start of its title', async () => {
    const source = lines('architecture-beta', '  group g(cloud)[G]', '  service a(server)[A] in g');
    const layout = layoutFor(source);
    const svg = await render(source);

    const box = boxOf(layout, 'g')!;
    expect(box.icon?.bounds).toEqual({ x: box.x + 8, y: box.y + 8, width: 16, height: 16 });
    const tile = svg.querySelector('g.icon-tile[data-icon="cloud"]');
    expect(tile).not.toBeNull();
    const title = [...svg.querySelectorAll('text')].find(text => text.textContent === 'G')!;
    expect(number(title.getAttribute('x'))).toBeCloseTo(box.x + 8 + 16 + 6, 6);
    expect(number(title.getAttribute('y'))).toBeCloseTo(box.y + 20, 6);
  });

  it('lays an empty group out as a dashed node its relationships can reach', async () => {
    const source = lines(
      'architecture-beta',
      '  group ext(cloud)[External]',
      '  service a(server)[A]',
      '  a:R --> L:ext',
    );
    const layout = layoutFor(source);
    const svg = await render(source);

    expect(layout.subgraph_boxes ?? []).toEqual([]);
    const ext = nodeOf(layout, 'ext');
    expect(ext.label).toBe('External');
    expect(ext.style?.stroke_dasharray).toBe('6,4');
    expect(layout.edges).toEqual([expect.objectContaining({ from: 'a', to: 'ext' })]);
    expect(svg.querySelector('#node-ext > rect')?.getAttribute('stroke-dasharray')).toBe('6,4');
    expect(svg.querySelector('#node-ext g.icon-tile[data-icon="cloud"]')).not.toBeNull();
  });

  it('puts the arrowhead of <-- on the left-hand service', () => {
    const layout = layoutFor(lines(
      'architecture-beta',
      '  service a(server)[A]',
      '  service b(server)[B]',
      '  a:R <-- L:b',
      '  a:T <--> B:b',
    ));

    expect(layout.edges).toEqual([
      expect.objectContaining({ from: 'a', to: 'b', style: 'line', start_marker: 'arrow' }),
      expect.objectContaining({ from: 'a', to: 'b', style: 'arrow', start_marker: 'arrow' }),
    ]);
  });

  it('draws the arrowheads of <-- and <--> on the services they point at', async () => {
    const source = lines(
      'architecture-beta',
      '  service a(server)[A]',
      '  service b(server)[B]',
      '  a:R <-- L:b',
    );
    const layout = layoutFor(source);
    const svg = await render(source);
    const [a, b] = ['a', 'b'].map(id => nodeOf(layout, id).bounds);

    // `<--` is a line with one arrowhead, at the left-hand service.
    const edge = edgesOf(svg)[0]!;
    const polygons = [...edge.querySelectorAll('polygon')];
    expect(polygons).toHaveLength(1);
    const xs = coordinates(polygons[0]!).filter((_, index) => index % 2 === 0);
    // The tip touches outside the service's right edge, one edge gap away,
    // and points left; the base is further right.
    expect(Math.min(...xs)).toBeCloseTo(a.x + a.width + LIGHT_THEME.edgeGap, 6);
    expect(Math.max(...xs)).toBeGreaterThan(Math.min(...xs));
    // The line starts at the arrowhead's base and stops at the other service.
    expect(pathStart(edge.querySelector('path')!.getAttribute('d')!).x).toBeGreaterThan(a.x + a.width);
    expect(edge.querySelector('path')!.getAttribute('d')!.endsWith(`${b.x} ${b.y + b.height / 2}`)).toBe(true);

    // `<-->` has one on each end.
    const both = await render(lines(
      'architecture-beta',
      '  service a(server)[A]',
      '  service b(server)[B]',
      '  a:R <--> L:b',
    ));
    // The arrowhead at the end is drawn first, the marker at the start after.
    const [targetArrow, startArrow] = [...both.querySelectorAll('g.edge polygon')].map(polygon =>
      coordinates(polygon).filter((_, index) => index % 2 === 0));
    expect(targetArrow).toHaveLength(3);
    expect(startArrow).toHaveLength(3);
    expect(Math.max(...targetArrow!)).toBeCloseTo(b.x - LIGHT_THEME.edgeGap, 6);
    expect(Math.min(...startArrow!)).toBeCloseTo(a.x + a.width + LIGHT_THEME.edgeGap, 6);
  });

  it('draws a relationship title on its line', async () => {
    const source = lines(
      'architecture-beta',
      '  service a(server)[A]',
      '  service b(server)[B]',
      '  a:R -[uses]-> L:b',
      '  a:T <-["fetches on demand"]- B:b',
    );
    const layout = layoutFor(source);
    const svg = await render(source);

    expect(layout.edges.map(edge => [edge.from, edge.to, edge.label, edge.style])).toEqual([
      ['a', 'b', 'uses', 'arrow'],
      ['a', 'b', 'fetches on demand', 'line'],
    ]);
    const texts = [...svg.querySelectorAll('g.edge text')];
    expect(texts.map(text => text.textContent)).toEqual(['uses', 'fetches on demand']);
    for (const [index, text] of texts.entries()) {
      const anchor = layout.edges[index]!.label_anchor!;
      expect(text.getAttribute('x')).toBe(String(anchor.x));
      expect(text.getAttribute('y')).toBe(String(anchor.y));
      expect(anchor.x).toBeGreaterThan(0);
      expect(anchor.x).toBeLessThan(layout.dimensions.width);
      expect(anchor.y).toBeGreaterThan(0);
      expect(anchor.y).toBeLessThan(layout.dimensions.height);
    }
  });

  it('attaches a {group} relationship to the border of the enclosing group', async () => {
    const source = lines(
      'architecture-beta',
      '  service x(server)[X]',
      '  group g(cloud)[G]',
      '  service a(server)[A] in g',
      '  service b(server)[B] in g',
      '  service y(server)[Y]',
      '  x:R --> L:a',
      '  x:R --> L:b{group}',
      '  a{group}:R --> L:y',
    );
    const layout = layoutFor(source);
    const svg = await render(source);
    const box = boxOf(layout, 'g')!;
    expect(layout.edges.map(edge => [edge.source_group ?? false, edge.target_group ?? false])).toEqual([
      [false, false],
      [false, true],
      [true, false],
    ]);

    // `x:R --> L:b{group}` ends on the group's left border: the arrowhead
    // points at the border and nothing of it enters the box.
    const intoGroup = edgesOf(svg)[1]!;
    const arrow = coordinates(intoGroup.querySelector('polygon')!).filter((_, index) => index % 2 === 0);
    expect(Math.max(...arrow)).toBeCloseTo(box.x - LIGHT_THEME.edgeGap, 6);
    // The line stops at the arrowhead's base.
    const pathData = intoGroup.querySelector('path')!.getAttribute('d')!;
    expect(number(/ (\S+) (\S+)$/.exec(pathData)![1])).toBeLessThan(box.x - LIGHT_THEME.edgeGap);

    // `a{group}:R --> L:y` starts on the group's right border, level with a.
    const [leaving] = edgesOf(svg)[2]!.querySelectorAll('path');
    const start = pathStart(leaving.getAttribute('d')!);
    expect(start.x).toBeCloseTo(box.x + box.width, 6);
    expect(start.y).toBeCloseTo(nodeOf(layout, 'a').bounds.y + nodeOf(layout, 'a').bounds.height / 2, 6);
    // Without the modifier the same line starts on the service itself.
    const plainSource = lines(
      'architecture-beta',
      '  service x(server)[X]',
      '  group g(cloud)[G]',
      '  service a(server)[A] in g',
      '  service b(server)[B] in g',
      '  service y(server)[Y]',
      '  x:R --> L:a',
      '  x:R --> L:b',
      '  a:R --> L:y',
    );
    const plain = layoutFor(plainSource);
    const plainSvg = await render(plainSource);
    expect(plain.edges.every(edge => !edge.source_group && !edge.target_group)).toBe(true);
    const plainA = nodeOf(plain, 'a').bounds;
    expect(pathStart(plainSvg.querySelectorAll('g.edge path')[2]!.getAttribute('d')!).x).toBeCloseTo(plainA.x + plainA.width, 6);
  });

  it('keeps ids that contain a double hyphen apart from the arrow', () => {
    const source = lines(
      'architecture-beta',
      '  service api--gw(server)[API]',
      '  service db(database)[DB]',
      '  api--gw:R-->L:db',
    );
    const layout = layoutFor(source);

    expect(JSON.parse(parseDsl(source)).services[0].id).toBe('api--gw');
    expect(layout.nodes.map(node => node.id).sort()).toEqual(['api--gw', 'db']);
    expect(layout.edges).toEqual([expect.objectContaining({ from: 'api--gw', to: 'db', style: 'arrow' })]);
  });

  it('records the title directive and the accessibility directives as metadata', () => {
    const ast = JSON.parse(parseDsl(lines('architecture-beta', '  title My system', '  service a(server)[A]')));
    expect(ast.title).toBe('My system');
    // The directive is metadata: the geometry is the same without it.
    const plain = layoutFor(lines('architecture-beta', '  service a(server)[A]'));
    const titled = layoutFor(lines('architecture-beta', '  title My system', '  service a(server)[A]'));
    expect(titled.dimensions).toEqual(plain.dimensions);
    expect(titled.nodes[0]!.bounds).toEqual(plain.nodes[0]!.bounds);

    const layout = layoutFor(lines(
      'architecture-beta',
      '  accTitle: Accessible name',
      '  accDescr {',
      '    line one',
      '    line two',
      '  }',
      '  service a(server)[A]',
    ));
    expect(layout.acc_title).toBe('Accessible name');
  });

  it('admits exactly the statements the parser accepts, and blocks the rest before the WASM', () => {
    const prelude = lines(
      'architecture-beta',
      '  group g(cloud)[G]',
      '  junction j',
      '  service a(server)[A] in g',
      '  service db(database)[DB]',
      '  service api(server)[API]',
    );
    const blocked = (statement: string) => detectUnsupportedFeatures(`${prelude}\n  ${statement}`)
      .some(feature => feature.id === 'architecture.advanced');

    // The gate is a syntax gate: whatever it admits must also parse. A
    // semantic fault the parser still rejects (an unknown id) is reported by
    // the parser with its own message.
    const admitted = [
      'service x(server)[X]',
      'service x(server)',
      'service x[X]',
      'service x',
      'service x "DB"[X]',
      "service x 'DB'[X]",
      'service x ""[X]',
      'service x(logos:aws-lambda)[X]',
      'service api-gateway(server)[API Gateway]',
      'service x--y(server)[Double hyphen]',
      'service title(server)[Named like the directive]',
      'service 2fa(server)[Two factor]',
      'service x(server)["API (public)"]',
      'service x(server)["a]b"]',
      'service x(server)[\'said "hello"\']',
      'service x(server)[Built in Rust] in g',
      'service x(server)[X] in g',
      'group h(server)[H]',
      'group h',
      'group h(cloud)',
      'group h[Bare Group]',
      'group h(cloud)[H] in g',
      'junction k',
      'junction k in g',
      'junction\tk',
      'align row',
      'align row j',
      'align row j a',
      'db:R --> L:api',
      'db:R -- L:api',
      'db:R <-- L:api',
      'db:R <--> L:api',
      'db:R-->L:api',
      'db:R --> L:g',
      // A title between single dashes, in each of the four arrow forms.
      'db:R -[uses]- L:api',
      'db:R -[uses]-> L:api',
      'db:R <-[uses]- L:api',
      'db:R <-[uses]-> L:api',
      'db:R -["uses HTTP/2 (TLS)"]-> L:api',
      "db:R -['said \"hi\"']-> L:api",
      'db:R -[ two words ]- L:api',
      // A title of spaces is `\w ` legal and paints nothing.
      'db:R -[ ]-> L:api',
      // The {group} modifier follows the id, before or after the arrow.
      'db{group}:R --> L:api',
      'db:R --> L:api{group}',
      'db{group}:R <-- L:api{group}',
      'db{group}:R -[uses]-> L:api{group}',
      // Whitespace between tokens; `--` stays one token.
      'db : R  -- >  L : api',
      'db {group} : R --> L : api {group}',
      'db:R - [uses] -> L:api',
      // Metadata directives.
      'title My system',
      'title',
      'accTitle: My system',
      'accDescr: A longer description',
    ];
    for (const statement of admitted) {
      expect(blocked(statement), `gate should admit: ${statement}`).toBe(false);
      expect(() => parseDsl(`${prelude}\n  ${statement}`), `parser should accept: ${statement}`).not.toThrow();
    }

    // Statements that need more than one line: relationships to an id that
    // contains `--`, a `title` directive, and a multi-line description.
    const multiline = lines(
      prelude,
      '  service x--y(server)[X]',
      '  x--y:R-->L:db',
      '  db:T --> B:x--y',
      '  title My system',
      '  accDescr: {',
      '    line one',
      '    line two',
      '  }',
    );
    expect(detectUnsupportedFeatures(multiline).some(feature => feature.id === 'architecture.advanced')).toBe(false);
    expect(() => parseDsl(multiline)).not.toThrow();

    const frontmatter = lines('---', 'title: From the frontmatter', 'config:', '  theme: dark', '---', prelude);
    expect(detectUnsupportedFeatures(frontmatter).some(feature => feature.id === 'architecture.advanced')).toBe(false);
    expect(() => parseDsl(frontmatter)).not.toThrow();

    const rejected = [
      'service x[',
      'service x(server[DB]',
      'service x(server)[DB',
      'service x(server)[DB] extra',
      'service x(server)(cloud)[DB]',
      'service x(server)[DB] in',
      'service x(bad icon)[DB]',
      'service x()[DB]',
      'service x2-(server)[DB]',
      'service -x(server)[DB]',
      'group h "x"[H]',
      'junction k(',
      'align row j-',
      'align diagonal j',
      // Ports on both sides, uppercase; a title inside brackets.
      'db:r --> L:api',
      'db:R --> api',
      'db --> L:api',
      'db:R - uses - L:api',
      'db:R -[]-> L:api',
      'db:R -[uses: HTTP/2]-> L:api',
      'db:R -[uses]-> L:api extra',
      'db:R -[uses]x> L:api',
      // The dashes of `--` must touch.
      'db:R - - L:api',
      'db:R -| L:api',
      // `{group}` follows the id, not the port.
      'db:R{group} --> L:api',
      'db:R --> L:api{group}:T',
      // A dash cannot end an id.
      'db--:R --> L:api',
      'db-:R --> L:api',
      'db:R --> L:api--',
      // `title` takes a space, not a colon.
      'title: My system',
      'title:My system',
      'db:R --> L:api--',
    ];
    for (const statement of rejected) {
      expect(blocked(statement), `gate should block: ${statement}`).toBe(true);
      expect(() => parseDsl(`${prelude}\n  ${statement}`), `parser should reject: ${statement}`).toThrow();
    }

    // Well-formed statements that name an unknown id parse as syntax and are
    // refused by the parser with a message of its own.
    for (const [statement, message] of [
      ['group h(cloud)[H] in a', 'is not a group'],
      ['group h(cloud)[H] in missing', 'is not declared before use'],
      ['junction k in api', 'is not a group'],
      ['db:R --> L:missing', 'previously declared'],
    ] as const) {
      expect(blocked(statement), `gate should admit: ${statement}`).toBe(false);
      expect(() => parseDsl(`${prelude}\n  ${statement}`), `parser should reject: ${statement}`)
        .toThrow(expect.stringContaining(message));
    }
  });
});
