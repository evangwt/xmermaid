import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';

const bytes = readFileSync('pkg/xmermaid_wasm_bg.wasm');

async function render(source: string): Promise<SVGSVGElement> {
  const result = await new XMermaid({ container: document.body }).renderToSVGElement(source, {
    theme: LIGHT_THEME,
    wasm: {
      wasmUrl: 'https://127.0.0.1/local.wasm',
      fetch: async () => new Response(bytes, { headers: { 'content-type': 'application/wasm' } }),
    },
  });
  return result.svg;
}

it('renders ER relationship labels and attribute comments without syntax quotes', async () => {
  const svg = await render(`erDiagram
    "Customer Account" ||--o{ "Order Item" : "submits"
    "Customer Account" ||--o{ "Invoice Record" : "billed by"
    "Invoice Record" ||--|{ "Order Item" : "itemizes"
    "Order Item" {
      int quantity "ordered units"
    }`);

  const labels = [...svg.querySelectorAll('g.edge text')].map(text => text.textContent);
  expect(labels).toEqual(expect.arrayContaining(['submits', 'billed by', 'itemizes']));
  expect(labels.every(label => !label?.includes('"'))).toBe(true);

  const order = [...svg.querySelectorAll('g.node')].find(
    node => node.getAttribute('id') === 'node-Order Item',
  );
  expect(order?.textContent).toContain('int quantity ordered units');
  expect(order?.textContent).not.toContain('"ordered units"');
});
