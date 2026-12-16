
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasm, * as wasm from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { __setWasmModuleLoaderForTests } from '../src/wasm';
import { detectUnsupportedFeatures } from '../src/support';

beforeAll(async () => {
  await initWasm({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  __setWasmModuleLoaderForTests(async () => wasm as never);
});

describe('canonical Block arrow captions in the actual SDK', () => {
  const source = [
    'block', 'columns 3', 'A space B',
    'A-- "待核单" -->B', 'B -- "退回复核 → -->" --> A', 'A--"待核单"-->B',
  ].join('\n');

  it('admits the official text-link form before parsing', () => {
    expect(detectUnsupportedFeatures(source).filter(x => x.severity === 'error')).toEqual([]);
  });

  it('keeps both edges with repeated text associated with their own directed endpoints', async () => {
    const app = new XMermaid({ container: document.createElement('div') });
    const { svg } = await app.renderToSVGElement(source);
    const edges = [...svg.querySelectorAll('g.block-relationship')];
    expect(edges.map(g => [g.getAttribute('data-from'), g.getAttribute('data-to'),
      g.querySelector('title')?.textContent, !!g.querySelector('polygon')])).toEqual([
      ['A', 'B', '待核单', true], ['B', 'A', '退回复核 → -->', true], ['A', 'B', '待核单', true],
    ]);
    expect(edges.every(g => g.querySelector('path')?.getAttribute('d')?.length)).toBe(true);
    expect(new Set(edges.map(g => g.querySelector('path')!.getAttribute('d'))).size).toBe(3);
  });

  it('keeps unsupported styles, malformed relations and old block-beta excluded', () => {
    for (const diagram of [
      'block\nA B\nstyle A fill:#f60', 'block\nA B\nA -- "x" -- B',
      'block\nA B\nA -- "x" -->B -->A', 'block\nA B\nA -- " " -->B',
      'block-beta\nA B\nA-- "x" -->B',
    ]) {
      expect(detectUnsupportedFeatures(diagram).some(x => x.severity === 'error'), diagram).toBe(true);
    }
  });
});


it('keeps the two arrowheads into the same crowded destination independently visible', async () => {
  const source = [
    'block', 'columns 2', 'A["仓库"] B["配送"]', 'C["门店"] D["复核"]',
    'A-- "退回后请核对原始订单再送往各库" -->C',
    'D-- "回执" -->B', 'A-- "核对" -->B', 'C-- "预约" -->D',
  ].join('\n');
  const { svg } = await new XMermaid({ container: document.createElement('div') }).renderToSVGElement(source, {
    theme: { edgeGap: 2, arrowSize: 10 },
  });
  const edges = [...svg.querySelectorAll('g.block-relationship[data-to="B"]')];
  expect(edges.map(x => x.getAttribute('data-from'))).toEqual(['D', 'A']);
  const heads = edges.map(e => e.querySelector('polygon')?.getAttribute('points'));
  expect(heads.every(Boolean)).toBe(true);
  expect(new Set(heads).size).toBe(2);
});
