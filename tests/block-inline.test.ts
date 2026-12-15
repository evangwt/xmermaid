// Inline block composites and multi-statement lines, through the real WASM.
//
// Mermaid separates block statements by whitespace or a newline alike, so
// `block:g A B end` is the same document as the same blocks written one per
// line. The subset keeps one source line as one grid row: a composite takes
// the slot where it opened and what follows its `end` on the closing line
// continues that row. These tests pin that reading to the boxes drawn.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, { parse_dsl as parseDsl } from '../pkg/xmermaid_wasm.js';
import * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';
import { detectUnsupportedFeatures } from '../src/support';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
});

type Box = { x: number; y: number; width: number; height: number };

/** Every drawn box by block id: leaves and composite frames, in document order. */
async function boxes(source: string): Promise<Map<string, Box>> {
  const renderer = new XMermaid({ container: document.createElement('div') });
  const { svg } = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });
  const drawn = new Map<string, Box>();
  const record = (id: string, rect: Element | null) => {
    if (!rect) throw new Error(`no box drawn for ${id}`);
    drawn.set(id, {
      x: Number(rect.getAttribute('x')),
      y: Number(rect.getAttribute('y')),
      width: Number(rect.getAttribute('width')),
      height: Number(rect.getAttribute('height')),
    });
  };
  for (const node of svg.querySelectorAll('g.block-node')) record(node.id.replace(/^node-/, ''), node.querySelector('rect, path, polygon, ellipse, circle'));
  for (const composite of svg.querySelectorAll('g.block-composite')) {
    if (composite.id) record(composite.id.replace(/^block-/, ''), composite.querySelector('rect.block-composite-frame'));
  }
  return drawn;
}

const overlaps = (a: Box, b: Box) => a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;

describe('Block inline composites through the real WASM', () => {
  it('draws an inline composite exactly where the same blocks go one per line', async () => {
    for (const [inline, onePerLine] of [
      ['block-beta\nblock:g A B end\nC', 'block-beta\nblock:g\nA B\nend\nC'],
      ['block-beta\nA block:g B end C', 'block-beta\nA block:g\nB\nend C'],
      ['block-beta\nblock:g\nA\nend B\nC', 'block-beta\nblock:g\nA\nend B\nC'],
      ['block-beta\nblock:g block:h X end Y end\nZ', 'block-beta\nblock:g\nblock:h\nX\nend Y\nend\nZ'],
      ['block-beta\ncolumns auto\nA B\nC', 'block-beta\nA B\nC'],
      ['block-beta\ncolumns 3 A B\nC', 'block-beta\ncolumns 3\nA B\nC'],
    ] as const) {
      expect(await boxes(inline), inline).toEqual(await boxes(onePerLine));
    }
  });

  it('shares a row with the cells around it and keeps the nested cell inside', async () => {
    const drawn = await boxes('block-beta\ncolumns 3\nA block:g["Group"]:2\nB\nend\nD E F\nD --> A');
    // Leaves are painted before the container frames, so compare as sets.
    expect([...drawn.keys()].sort()).toEqual(['A', 'B', 'D', 'E', 'F', 'g']);

    const [a, g, b, d, e, f] = ['A', 'g', 'B', 'D', 'E', 'F'].map(id => drawn.get(id)!);
    // A and the two-column composite fill the first row, side by side.
    expect(a.y).toBe(g.y);
    expect(a.x + a.width).toBeLessThan(g.x);
    expect(g.width).toBeGreaterThan(a.width * 1.9);
    // B lives inside the composite's frame.
    expect(b.x).toBeGreaterThan(g.x);
    expect(b.x + b.width).toBeLessThan(g.x + g.width);
    expect(b.y).toBeGreaterThan(g.y);
    expect(b.y + b.height).toBeLessThan(g.y + g.height);
    // The second row sits under the first.
    expect(d.y).toBeGreaterThan(g.y + g.height);
    for (const [left, right] of [[d, e], [e, f]] as const) {
      expect(left.x + left.width).toBeLessThan(right.x);
    }
    for (const outer of [a, g, d, e, f]) {
      for (const other of [a, g, d, e, f]) {
        if (outer !== other) expect(overlaps(outer, other), 'boxes overlap').toBe(false);
      }
    }

    // The relationship is drawn between the cells it names.
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement('block-beta\ncolumns 3\nA block:g["Group"]:2\nB\nend\nD E F\nD --> A', { theme: LIGHT_THEME });
    const relationship = svg.querySelector('g.block-relationship');
    expect(relationship?.querySelector('path')).not.toBeNull();
  });

  it('admits the statement forms the parser accepts, and blocks the rest before the WASM', () => {
    const blocked = (source: string) => detectUnsupportedFeatures(source)
      .some(feature => feature.id === 'block.advanced');

    const admitted = [
      'block-beta\nblock:g A B end',
      'block-beta\nA block:g B end C',
      'block-beta\nblock:g["Two words"]:2 A["Two words"] end',
      'block-beta\nblock:g\nA B\nA --> B\nend',
      'block-beta\nA B\nA --> B\nA--B\nA-->B',
      'block-beta\ncolumns auto\nA',
      'block-beta\ncolumns 3 A B\nC',
      'block-beta\nblock\nA\nend',
      'block-beta\nA\tspace:2\tB',
      'block-beta\n columns',
    ];
    for (const source of admitted) {
      expect(blocked(source), `gate should admit: ${JSON.stringify(source)}`).toBe(false);
      expect(() => parseDsl(source), `parser should accept: ${JSON.stringify(source)}`).not.toThrow();
    }

    const rejected = [
      // `end` needs an open composite, wherever it stands.
      'block-beta\nA end',
      'block-beta\nblock:g A end end',
      // A composite that never closes.
      'block-beta\nblock:g A',
      // A composite header is one word.
      'block-beta\nblock:\nA end',
      'block-beta\nblock:g[Label] A end',
      // A width comes before the blocks, once.
      'block-beta\nA columns 3',
      'block-beta\ncolumns 0\nA',
      // A relationship names two declared blocks and does not chain.
      'block-beta\nA B\nA --> B --> C',
      'block-beta\nA B\nA["L"] --> B',
      'block-beta\nA B\nA ==> B',
      'block-beta\nA B\nA -- "uses" --> B',
      // Shapes, classes, and styles.
      'block-beta\nA("rounded")',
      'block-beta\nclassDef important fill:#f96',
      'block-beta\nstyle B fill:#969',
    ];
    for (const source of rejected) {
      expect(blocked(source), `gate should block: ${JSON.stringify(source)}`).toBe(true);
      expect(() => parseDsl(source), `parser should reject: ${JSON.stringify(source)}`).toThrow();
    }

    // Well-formed statements the parser refuses for what they mean: a
    // relationship to an undeclared block, a composite with nothing in it,
    // and a block declared twice.
    for (const [source, message] of [
      ['block-beta\nC\nA --> B', /declared blocks/],
      ['block-beta\ncolumns 2\nA B C', /exceeds 2 columns/],
      ['block-beta\nblock:g end\nA', /at least one block/],
      ['block-beta\nblock:g\nA B\nA --> B\nend\nA', /Duplicate block id/],
    ] as const) {
      expect(blocked(source), `gate should admit: ${JSON.stringify(source)}`).toBe(false);
      expect(() => parseDsl(source), `parser should reject: ${JSON.stringify(source)}`).toThrow(message);
    }
  });
});

describe('canonical block header', () => {
  it.each([
    'A B C',
    'columns 2\nA B\nA --> B',
    'columns 3\nA space B\nA-->B',
    'columns 3\nA["A label"] B:2\nC:2 D',
    'columns 1\nblock\n  A B\nend\nC',
    'columns 1\nblock:g A B end\nC',
  ])('uses the same grid as block-beta: %s', async body => {
    const canonical = 'block\n' + body;
    const beta = 'block-beta\n' + body;
    expect(detectUnsupportedFeatures(canonical)).toEqual([]);
    const renderer = new XMermaid({ container: document.createElement('div') });
    const render = (s: string) => renderer.renderToSVGString(s, { theme: LIGHT_THEME });
    expect(await render(canonical)).toBe(await render(beta));
  });

  it('flows cells into declared columns and preserves the legacy newline contract', async () => {
    const canonical = await boxes('block\ncolumns 2\nA\nB C');
    expect(canonical.get('A')!.y).toBe(canonical.get('B')!.y);
    expect(canonical.get('A')!.x).toBe(canonical.get('C')!.x);
    expect(canonical.get('C')!.y).toBeGreaterThan(canonical.get('B')!.y);
    const legacy = await boxes('block-beta\ncolumns 2\nA\nB C');
    expect(legacy.get('A')!.y).toBeLessThan(legacy.get('B')!.y);
    expect(legacy.get('B')!.y).toBe(legacy.get('C')!.y);
  });

  it('consumes only a single header, not nested block statements or repeated beta headers', () => {
    const blocked = (s: string) => detectUnsupportedFeatures(s).some(d => d.severity === 'error');
    expect(blocked('%% note\n\n  block\n A B')).toBe(false);
    expect(blocked('block\n  block\n    A')).toBe(true);
    expect(blocked('block\n  A\nend')).toBe(true);
    expect(blocked('block-beta\n  block-beta\n  A')).toBe(true);
    expect(blocked('block\n  A\n  style A fill:#123')).toBe(true);
  });
});

describe('canonical quoted Block leaf shapes', () => {
  it.each([
    ['a("Start job")', 'rect', 1, 'Start job'],
    ['a(["Start job"])', 'rect', 1, 'Start job'],
    ['a[["Start job"]]', 'line', 2, 'Start job'],
    ['a[("Inventory: DB")]', 'path', 2, 'Inventory: DB'],
    ['a(("Checkpoint"))', 'circle', 1, 'Checkpoint'],
    ['a{"Check -- OK?"}', 'polygon', 1, 'Check -- OK?'],
    ['a{{"Check [ID]"}}', 'polygon', 1, 'Check [ID]'],
    ['a((("Review complete")))', 'circle', 2, 'Review complete'],
  ] as const)('paints %s rather than substituting a plain box', async (cell, tag, count, label) => {
    const source = 'block\n columns 2\n block:g:2\n columns 2\n ' + cell + ':2\n b c\n end';
    expect(detectUnsupportedFeatures(source).filter(d => d.severity === 'error')).toHaveLength(0);
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });
    const shape = svg.querySelector('#node-a')!;
    expect(shape.querySelectorAll(tag)).toHaveLength(count);
    expect(shape.querySelector('text')?.textContent).toBe(label);
    expect(svg.querySelectorAll('.block-node')).toHaveLength(3);
    if (tag === 'rect') {
      const r = shape.querySelector('rect')!;
      expect(+r.getAttribute('rx')! === +r.getAttribute('height')! / 2).toBe(cell.includes('(['));
    }
    if (tag === 'polygon') {
      const p = shape.querySelector('polygon')!;
      expect(p.getAttribute('points')!.trim().split(/\s+/)).toHaveLength(cell.includes('{{') ? 6 : 4);
    }
  });

  it.each(['a("broken"]', 'a{{"broken"}', 'a[""]', 'a(["broken"]', 'a((bad))',
    'a{"ok"}:0', 'a(("x")', 'a{"ok"}style', 'a(("bad""label"))', 'a["x"]attr', 'a(("bad")]:2',
  ])('rejects malformed %s in the gate and parser', cell => {
    const source = 'block\n' + cell;
    expect(detectUnsupportedFeatures(source).some(d => d.severity === 'error')).toBe(true);
    expect(() => parseDsl(source)).toThrow();
  });
});
