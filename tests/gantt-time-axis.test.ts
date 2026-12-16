
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasm, * as wasm from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { __setWasmModuleLoaderForTests } from '../src/wasm';

beforeAll(async () => {
  await initWasm({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasm as never);
});

const source = [
  'gantt', '  dateFormat YYYY-MM-DD', '  axisFormat %m/%d', '  section 接单与交付',
  '  长任务名字不应改变时长 :t1, 2024-02-28, 1d',
  '  用时两天 :t2, after t1, 2d',
  '  确认交付 :milestone, 2024-03-04, 0d',
].join('\n');

describe('civil Gantt timeline through real WASM and SVG', () => {
  it('has a real civil axis, and leaves captions outside the scaled bars', async () => {
    const d = new XMermaid({ container: document.createElement('div') });
    const { svg } = await d.renderToSVGElement(source);
    const bars = Array.from(svg.querySelectorAll('.gantt-bar'));
    const labels = Array.from(svg.querySelectorAll('.gantt-task-label'));
    expect(svg.querySelector('.gantt-axis')).not.toBeNull();
    expect([...svg.querySelectorAll('.gantt-tick')].map(t => t.textContent)).toContain('02/28');
    expect(bars).toHaveLength(2);
    expect(labels).toHaveLength(3);
    const width = (i: number) => Number(bars[i].getAttribute('width'));
    expect(width(1) / width(0)).toBeCloseTo(2, 8);
    expect(svg.querySelectorAll('.gantt-milestone')).toHaveLength(1);
  });
});

