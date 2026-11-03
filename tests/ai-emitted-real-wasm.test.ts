import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, { render_with_config as renderWithConfig } from '../pkg/xmermaid_wasm.js';
import { normalizeSource } from '../src/normalize';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
});

function layoutFor(source: string): any {
  return renderWithConfig(source, null) as any;
}

describe('AI-emitted syntax real WASM contract', () => {
  // Regression: the sequence arrow table used to omit `->`, `-->`, `-x`, and
  // the canonical bidirectional `<<->>`, so the most common AI arrows threw a
  // parse error and failed the whole diagram. Every Mermaid arrow now parses.
  it('parses every sequence arrow form, including the no-head and cross lines', () => {
    const layout = layoutFor([
      'sequenceDiagram',
      '  A->>B: solid-head',
      '  A-->>B: dashed-head',
      '  A->B: solid-line',
      '  A-->B: dashed-line',
      '  A-xB: solid-cross',
      '  A--xB: dashed-cross',
      '  A-)B: solid-open',
      '  A--)B: dashed-open',
    ].join('\n'));
    expect(layout.sequence.messages).toMatchObject([
      { from: 'A', to: 'B', label: 'solid-head', dashed: false, end_marker: 'arrow' },
      { from: 'A', to: 'B', label: 'dashed-head', dashed: true, end_marker: 'arrow' },
      { from: 'A', to: 'B', label: 'solid-line', dashed: false, end_marker: 'none' },
      { from: 'A', to: 'B', label: 'dashed-line', dashed: true, end_marker: 'none' },
      { from: 'A', to: 'B', label: 'solid-cross', dashed: false, end_marker: 'cross' },
      { from: 'A', to: 'B', label: 'dashed-cross', dashed: true, end_marker: 'cross' },
      { from: 'A', to: 'B', label: 'solid-open', dashed: false, end_marker: 'open' },
      { from: 'A', to: 'B', label: 'dashed-open', dashed: true, end_marker: 'open' },
    ]);
  });

  it('parses canonical and legacy bidirectional arrows without stray participants', () => {
    const layout = layoutFor([
      'sequenceDiagram',
      '  A<<->>B: canonical',
      '  A<<-->>B: canonical-dashed',
      '  A<->B: legacy',
    ].join('\n'));
    expect(layout.sequence.messages).toMatchObject([
      { from: 'A', to: 'B', label: 'canonical', bidirectional: true, end_marker: 'arrow' },
      { from: 'A', to: 'B', label: 'canonical-dashed', dashed: true, bidirectional: true },
      { from: 'A', to: 'B', label: 'legacy', bidirectional: true, end_marker: 'none' },
    ]);
  });

  // Regression: `direction LR` and `note for X "…"` used to throw
  // "Invalid class statement" and failed the whole class diagram.
  it('accepts class direction directives and applies them to the layout', () => {
    const vertical = layoutFor('classDiagram\n  direction TB\n  A --> B\n  B --> C');
    expect(vertical.nodes).toHaveLength(3);
    // A top-to-bottom chain stacks nodes by increasing y.
    const ys = vertical.nodes.map((node: any) => node.center.y);
    expect(ys[0]).toBeLessThan(ys[1]);
    expect(ys[1]).toBeLessThan(ys[2]);
  });

  it('defaults class diagrams to left-to-right when no direction is given', () => {
    const layout = layoutFor('classDiagram\n  A --> B');
    const xs = layout.nodes.map((node: any) => node.center.x);
    expect(xs[0]).toBeLessThan(xs[1]);
  });

  it('rejects an invalid class direction', () => {
    expect(() => layoutFor('classDiagram\n  direction XY\n  A --> B')).toThrow(/direction/i);
  });

  it('parses every class note form without failing the diagram', () => {
    for (const note of ['note for A "hello"', 'note left of A "hi"', 'note right of A "hi"', 'note "floating"']) {
      const layout = layoutFor(`classDiagram\n  class A\n  ${note}\n  A --> B`);
      // Notes used to be skipped; they now render, so the note box joins the
      // two class boxes (floating notes attach to the first class).
      expect(layout.nodes, note).toHaveLength(3);
    }
  });

  // Regression: a quadrant point-to-point connector `A --> B` used to be fed
  // to the point parser, which requires `[x, y]` and threw.
  it('accepts quadrant point-to-point connectors while keeping the points', () => {
    const layout = layoutFor([
      'quadrantChart',
      '  A: [0.3, 0.6]',
      '  B: [0.7, 0.2]',
      '  A --> B',
    ].join('\n'));
    expect(layout.quadrant_chart.points).toHaveLength(2);
    expect(layout.quadrant_chart.points.map((point: any) => point.label)).toEqual(['A', 'B']);
  });

  // Regression: `::icon(fa fa-book) Docs` on one line used to throw
  // "Unbalanced or unsupported mindmap shape delimiters" because the icon
  // parens were mistaken for a node shape.
  it('accepts a mindmap icon prefix on the same line as its label', () => {
    const layout = layoutFor('mindmap\n  root((M))\n    ::icon(fa fa-book) Docs\n    ::icon(fa fa-cog) Settings');
    // The mindmap layout folds the icon into the node label as a `fa:fa-*`
    // prefix (later interpreted as a FontAwesome icon by the renderer).
    expect(layout.nodes).toMatchObject([
      { id: 'mindmap-0', label: 'M', shape: 'Circle' },
      { id: 'mindmap-1', label: 'fa:fa-book Docs' },
      { id: 'mindmap-2', label: 'fa:fa-cog Settings' },
    ]);
  });

  it('still accepts a mindmap icon on its own line', () => {
    const layout = layoutFor('mindmap\n  root((M))\n    Docs\n    ::icon(fa fa-book)');
    expect(layout.nodes[1]).toMatchObject({ label: 'fa:fa-book Docs' });
  });

  // Regression: a top-level concurrent-region separator `--` used to be fed to
  // the transition parser and threw. Regions are flattened; the support
  // analyzer surfaces a warning so the flattening is not silent.
  it('accepts a state concurrent-region separator and keeps both regions', () => {
    const layout = layoutFor([
      'stateDiagram-v2',
      '  [*] --> A',
      '  A --> B',
      '  --',
      '  B --> C',
    ].join('\n'));
    const ids = layout.nodes.map((node: any) => node.id);
    expect(ids).toEqual(expect.arrayContaining(['A', 'B', 'C']));
  });

  // Regression: a boundary container that opens its block on the same line
  // (`Enterprise_Boundary(b, "B") {`) used to feed the trailing brace to the
  // argument parser and throw.
  it('accepts a C4 boundary whose block opens on the call line', () => {
    const layout = layoutFor([
      'C4Context',
      '  Enterprise_Boundary(b, "B") {',
      '    System(s, "S")',
      '  }',
    ].join('\n'));
    const labels = layout.nodes.map((node: any) => node.label);
    expect(labels).toEqual(expect.arrayContaining(['S']));
  });

  // Regression: treemap depth was computed against a fixed four-space step, so
  // the common two-space AI indentation threw. Depth is now relative.
  it('accepts two-space treemap indentation and infers relative depth', () => {
    const layout = layoutFor(['treemap-beta', '"Root"', '  "Child": 10'].join('\n'));
    expect(layout.treemap.nodes).toHaveLength(2);
    expect(layout.treemap.nodes.map((node: any) => node.depth)).toEqual([0, 1]);
  });

  // Regression: kanban ids were validated as ASCII block identifiers, so a
  // Chinese board threw. Ids now accept any Unicode alphanumeric run.
  it('accepts non-ASCII kanban column and card ids', () => {
    const layout = layoutFor(['kanban', '  完成[Done]', '    任务[Task]'].join('\n'));
    expect(layout.kanban_board.columns).toHaveLength(1);
    expect(layout.kanban_board.columns[0]).toMatchObject({ id: '完成', label: 'Done' });
    expect(layout.kanban_board.columns[0].tasks[0]).toMatchObject({ id: '任务', label: 'Task' });
  });

  // Regression: quadrant `classDef` used `fill`, which the point style parser
  // rejected (it only knew `color`), and the class reference after the
  // coordinates (`[..]:::cls`) was not parsed at all — both threw.
  it('applies a quadrant classDef fill to a trailing :::class point', () => {
    const layout = layoutFor([
      'quadrantChart',
      '  classDef hot fill:#ff0000',
      '  A: [0.3, 0.6]:::hot',
      '  B: [0.7, 0.2]',
    ].join('\n'));
    expect(layout.quadrant_chart.points).toHaveLength(2);
    expect(layout.quadrant_chart.points[0]).toMatchObject({ label: 'A', fill_color: '#ff0000' });
    expect(layout.quadrant_chart.points[1]).toMatchObject({ label: 'B' });
  });

  it('applies a quadrant classDef to a leading :::class point', () => {
    const layout = layoutFor([
      'quadrantChart',
      '  classDef hot fill:#00ff00',
      '  A:::hot: [0.3, 0.6]',
    ].join('\n'));
    expect(layout.quadrant_chart.points[0]).toMatchObject({ label: 'A', fill_color: '#00ff00' });
  });

  // Regression: AI-emitted arrows often use a smart (en/em) or full-width dash
  // instead of the ASCII hyphen. `normalizeSource` folds the dash run only when
  // it forms an arrow head, so the canonical `->` reaches the Rust parser.
  it('renders every smart/full-width dash arrow after normalization', () => {
    for (const dash of ['\u2013', '\u2014', '\u2212', '\uFF0D']) {
      const layout = layoutFor(normalizeSource(`flowchart TD\n  A ${dash}> B`).text);
      expect(layout.nodes.map((node: any) => node.id), dash).toEqual(['A', 'B']);
      expect(layout.edges, dash).toHaveLength(1);
    }
  });

  it('renders a source with a leading UTF-8 BOM after normalization', () => {
    const layout = layoutFor(normalizeSource('\uFEFFflowchart TD\n  A --> B').text);
    expect(layout.nodes.map((node: any) => node.id)).toEqual(['A', 'B']);
  });

  // Regression: `A -->|a \| b| B` used to close the edge label at the escaped
  // pipe and throw "unterminated label"; the lexer now honours the backslash.
  it('reads a backslash-escaped pipe inside an edge label without closing it', () => {
    const layout = layoutFor('flowchart TD\n  A -->|a \\| b| B');
    expect(layout.edges).toHaveLength(1);
    expect(layout.edges[0]).toMatchObject({ label: 'a | b' });
  });

  // Regression: a standalone `<<interface>> A` line (no surrounding class
  // block) used to throw "Invalid class statement".
  it('accepts a standalone class stereotype annotation line', () => {
    const layout = layoutFor([
      'classDiagram',
      '  <<interface>> A',
      '  A <|-- B',
    ].join('\n'));
    expect(layout.nodes.map((node: any) => node.id)).toEqual(['A', 'B']);
  });

  // Regression: zenuml `participant`/`actor` declarations used to be rejected.
  it('accepts explicit zenuml participant declarations', () => {
    const layout = layoutFor('zenuml\n  participant A\n  A->B: x');
    expect(layout.sequence.participants.map((participant: any) => participant.id)).toEqual(['A', 'B']);
  });

// Class notes used to be accepted and silently skipped; they now lower to
// note-box nodes dashed-linked to their target class.
it('lowers class notes to dashed-linked note boxes', () => {
  const layout = layoutFor('classDiagram\n  class Animal\n  note for Animal "remember this"\n  class Duck\n  Animal <|-- Duck');
  const noteNode = layout.nodes.find((node: any) => node.id === 'class-note-0');
  expect(noteNode).toMatchObject({ label: 'remember this' });
  const noteEdge = layout.edges.find((edge: any) => edge.from === 'class-note-0');
  expect(noteEdge).toMatchObject({ to: 'Animal', style: 'dotted' });
});

it('wraps sequence note text on explicit line breaks', () => {
  const layout = layoutFor('sequenceDiagram\n  A->>B: hi\n  Note over A,B: one<br/>two');
  const note = layout.sequence.notes[0];
  expect(note.lines).toEqual(['one', 'two']);
  expect(note.bounds.height).toBeGreaterThan(36);
});

// ZenUML control blocks lower onto the sequence layout as frames; `if` is an
// alt frame, `} else {` stays one frame with an Else divider.
it('lowers zenuml control blocks onto sequence frames', () => {
  const layout = layoutFor([
    'zenuml',
    '  A->B: call',
    '  if (ok) {',
    '    A->B: yes',
    '  } else {',
    '    B-->A: no',
    '  }',
    '  loop retry {',
    '    B->A: again',
    '  }',
  ].join('\n'));
  expect(layout.sequence.blocks.map((block: any) => block.kind)).toEqual(['alt', 'loop']);
  const alt = layout.sequence.blocks[0];
  expect(alt.label).toBe('ok');
  expect(alt.dividers.map((divider: any) => divider.label)).toEqual(['']);
});

// ZenUML `create` / `destroy` lower onto the sequence lifecycle events.
it('lowers zenuml lifecycle onto sequence create/destroy events', () => {
  const layout = layoutFor('zenuml\n  A->B: hi\n  destroy B\n  create C\n  A->C: again');
  expect(layout.sequence.messages.map((message: any) => message.to)).toEqual(['B', 'C']);
  // The destroyed lifeline terminates (sequence layout renders the stop
  // marker); the created column exists.
  expect(layout.sequence.lifelines.map((lifeline: any) => lifeline.participant)).toContain('C');
});

// Sequence-style `->>` / `-->>` arrows alias ZenUML call/return.
it('accepts zenuml multi-arrow forms as call/return aliases', () => {
  const layout = layoutFor('zenuml\n  A->>B: call\n  B-->>A: back');
  expect(layout.sequence.messages).toMatchObject([
    { from: 'A', to: 'B', label: 'call', dashed: false },
    { from: 'B', to: 'A', label: 'back', dashed: true },
  ]);
});

// Sankey `config:` showValues flows through to the layout.
it('passes sankey showValues config through to the layout', () => {
  const withValues = layoutFor('sankey-beta\nconfig:\n  showValues: true\nA,B,10\nB,C,5');
  expect(withValues.sankey.show_values).toBe(true);
  const without = layoutFor('sankey-beta\nA,B,10');
  expect(without.sankey.show_values).toBe(false);
});

// Wardley `evolve` produces a dashed-arrow geometry from the component to
// the target coordinate at the component's visibility.
it('computes wardley evolution arrow geometry', () => {
  const layout = layoutFor('wardley-beta\ncomponent A [0.3, 0.5]\nevolve A 0.8 [Evolved]');
  const wardley = layout.wardley;
  const component = wardley.components.find((item: any) => item.id === 'A');
  const evolution = wardley.evolutions[0];
  expect(evolution.from).toEqual(component.center);
  expect(evolution.to.y).toBe(component.center.y);
  expect(evolution.label).toBe('Evolved');
});

// Kanban `@{ assigned, priority }` becomes a card subtitle and grows the
// card; cards advance by real height so they never overlap.
it('renders kanban subtitles with taller cards and no overlap', () => {
  const layout = layoutFor([
    'kanban',
    '  todo[T]',
    '    t1[Plain]',
    '    t2[With meta]@{ ticket: X-1, assigned: bob, priority: high }',
  ].join('\n'));
  const tasks = layout.kanban_board.columns[0].tasks;
  expect(tasks[0].subtitle).toBeUndefined();
  expect(tasks[1].subtitle).toBe('@bob · !high');
  expect(tasks[1].bounds.height).toBeGreaterThan(tasks[0].bounds.height);
  expect(tasks[1].bounds.y).toBeGreaterThanOrEqual(tasks[0].bounds.y + tasks[0].bounds.height);
});
});
