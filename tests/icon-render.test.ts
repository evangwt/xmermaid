// Font Awesome label and icon tile rendering, at the renderer level (no WASM).
import { beforeAll, describe, expect, it } from 'vitest';
import { icons as fontAwesome } from '@iconify-json/fa';
import { SVGRenderer } from '../src/renderer/svg';
import { DEFAULT_THEME, LIGHT_THEME } from '../src/types/theme';
import type { LayoutEdge, LayoutIcon, LayoutNode, LayoutResult } from '../src/types/layout';

beforeAll(() => {
  // jsdom has no canvas: text measurement falls back to its estimate.
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true,
    value: () => null,
  });
});

function render(
  nodes: LayoutNode[],
  subgraph_boxes?: LayoutResult['subgraph_boxes'],
  edges: LayoutEdge[] = [],
): SVGSVGElement {
  return new SVGRenderer().render({
    nodes,
    edges,
    dimensions: { width: 400, height: 300 },
    subgraph_boxes,
  });
}

function node(id: string, patch: Partial<LayoutNode> = {}): LayoutNode {
  return {
    id,
    center: { x: 200, y: 100 },
    bounds: { x: 140, y: 80, width: 120, height: 40 },
    shape: 'RoundedRect',
    label: id,
    ...patch,
  };
}

function edge(label: string, label_lines?: string[]): LayoutEdge {
  return {
    from: 'Source',
    to: 'Target',
    waypoints: [{ x: 80, y: 100 }, { x: 320, y: 100 }],
    label,
    label_lines,
    style: 'arrow',
  };
}

const glyph = (name: string, x = 186, y = 50): LayoutIcon => ({
  kind: 'glyph',
  name,
  bounds: { x, y, width: 28, height: 28 },
});

const number = (value: string | null | undefined): number => Number(value);

/** The `d` of the first path in an SVG fragment, whether markup or a parsed element. */
function pathData(fragment: string | Element): string | undefined {
  if (typeof fragment === 'string') return / d="([^"]+)"/.exec(fragment)?.[1];
  return fragment.querySelector('path')?.getAttribute('d') ?? undefined;
}

describe('FontAwesome label icons', () => {
  it('draws icons that omit a dimension in the set default box, not a 16 unit one', () => {
    const svg = render([
      node('Globe', { label: 'fa:fa-globe Globe' }),
      node('Database', { label: 'fa:fa-database Database', center: { x: 200, y: 200 }, bounds: { x: 140, y: 180, width: 120, height: 40 } }),
      node('Book', { label: 'fa:fa-book Book', center: { x: 200, y: 260 }, bounds: { x: 140, y: 240, width: 120, height: 40 } }),
    ]);

    // Font Awesome 4 draws on a 1536 box; `globe` declares neither dimension.
    expect(svg.querySelector('#node-Globe svg[data-icon="fa:globe"]')?.getAttribute('viewBox')).toBe('0 0 1536 1536');
    expect(svg.querySelector('#node-Database svg[data-icon="fa:database"]')?.getAttribute('viewBox')).toBe('0 0 1536 1792');
    expect(svg.querySelector('#node-Book svg[data-icon="fa:book"]')?.getAttribute('viewBox')).toBe('0 0 1696 1536');
  });

  it('resolves the alternate names Font Awesome 4 answers to', () => {
    const svg = render([node('Save', { label: 'fa:fa-save Disk' })]);

    // `save` is an alias of `floppy-o`: it used to be reported as unknown
    // and dropped from the label.
    const icon = svg.querySelector('#node-Save svg[data-icon="fa:save"]');
    expect(icon).not.toBeNull();
    expect(icon?.getAttribute('aria-label')).toBe('save');
    // jsdom re-serializes self-closing paths, so compare the drawn geometry.
    expect(pathData(icon)).toBe(pathData(fontAwesome.icons['floppy-o']!.body));
    const text = svg.querySelector('#node-Save text')?.textContent ?? '';
    expect(text).toContain('Disk');
    expect(text).not.toContain('fa:fa-save');
  });

  it('mirrors the aliases that are their parent flipped', () => {
    const straight = render([node('Left', { label: 'fa:fa-arrow-left' })]);
    const flipped = render([node('Right', { label: 'fa:fa-arrow-right' })]);

    const left = straight.querySelector('#node-Left svg[data-icon="fa:arrow-left"]');
    const right = flipped.querySelector('#node-Right svg[data-icon="fa:arrow-right"]');
    expect(left).not.toBeNull();
    expect(right).not.toBeNull();
    const arrowLeft = pathData(fontAwesome.icons['arrow-left']!.body);
    expect(pathData(left)).toBe(arrowLeft);
    expect(left?.querySelector('[transform]')).toBeNull();
    // The mirror is written in viewBox units: `arrow-left` declares a width
    // of 1472, so that — not the pixel size — is the mirror axis.
    expect(right?.querySelector(':scope > [transform]')?.getAttribute('transform')).toBe('translate(1472 0) scale(-1 1)');
    expect(pathData(right)).toBe(arrowLeft);
  });

  it('keeps reading the icon token when a line break follows it', () => {
    const svg = render([node('A', {
      label: 'fa:fa-globe Long label one\nsecond line',
      label_lines: ['fa:fa-globe Long label one', 'second line'],
    })]);

    const icon = svg.querySelector('#node-A svg[data-icon="fa:globe"]');
    expect(icon).not.toBeNull();
    // The raw token must never reach the drawing.
    const texts = [...svg.querySelectorAll('#node-A text')].map(text => text.textContent ?? '');
    expect(texts).toEqual(['Long label one', 'second line']);
    // Two lines share the anchor: the icon line sits half a line step above
    // the node center, the text below it half a step under.
    expect(number(icon?.getAttribute('y')) + number(icon?.getAttribute('height')) / 2).toBeCloseTo(100 - 7.2, 5);
    expect(number(svg.querySelectorAll('#node-A text')[1]?.getAttribute('y'))).toBeCloseTo(100 + 7.2, 5);
  });

  it('still strips the tokens of names Font Awesome 4 does not know', () => {
    const svg = render([node('A', { label: 'fa:fa-notanicon Short' })]);

    expect(svg.querySelector('#node-A svg[data-icon]')).toBeNull();
    expect(svg.querySelector('#node-A text')?.textContent).toBe('Short');
  });

  it('draws FontAwesome icons in edge labels and reserves room for the glyph', () => {
    const nodes = [
      node('Source', { center: { x: 80, y: 100 }, bounds: { x: 40, y: 80, width: 80, height: 40 } }),
      node('Target', { center: { x: 320, y: 100 }, bounds: { x: 280, y: 80, width: 80, height: 40 } }),
    ];
    const iconSvg = render(nodes, undefined, [edge('fa:fa-car deliver', ['fa:fa-car deliver'])]);
    const plainSvg = render(nodes, undefined, [edge('deliver', ['deliver'])]);
    const iconEdge = iconSvg.querySelector('g.edge')!;
    const plainEdge = plainSvg.querySelector('g.edge')!;

    const icon = iconEdge.querySelector('svg[data-icon="fa:car"]');
    expect(icon).not.toBeNull();
    expect(iconEdge.querySelector('text')?.textContent).toBe('deliver');
    expect(iconEdge.textContent).not.toContain('fa:fa-car');
    const iconWidth = Number(icon!.getAttribute('width'));
    const iconX = Number(icon!.getAttribute('x'));
    const bg = iconEdge.querySelector(':scope > rect')!;
    const bgX = Number(bg.getAttribute('x'));
    const bgWidth = Number(bg.getAttribute('width'));
    expect(iconX).toBeGreaterThanOrEqual(bgX);
    expect(iconX + iconWidth).toBeLessThanOrEqual(bgX + bgWidth);
    expect(bgWidth - Number(plainEdge.querySelector(':scope > rect')!.getAttribute('width'))).toBeGreaterThanOrEqual(
      iconWidth + 4 - 0.001,
    );
  });

  it('keeps multiline edge icon labels aligned and strips unknown edge icon tokens', () => {
    const nodes = [
      node('Source', { center: { x: 80, y: 100 }, bounds: { x: 40, y: 80, width: 80, height: 40 } }),
      node('Target', { center: { x: 320, y: 100 }, bounds: { x: 280, y: 80, width: 80, height: 40 } }),
    ];
    const multiline = render(nodes, undefined, [
      edge('fa:fa-car deliver\nnext', ['fa:fa-car deliver', 'next']),
    ]);
    const multilineEdge = multiline.querySelector('g.edge')!;
    const icon = multilineEdge.querySelector('svg[data-icon="fa:car"]')!;
    const texts = [...multilineEdge.querySelectorAll('text')];
    expect(texts.map(text => text.textContent)).toEqual(['deliver', 'next']);
    expect(
      Number(icon.getAttribute('y')) + Number(icon.getAttribute('height')) / 2,
    ).toBeCloseTo(100 - 6, 5);
    expect(Number(texts[1]!.getAttribute('y'))).toBeCloseTo(100 + 6, 5);
    expect(Number(multilineEdge.querySelector(':scope > rect')!.getAttribute('height'))).toBe(28);

    const unknown = render(nodes, undefined, [edge('fa:fa-notanicon next', ['fa:fa-notanicon next'])]);
    const unknownEdge = unknown.querySelector('g.edge')!;
    expect(unknownEdge.querySelector('svg[data-icon]')).toBeNull();
    expect(unknownEdge.querySelector('text')?.textContent).toBe('next');
    expect(unknownEdge.textContent).not.toContain('fa:fa-notanicon');
  });
});

describe('layout icon tiles', () => {
  const flatTheme = { colors: { ...DEFAULT_THEME.colors, nodeStroke: '#333333', nodeFill: '#333333' } };

  it('draws a glyph tile that inverts its host', () => {
    const svg = render([node('api', {
      label: 'API',
      bounds: { x: 140, y: 64, width: 120, height: 72 },
      icon: glyph('server'),
    })]);

    const tile = svg.querySelector('#node-api g.icon-tile[data-icon="server"]');
    expect(tile).not.toBeNull();
    const plate = tile?.querySelector('rect');
    expect(plate?.getAttribute('x')).toBe('186');
    expect(plate?.getAttribute('y')).toBe('50');
    expect(plate?.getAttribute('width')).toBe('28');
    expect(plate?.getAttribute('height')).toBe('28');
    expect(plate?.getAttribute('fill')).toBe(DEFAULT_THEME.colors.nodeStroke);
    const icon = tile?.querySelector('svg[aria-label="server"]');
    expect(icon?.getAttribute('viewBox')).toBe('0 0 1792 1408');
    expect(icon?.getAttribute('fill')).toBe(DEFAULT_THEME.colors.nodeFill);
    // The glyph is centered in the tile.
    expect(number(icon?.getAttribute('x')) + number(icon?.getAttribute('width')) / 2).toBe(200);
    expect(number(icon?.getAttribute('y')) + number(icon?.getAttribute('height')) / 2).toBe(64);
  });

  it('centers the caption between the tile and the node edge', () => {
    const svg = render([node('api', {
      label: 'API Gateway',
      label_lines: ['API', 'Gateway'],
      bounds: { x: 140, y: 64, width: 120, height: 90 },
      icon: glyph('server'),
    })]);

    // Tile bottom 78, node bottom 154: the caption stack is centered at 116.
    const text = svg.querySelector('#node-api text');
    expect(text?.getAttribute('x')).toBe('200');
    const lines = [...(text?.querySelectorAll('tspan') ?? [])].map(span => number(span.getAttribute('y')));
    expect(lines.length).toBe(2);
    expect(lines[0]! + lines[1]!).toBe(232);
  });

  it('answers a glyph it cannot draw with a question mark, as Mermaid does', () => {
    const svg = render([node('api', { label: 'API', icon: glyph('logos:aws-lambda') })]);

    const tile = svg.querySelector('#node-api g.icon-tile[data-icon="logos:aws-lambda"]');
    expect(tile?.querySelector('svg')).toBeNull();
    const question = tile?.querySelector('text');
    expect(question?.textContent).toBe('?');
    expect(number(question?.getAttribute('x'))).toBe(200);
  });

  it('paints icon text inside its tile', () => {
    const svg = render([node('db', {
      label: 'Database',
      icon: { kind: 'text', text: 'DB', bounds: { x: 182, y: 50, width: 36, height: 28 } },
    })]);

    const tile = svg.querySelector('#node-db g.icon-tile');
    expect(tile?.getAttribute('data-icon')).toBeNull();
    const text = tile?.querySelector('text');
    expect(text?.textContent).toBe('DB');
    expect(text?.getAttribute('text-anchor')).toBe('middle');
    expect(number(text?.getAttribute('x'))).toBe(200);
  });

  it('paints a line break inside icon text as one space', () => {
    const svg = render([node('db', {
      label: 'Database',
      icon: { kind: 'text', text: 'data\nbase', bounds: { x: 182, y: 50, width: 36, height: 28 } },
    })]);

    expect(svg.querySelector('#node-db g.icon-tile text')?.textContent).toBe('data base');
  });

  it.each([
    ['#333333', '#ffffff'],
    ['#f9f9f9', '#000000'],
    ['#fff', '#000000'],
    ['rebeccapurple', '#ffffff'],
  ])('keeps the glyph readable when the tile has no contrast of its own (%s)', (nodeStroke, ink) => {
    const svg = new SVGRenderer({ colors: { ...DEFAULT_THEME.colors, nodeStroke, nodeFill: nodeStroke } }).render({
      nodes: [node('api', { label: 'API', icon: glyph('server') })],
      edges: [],
      dimensions: { width: 400, height: 300 },
    });

    expect(svg.querySelector('#node-api g.icon-tile rect')?.getAttribute('fill')).toBe(nodeStroke);
    expect(svg.querySelector('#node-api g.icon-tile svg')?.getAttribute('fill')).toBe(ink);
  });

  it('draws a container icon at the start of the title strip', () => {
    const svg = render([], [{
      id: 'g',
      label: 'Group',
      bounds: { x: 100, y: 60, width: 240, height: 160 },
      icon: { kind: 'glyph', name: 'cloud', bounds: { x: 108, y: 68, width: 16, height: 16 } },
    }]);

    const tile = svg.querySelector('g.icon-tile[data-icon="cloud"]');
    expect(tile).not.toBeNull();
    const title = svg.querySelector('text.subgraph-title, .subgraph-box ~ text');
    expect(title?.getAttribute('x')).toBe('130');
    expect(title?.getAttribute('y')).toBe('80');
  });

  it('starts a container title at its usual offset when there is no icon', () => {
    const svg = render([], [{ id: 'g', label: 'Group', bounds: { x: 100, y: 60, width: 240, height: 160 } }]);

    const title = svg.querySelector('.subgraph-box ~ text');
    expect(title?.getAttribute('x')).toBe('114');
  });

  it('follows the active theme for both the tile and its drawing', () => {
    const svg = new SVGRenderer(LIGHT_THEME).render({
      nodes: [node('api', { label: 'API', icon: glyph('server') })],
      edges: [],
      dimensions: { width: 400, height: 300 },
    });

    expect(svg.querySelector('#node-api g.icon-tile rect')?.getAttribute('fill')).toBe(LIGHT_THEME.colors.nodeStroke);
    expect(svg.querySelector('#node-api g.icon-tile svg')?.getAttribute('fill')).toBe(LIGHT_THEME.colors.nodeFill);
  });
});
