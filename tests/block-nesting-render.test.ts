import { beforeAll, describe, expect, it } from 'vitest';
import { SVGRenderer } from '../src/renderer/svg';
import { LIGHT_THEME } from '../src/types/theme';
import type { LayoutEdge, LayoutResult } from '../src/types/layout';

beforeAll(() => {
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true,
    value: () => null,
  });
});

function nestedBlockLayout(): LayoutResult {
  const edges: LayoutEdge[] = [
    {
      from: 'group',
      to: 'C',
      waypoints: [{ x: 250, y: 190 }, { x: 250, y: 320 }],
      style: 'arrow',
    },
    {
      from: 'A',
      to: 'B',
      waypoints: [{ x: 170, y: 160 }, { x: 330, y: 160 }],
      style: 'arrow',
    },
  ];
  return {
    nodes: [],
    edges,
    dimensions: { width: 520, height: 440 },
    block_diagram: {
      columns: 2,
      blocks: [
        {
          id: 'group',
          label: 'Backend\ntier',
          span: 2,
          columns: 2,
          bounds: { x: 100, y: 100, width: 300, height: 180 },
          children: [
            {
              id: 'A',
              label: 'A',
              span: 1,
              bounds: { x: 112, y: 152, width: 128, height: 72 },
            },
            {
              id: 'B',
              label: 'B',
              span: 1,
              bounds: { x: 260, y: 152, width: 128, height: 72 },
            },
          ],
        },
        {
          id: 'C',
          label: 'C',
          span: 1,
          bounds: { x: 100, y: 320, width: 140, height: 72 },
        },
      ],
    },
  };
}

describe('nested block diagram rendering', () => {
  it('draws containers first, then relationships, then leaf cells', () => {
    const svg = new SVGRenderer(LIGHT_THEME).render(nestedBlockLayout());
    const diagram = svg.querySelector('.block-diagram')!;
    const children = Array.from(diagram.children);
    const indexOfClass = (name: string): number =>
      children.findIndex(child => child.classList.contains(name));
    const containerIndex = indexOfClass('block-composite');
    const edgeIndex = indexOfClass('block-relationship');
    const nodeIndex = indexOfClass('block-node');
    expect(containerIndex).toBeGreaterThanOrEqual(0);
    expect(edgeIndex).toBeGreaterThan(containerIndex);
    expect(nodeIndex).toBeGreaterThan(edgeIndex);
    // Two frames (one per nested level) and three leaf cells.
    expect(diagram.querySelectorAll('.block-composite').length).toBe(1);
    expect(diagram.querySelectorAll('.block-node').length).toBe(3);
    expect(diagram.querySelectorAll('.block-relationship').length).toBe(2);
  });

  it('renders the composite frame with the subgraph theme and a real multi-line label', () => {
    const svg = new SVGRenderer(LIGHT_THEME).render(nestedBlockLayout());
    const composite = svg.querySelector('.block-composite')!;
    expect(composite.getAttribute('id')).toBe('block-group');
    const frame = composite.querySelector('.block-composite-frame')!;
    expect(frame.getAttribute('fill')).toBe(LIGHT_THEME.colors.subgraphFill);
    expect(frame.getAttribute('stroke')).toBe(LIGHT_THEME.colors.subgraphStroke);
    expect(frame.getAttribute('x')).toBe('100');
    expect(frame.getAttribute('width')).toBe('300');

    const label = composite.querySelector('.block-composite-label')!;
    expect(label.textContent).toBe('Backendtier');
    expect(label.querySelectorAll('tspan')).toHaveLength(2);
    expect(label.querySelector('tspan')!.textContent).toBe('Backend');
  });

  it('keeps nested leaves addressable by id while anonymous containers stay anonymous', () => {
    const layout = nestedBlockLayout();
    layout.block_diagram!.blocks.push({
      id: '',
      label: '',
      span: 1,
      columns: 1,
      bounds: { x: 300, y: 320, width: 120, height: 100 },
      children: [
        {
          id: 'D',
          label: 'D',
          span: 1,
          bounds: { x: 312, y: 332, width: 96, height: 72 },
        },
      ],
    });
    const svg = new SVGRenderer(LIGHT_THEME).render(layout);
    const containers = svg.querySelectorAll('.block-composite');
    expect(containers).toHaveLength(2);
    expect(containers[1]!.getAttribute('id')).toBeNull();
    expect(svg.querySelector('#node-D')).not.toBeNull();
    expect(svg.querySelector('#block-group')).not.toBeNull();
  });
});
