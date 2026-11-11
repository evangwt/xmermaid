import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, {
  get_diagram_type as getDiagramType,
  parse_dsl as parseDsl,
  render_with_config as renderWithConfig,
} from '../pkg/xmermaid_wasm.js';

const SOURCE = `block-beta
  columns 3
  A B C
  Wide:2 D
  A --> B`;

const NESTED_SOURCE = `block-beta
  columns 2
  block:group["Backend"]:2
    columns 2
    A B
  end
  C
  group --> C
  A --> B`;

describe('Block Diagram real WASM contract', () => {
  beforeAll(async () => {
    await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  });

  it('parses, identifies, and lays out a flat grid with spans and relationships', () => {
    const astJson = parseDsl(SOURCE);
    const ast = JSON.parse(astJson) as {
      type: string;
      columns: number;
      blocks: { id: string; label: string; span: number }[];
      relationships: { from: string; to: string; arrow_at_target: boolean }[];
    };

    expect(ast).toMatchObject({ type: 'block', columns: 3 });
    expect(ast.blocks).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: 'A', label: 'A', span: 1 }),
      expect.objectContaining({ id: 'Wide', label: 'Wide', span: 2 }),
    ]));
    expect(ast.relationships).toEqual([{ from: 'A', to: 'B', arrow_at_target: true }]);
    expect(getDiagramType(astJson)).toBe('block');

    const layout = renderWithConfig(SOURCE, null) as {
      block_diagram: { columns: number; blocks: { id: string; bounds: { width: number } }[] };
      edges: { from: string; to: string }[];
    };
    expect(layout.block_diagram.columns).toBe(3);
    expect(layout.block_diagram.blocks.find(block => block.id === 'Wide')!.bounds.width)
      .toBeGreaterThan(layout.block_diagram.blocks.find(block => block.id === 'A')!.bounds.width);
    expect(layout.edges).toContainEqual(expect.objectContaining({ from: 'A', to: 'B' }));
  });

  it('parses and lays out nested composite blocks with their own grid', () => {
    const astJson = parseDsl(NESTED_SOURCE);
    const ast = JSON.parse(astJson) as {
      type: string;
      columns: number;
      blocks: {
        id: string;
        label: string;
        span: number;
        columns?: number;
        children?: { id: string; column: number }[];
      }[];
      relationships: { from: string; to: string }[];
    };

    expect(ast).toMatchObject({ type: 'block', columns: 2 });
    expect(ast.blocks).toHaveLength(2);
    const group = ast.blocks[0]!;
    expect(group).toMatchObject({
      id: 'group',
      label: 'Backend',
      span: 2,
      columns: 2,
    });
    expect(group.children?.map(child => child.id)).toEqual(['A', 'B']);
    expect(group.children?.map(child => child.column)).toEqual([0, 1]);
    expect(ast.relationships).toEqual([
      { from: 'group', to: 'C', arrow_at_target: true },
      { from: 'A', to: 'B', arrow_at_target: true },
    ]);
    expect(getDiagramType(astJson)).toBe('block');

    interface Bounds { x: number; y: number; width: number; height: number }
    const layout = renderWithConfig(NESTED_SOURCE, null) as {
      block_diagram: {
        columns: number;
        blocks: {
          id: string;
          bounds: Bounds;
          columns?: number;
          children?: { id: string; bounds: Bounds }[];
        }[];
      };
      edges: { from: string; to: string; waypoints: { x: number; y: number }[] }[];
      dimensions: { width: number; height: number };
    };

    expect(layout.block_diagram.columns).toBe(2);
    expect(layout.block_diagram.blocks).toHaveLength(2);
    const groupLayout = layout.block_diagram.blocks[0]!;
    expect(groupLayout.id).toBe('group');
    expect(groupLayout.columns).toBe(2);
    expect(groupLayout.children).toHaveLength(2);
    expect(groupLayout.bounds.height).toBeGreaterThan(72);

    const [aLayout, bLayout] = groupLayout.children!;
    for (const child of [aLayout!, bLayout!]) {
      expect(child.bounds.x).toBeGreaterThanOrEqual(groupLayout.bounds.x);
      expect(child.bounds.y).toBeGreaterThanOrEqual(groupLayout.bounds.y);
      expect(child.bounds.x + child.bounds.width)
        .toBeLessThanOrEqual(groupLayout.bounds.x + groupLayout.bounds.width + 0.01);
      expect(child.bounds.y + child.bounds.height)
        .toBeLessThanOrEqual(groupLayout.bounds.y + groupLayout.bounds.height + 0.01);
    }
    expect(aLayout!.bounds.x).toBeLessThan(bLayout!.bounds.x);
    expect(layout.dimensions.width).toBeGreaterThanOrEqual(
      groupLayout.bounds.x + groupLayout.bounds.width,
    );
    expect(layout.dimensions.height).toBeGreaterThanOrEqual(
      groupLayout.bounds.y + groupLayout.bounds.height,
    );

    const groupEdge = layout.edges.find(edge => edge.from === 'group' && edge.to === 'C')!;
    expect(groupEdge.waypoints[0]!.x).toBeCloseTo(
      groupLayout.bounds.x + groupLayout.bounds.width / 2,
      2,
    );
    const nestedEdge = layout.edges.find(edge => edge.from === 'A' && edge.to === 'B')!;
    expect(nestedEdge.waypoints[0]!.x).toBeCloseTo(
      aLayout!.bounds.x + aLayout!.bounds.width / 2,
      2,
    );
  });
});
