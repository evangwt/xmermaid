import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, {
  get_diagram_type as getDiagramType,
  parse_dsl as parseDsl,
  render_with_config as renderWithConfig,
} from '../pkg/xmermaid_wasm.js';

beforeAll(async () => {
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
});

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
});
