// Font Awesome label icon rendering, at the renderer level (no WASM).
import { beforeAll, describe, expect, it } from 'vitest';
import { icons as fontAwesome } from '@iconify-json/fa';
import { SVGRenderer } from '../src/renderer/svg';
import type { LayoutNode, LayoutResult } from '../src/types/layout';

beforeAll(() => {
  // jsdom has no canvas: text measurement falls back to its estimate.
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true,
    value: () => null,
  });
});

function render(nodes: LayoutNode[], subgraph_boxes?: LayoutResult['subgraph_boxes']): SVGSVGElement {
  return new SVGRenderer().render({
    nodes,
    edges: [],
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
});
