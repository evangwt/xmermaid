import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

/**
 * `<br/>` line-break fidelity, renderer side.
 *
 * The parser converts `<br/>` into a real `\n` inside labels of every
 * diagram family (see tests/parser_label_line_breaks_test.rs). This suite
 * runs the full pipeline against the real WASM and asserts the renderer
 * draws those breaks as separate tspan lines — no literal `<br` in the
 * visible text and the label text element carries one tspan per line.
 */

const CASES: Record<string, { source: string; labelContains: string[] }> = {
  swimlanes: {
    source: 'swimlane-beta LR\n  subgraph You\n    a[Report<br/>BRPROBE]\n  end',
    labelContains: ['Report', 'BRPROBE'],
  },
  gantt: {
    source: 'gantt\n  title Plan<br/>BRPROBE\n  section Sec<br/>BRPROBE\n  Task<br/>BRPROBE :done, 2024-01-01, 30d',
    labelContains: ['Task', 'BRPROBE'],
  },
  pie: {
    source: 'pie\n  "a<br/>BRPROBE" : 1\n  "b" : 2',
    labelContains: ['a', 'BRPROBE'],
  },
  quadrant: {
    source: 'quadrantChart\n  A<br/>BRPROBE: [0.3, 0.6]',
    labelContains: ['A', 'BRPROBE'],
  },
  sankey: {
    source: 'sankey-beta\nA<br/>BRPROBE,B,10\nB,C,5',
    labelContains: ['A', 'BRPROBE'],
  },
  xychart: {
    source: 'xychart-beta\n  title "T<br/>BRPROBE"\n  x-axis [a, b]\n  y-axis 0 --> 10\n  bar [1, 2]',
    labelContains: ['T', 'BRPROBE'],
  },
  block: {
    source: 'block-beta\n  columns 2\n  A["Label<br/>BRPROBE"] B',
    labelContains: ['Label', 'BRPROBE'],
  },
  packet: {
    source: 'packet\n  0-7: "A<br/>BRPROBE"\n  +8: "B"',
    labelContains: ['A', 'BRPROBE'],
  },
  kanban: {
    source: 'kanban\n  done[A]\n    t1[Task<br/>BRPROBE]',
    labelContains: ['Task', 'BRPROBE'],
  },
  radar: {
    source: 'radar-beta\n  axis a["A<br/>BRPROBE"], b["B"], c["C"]\n  curve x{1, 2, 3}\n  min 0\n  max 5',
    labelContains: ['A', 'BRPROBE'],
  },
  'event-modeling': {
    source: 'eventmodeling\n  tf 01 ui A<br/>BRPROBE',
    labelContains: ['A', 'BRPROBE'],
  },
  treemap: {
    source: 'treemap-beta\n"Root"\n  "Child<br/>BRPROBE": 10',
    labelContains: ['Child', 'BRPROBE'],
  },
  venn: {
    source: 'venn-beta\n  set A<br/>BRPROBE\n  set B',
    labelContains: ['A', 'BRPROBE'],
  },
  ishikawa: {
    source: 'ishikawa-beta\n  Effect<br/>BRPROBE\n  Category\n    Cause',
    labelContains: ['Effect', 'BRPROBE'],
  },
  wardley: {
    source: 'wardley-beta\ntitle Map<br/>BRPROBE\nanchor A [0.9, 0.8]',
    labelContains: ['Map', 'BRPROBE'],
  },
  cynefin: {
    source: 'cynefin-beta\n  clear\n  "a<br/>BRPROBE"',
    labelContains: ['a', 'BRPROBE'],
  },
};

describe('br line breaks render as tspans across every family', () => {
  beforeAll(async () => {
    await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
    __setWasmModuleLoaderForTests(async () => (await import('../pkg/xmermaid_wasm.js')) as never);
  });

  for (const [family, { source, labelContains }] of Object.entries(CASES)) {
    it(`draws ${family} labels with real line breaks`, async () => {
      const renderer = new XMermaid({ container: document.createElement('div') });
      const { svg } = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });

      const visibleText = svg.textContent ?? '';
      expect(visibleText).not.toContain('<br');

      const labelled = [...svg.querySelectorAll('text')]
        .filter(text => labelContains.every(part => (text.textContent ?? '').includes(part)));
      expect(labelled, `${family} label text element not found`).not.toBeNull();
      expect(labelled.length, `${family} label text elements`).toBeGreaterThan(0);

      const lineCounts = labelled.map(text => text.querySelectorAll('tspan').length);
      expect(
        Math.max(...lineCounts),
        `${family} label should split into tspans (got ${lineCounts.join(',')})`,
      ).toBeGreaterThanOrEqual(2);
    });
  }

  it('renders the gantt title above the timeline', async () => {
    // Regression: the gantt layout reserved a title band but the renderer
    // never drew it, so `title` was parsed, sanitized, and invisible.
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement('gantt\n  title Plan<br/>BRPROBE\n  section S\n  Task :done, 2024-01-01, 30d', { theme: LIGHT_THEME });
    expect(svg.textContent).toContain('Plan');
    expect(svg.textContent).toContain('BRPROBE');
    const title = [...svg.querySelectorAll('text')]
      .find(text => (text.textContent ?? '').includes('BRPROBE')
        && (text.textContent ?? '').includes('Plan')
        && !((text.textContent ?? '').includes('Task')));
    expect(title?.querySelectorAll('tspan').length).toBeGreaterThanOrEqual(2);
  });

  it('keeps every label line inside the viewBox across all families', async () => {
    // A structural tspan count says nothing about geometry: lines can clip
    // off-canvas when the layout reserved single-line space. Assert every
    // positioned tspan stays within the rendered box.
    for (const { source } of Object.values(CASES)) {
      const renderer = new XMermaid({ container: document.createElement('div') });
      const { svg } = await renderer.renderToSVGElement(source, { theme: LIGHT_THEME });
      const height = Number(svg.getAttribute('height') ?? 0);
      const width = Number(svg.getAttribute('width') ?? 0);
      for (const tspan of svg.querySelectorAll('text tspan')) {
        const x = Number(tspan.getAttribute('x'));
        const y = Number(tspan.getAttribute('y'));
        if (!Number.isFinite(x) || !Number.isFinite(y)) continue;
        expect(y, `${source.slice(0, 40)}… tspan y=${y}`).toBeGreaterThanOrEqual(0);
        expect(y, `${source.slice(0, 40)}… tspan y=${y}`).toBeLessThanOrEqual(height);
        expect(x, `${source.slice(0, 40)}… tspan x=${x}`).toBeGreaterThanOrEqual(0);
        expect(x, `${source.slice(0, 40)}… tspan x=${x}`).toBeLessThanOrEqual(width);
      }
    }
  });

  it('draws kanban subtitles and keeps cards in a column non-overlapping', async () => {
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement(
      'kanban\n  todo[T]\n    t1[Plain]\n    t2[Meta]@{ assigned: bob, priority: high }',
      { theme: LIGHT_THEME },
    );
    expect(svg.textContent).toContain('@bob · !high');
    const cards = [...svg.querySelectorAll('.kanban-task')]
      .map(rect => ({ y: Number(rect.getAttribute('y')), h: Number(rect.getAttribute('height')) }))
      .sort((a, b) => a.y - b.y);
    for (let i = 1; i < cards.length; i++) {
      expect(cards[i]!.y, `kanban card ${i} overlaps card ${i - 1}`).toBeGreaterThanOrEqual(cards[i - 1]!.y + cards[i - 1]!.h - 0.01);
    }
    // The subtitle sits inside the taller meta card. The previous
    // attribute-reading painter was handed no y attribute here and silently
    // defaulted to 0, painting the label outside the viewBox.
    const subtitleLabel = svg.querySelector('.kanban-task-subtitle-label')!;
    const subtitleY = Number(subtitleLabel.getAttribute('y'));
    const metaCard = cards[1]!;
    expect(Number.isFinite(subtitleY)).toBe(true);
    expect(subtitleY).toBeGreaterThan(metaCard.y);
    expect(subtitleY).toBeLessThan(metaCard.y + metaCard.h);
  });

  it('draws wardley evolution arrows with labels and keeps them inside the plot', async () => {
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement(
      'wardley-beta\ntitle Map\ncomponent Tea [0.3, 0.6]\nevolve Tea 0.8 [Commodity]',
      { theme: LIGHT_THEME },
    );
    const arrows = svg.querySelectorAll('.wardley-evolution');
    expect(arrows.length).toBe(1);
    const arrow = arrows[0]!;
    expect(arrow.getAttribute('stroke-dasharray')).toBeTruthy();
    // Geometry gate: the arrow starts at the component, stays level, and ends
    // inside the plot area.
    const x1 = Number(arrow.getAttribute('x1'));
    const x2 = Number(arrow.getAttribute('x2'));
    const y1 = Number(arrow.getAttribute('y1'));
    const y2 = Number(arrow.getAttribute('y2'));
    expect(x2).toBeGreaterThan(x1);
    expect(y1).toBe(y2);
    const width = Number(svg.getAttribute('width'));
    expect(x2).toBeLessThanOrEqual(width);
    expect(svg.textContent).toContain('Commodity');
  });

  it('draws sankey link values when showValues is configured', async () => {
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg, diagnostics } = await renderer.renderToSVGElement(
      'sankey-beta\nconfig:\n  showValues: true\nA,B,10\nB,C,5',
      { theme: LIGHT_THEME },
    );
    expect((diagnostics ?? []).filter(d => d.severity === 'error')).toEqual([]);
    expect(svg.querySelectorAll('.sankey-link-value').length).toBe(2);
    expect(svg.textContent).toContain('10');
    // Unknown config keys warn without blocking.
    const warned = await renderer.renderToSVGElement(
      'sankey-beta\nconfig:\n  showValues: true\n  nodeWidth: 20\nA,B,10',
      { theme: LIGHT_THEME },
    );
    expect((warned.diagnostics ?? []).filter(d => d.severity === 'error')).toEqual([]);
    expect((warned.diagnostics ?? []).some(d => d.severity === 'warning' && /nodeWidth/.test(d.message))).toBe(true);
  });

  it('renders zenuml create/destroy with visible lifeline messages', async () => {
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg, diagnostics } = await renderer.renderToSVGElement(
      'zenuml\n  A->>B: hello\n  destroy B\n  create C\n  A->C: welcome',
      { theme: LIGHT_THEME },
    );
    expect((diagnostics ?? []).filter(d => d.severity === 'error')).toEqual([]);
    expect(svg.textContent).toContain('hello');
    expect(svg.textContent).toContain('welcome');
    expect(svg.textContent).not.toContain('<br');
  });

  it('renders class notes as dashed-linked boxes with the note text visible', async () => {
    // Regression: `note for X "text"` used to be accepted and silently
    // skipped — the text never reached the SVG.
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement(
      'classDiagram\n  class Animal\n  note for Animal "Animals are living beings"\n  class Duck\n  Animal <|-- Duck',
      { theme: LIGHT_THEME },
    );
    expect(svg.textContent).toContain('Animals are living beings');
  });

  it('wraps sequence notes on explicit line breaks', async () => {
    // Regression: wrap_text folded the sanitized newline into a single line,
    // so the break was present in the string but invisible in the SVG.
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement(
      'sequenceDiagram\n  Alice->>Bob: hi\n  Note over Alice,Bob: first line<br/>second line',
      { theme: LIGHT_THEME },
    );
    const note = [...svg.querySelectorAll('text')]
      .find(text => (text.textContent ?? '').includes('first line'));
    expect(note?.querySelectorAll('tspan').length).toBeGreaterThanOrEqual(2);
  });

  it('stacks cynefin items without overlap in every domain', async () => {
    // Regression: the confusion domain's 24px item pitch overlapped even
    // single-line items by 2px, and multi-line items (39px tall) overlapped
    // the next item by 8.5px.
    const renderer = new XMermaid({ container: document.createElement('div') });
    const { svg } = await renderer.renderToSVGElement([
      'cynefin-beta',
      'confusion',
      '"L1a<br/>L1b"',
      '"L2"',
      '"L3"',
      'clear',
      '"C1a<br/>C1b"',
      '"C2"',
    ].join('\n'), { theme: LIGHT_THEME });
    const boxes = [...svg.querySelectorAll('.cynefin-item rect')]
      .map(rect => ({ y: Number(rect.getAttribute('y')), h: Number(rect.getAttribute('height')) }))
      .sort((a, b) => a.y - b.y);
    expect(boxes.length).toBeGreaterThanOrEqual(5);
    for (let i = 1; i < boxes.length; i++) {
      expect(boxes[i]!.y, `item ${i} overlaps item ${i - 1}`).toBeGreaterThanOrEqual(boxes[i - 1]!.y + boxes[i - 1]!.h - 0.01);
    }
  });
});
