import { beforeAll, describe, expect, it } from 'vitest';
import { SVGRenderer } from '../src/renderer/svg';
import type { LayoutResult, PacketFieldLayout } from '../src/types/layout';

beforeAll(() => {
  Object.defineProperty(HTMLCanvasElement.prototype, 'getContext', {
    configurable: true, value: () => null,
  });
});

function render(fields: PacketFieldLayout[]): SVGSVGElement {
  return new SVGRenderer().render({
    nodes: [], edges: [], dimensions: { width: 656, height: 210 },
    packet: { title: 'Test fields', fields },
  } as LayoutResult, 'packet');
}

describe('Packet caption ownership in crowded bit fields', () => {
  it('moves overflowing captions into matching visible notes without perturbing the bit grid', () => {
    const left = '状态序列号：用于区分本轮流程及下次交接的可追溯编号';
    const right = 'Cross-region verification and exception handling, manually reviewed';
    const fields = [
      { start: 0, end: 3, label: left, segments: [{ x: 40, y: 74, width: 72, height: 44 }] },
      { start: 4, end: 7, label: right, segments: [{ x: 112, y: 74, width: 72, height: 44 }] },
      { start: 8, end: 8, label: 'Flag', segments: [{ x: 184, y: 74, width: 18, height: 44 }] },
    ];
    const svg = render(fields);
    const positioned = [...svg.querySelectorAll('.packet-segment')];
    expect(positioned.map(x => [x.getAttribute('x'), x.getAttribute('width')])).toEqual([['40','72'],['112','72'],['184','18']]);
    expect(svg.querySelectorAll('.packet-field-label')).toHaveLength(0);
    const tags = [...svg.querySelectorAll('.packet-field-key')];
    const notes = [...svg.querySelectorAll('.packet-field-note')];
    expect(tags.map(x => [x.textContent,x.getAttribute('data-bit-range')])).toEqual([['1','0-3'], ['2','4-7'], ['3','8-8']]);
    expect(notes.map(x => x.getAttribute('data-bit-range'))).toEqual(['0-3','4-7','8-8']);
    expect(notes.map(x => x.textContent)).toEqual(['1 · 0–3: '+left, '2 · 4–7: '+right, '3 · 8: Flag']);
    expect(Number(svg.getAttribute('height'))).toBeGreaterThan(210);
    expect(Number(svg.getAttribute('width'))).toBe(656);
  });

  it('keeps a short field inline in one fitting segment, including across a row boundary', () => {
    const svg = render([
      { start: 31, end: 39, label: 'Payload', segments: [{ x: 598, y: 74, width: 18, height: 44 }, { x: 40, y: 130, width: 144, height: 44 }] },
    ]);
    const inline = svg.querySelector('.packet-field-label');
    expect(inline).toMatchObject({textContent: 'Payload'});
    expect(inline?.getAttribute('y')).toBe('152');
    expect(svg.querySelector('.packet-field-note')).toBeNull();
    expect(svg.getAttribute('height')).toBe('210');
  });
});
