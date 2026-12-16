import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, {
  get_diagram_type as getDiagramType,
  parse_dsl as parseDsl,
  render_with_config as renderWithConfig,
} from '../pkg/xmermaid_wasm.js';

// Mermaid coordinate order: https://mermaid.js.org/syntax/wardley.html
const SOURCE = `wardley-beta
title Tea shop value chain
anchor Business [0.95, 0.63]
component Tea [0.63, 0.81]
component Kettle [0.43, 0.35]
Business -> Tea
Tea -> Kettle`;

describe('Wardley Map real WASM contract', () => {
  beforeAll(async () => {
    await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  });

  it('preserves coordinate-based anchors, components, and dependencies', () => {
    const astJson = parseDsl(SOURCE);
    const ast = JSON.parse(astJson) as {
      type: string;
      title: string;
      components: { id: string; label: string; x: number; y: number; anchor: boolean }[];
      dependencies: { from: string; to: string }[];
    };
    const layout = renderWithConfig(SOURCE, null) as {
      wardley: {
        title: string;
        plot: { x: number; y: number; width: number; height: number };
        components: { id: string; anchor: boolean; center: { x: number; y: number } }[];
        dependencies: { from: string; to: string }[];
      };
    };

    expect(ast).toMatchObject({ type: 'wardley', title: 'Tea shop value chain' });
    expect(ast.components).toEqual(expect.arrayContaining([
      { id: 'Business', label: 'Business', x: .63, y: .95, anchor: true },
      { id: 'Tea', label: 'Tea', x: .81, y: .63, anchor: false },
    ]));
    expect(ast.dependencies).toEqual([{ from: 'Business', to: 'Tea', kind: 'dependency' }, { from: 'Tea', to: 'Kettle', kind: 'dependency' }]);
    expect(getDiagramType(astJson)).toBe('wardley');
    expect(layout.wardley.title).toBe('Tea shop value chain');
    expect(layout.wardley.components).toHaveLength(3);
    expect(layout.wardley.dependencies).toHaveLength(2);
    const spot = layout.wardley.components.find(component => component.id === 'Business');
    const plot = layout.wardley.plot;
    expect(spot?.anchor).toBe(true);
    expect(spot?.center.x).toBeCloseTo(plot.x + .63 * plot.width, 7);
    expect(spot?.center.y).toBeCloseTo(plot.y + (1 - .95) * plot.height, 7);
  });
  it('preserves source/target identity, direction and labels through WASM', () => {
    const src = SOURCE.replace('Business -> Tea', 'Business +< Tea').replace('Tea -> Kettle', "Tea +'backup'<> Kettle");
    const expected = [{ from: 'Business', to: 'Tea', kind: 'reverse_flow' },
      { from: 'Tea', to: 'Kettle', kind: 'bidirectional_flow', label: 'backup' }];
    expect(JSON.parse(parseDsl(src)).dependencies).toEqual(expected);
    expect(renderWithConfig(src, null).wardley.dependencies).toEqual(expected);
  });
  it('carries explicit caption offsets without changing normalized coordinates or port ownership', () => {
    const source = SOURCE.replace('component Tea [0.63, 0.81]', 'component Tea [0.63, 0.81] label [-50.5,10]');
    const ast = JSON.parse(parseDsl(source));
    expect(ast.components[1]).toMatchObject({ id: 'Tea', x: .81, y: .63, label_offset: { x: -50.5, y: 10 } });
    const original = renderWithConfig(SOURCE, null).wardley;
    const augmented = renderWithConfig(source, null).wardley;
    expect(augmented.components[1].center).toEqual(original.components[1].center);
    expect(augmented.components[1].label_offset).toEqual({ x: -50.5, y: 10 });
    expect(augmented.dependencies).toEqual(original.dependencies);
  });
  it('maps each independent note through the public layout contract without moving nodes or relation ports', () => {
    const source = SOURCE + '\nnote "Check kettle supply" [.65,.55]\nnote "Keep capacity [备用]" [.15,.9]';
    const baseline = renderWithConfig(SOURCE, null).wardley;
    const next = renderWithConfig(source, null).wardley;
    const { x, y, width, height } = baseline.plot;
    expect(baseline).not.toHaveProperty('notes');
    expect(next).toEqual({ ...baseline, notes: [
      { text: 'Check kettle supply', position: { x: x + .55 * width, y: y + (1 - .65) * height } },
      { text: 'Keep capacity [备用]', position: { x: x + .9 * width, y: y + (1 - .15) * height } },
    ] });
    expect(JSON.parse(parseDsl(source)).notes).toMatchObject([{ x: .55, y: .65 }, { x: .9, y: .15 }]);
  });
  it('renders official line comments without stripping quoted percent signs', () => {
    const source = 'wardley-beta\ntitle "SLA %% internal" %% trailing\ncomponent "SLA %% target" [0.3, 0.2] %% trailing';
    expect(JSON.parse(parseDsl(source))).toMatchObject({
      title: 'SLA %% internal',
      components: [{ id: 'SLA %% target', x: .2, y: .3 }],
    });
    expect(renderWithConfig(source, null)).toMatchObject({
      wardley: { components: [{ id: 'SLA %% target' }] },
    });
  });
});
