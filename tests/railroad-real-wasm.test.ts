import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import init, { compute_layout, get_diagram_type, parse_dsl, render } from '../pkg/xmermaid_wasm.js';
import { __setWasmModuleLoaderForTests } from '../src/wasm';
import { XMermaid } from '../src/xmermaid';
import { analyzeSupport } from '../src/support';

const SOURCE = 'railroad-ebnf-beta\ntitle "Grammar"\naccTitle: Example grammar\naccDescr: Use a sign or a word\nsign = "+" | "-" ;\nmain ::= sign , " " , "ok" | "<literal>&" ;';
describe('native Railroad EBNF', () => {
  beforeAll(async () => {
    __setWasmModuleLoaderForTests(async () => {
      const module = await import('../pkg/xmermaid_wasm.js');
      await init({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
      return module;
    });
  });
  it('uses the same native AST and layout in the compatibility and direct WASM exports', async () => {
    await new XMermaid({ container: document.createElement('div') }).renderToSVGElement(SOURCE);
    const json = parse_dsl(SOURCE);
    expect(get_diagram_type(json)).toBe('railroad');
    const native = render(SOURCE);
    expect(native.railroad).toEqual(JSON.parse(compute_layout(json)).railroad);
    expect(native.railroad.rules[1].alternatives.map((r: { tokens: { value: string }[] })=>r.tokens.map(t=>t.value))).toEqual([['sign',' ','ok'],['<literal>&']]);
  });
  it('renders connected split and join lanes, literal space, text and rule references in SVG', async () => {
    const result = await new XMermaid({ container: document.createElement('div') }).renderToSVGElement(SOURCE);
    expect(result.diagramType).toBe('railroad');
    expect(result.svg.getAttribute('aria-label')).toBe('Example grammar');
    expect(result.svg.querySelector('desc')?.textContent).toBe('Use a sign or a word');
    const main = result.svg.querySelector('[data-railroad-rule=main]')!;
    expect(main.querySelectorAll('.railroad-alternative')).toHaveLength(2);
    expect(main.querySelectorAll('.railroad-fork, .railroad-join')).toHaveLength(2);
    expect(main.querySelectorAll('[data-railroad-kind=reference]')).toHaveLength(1);
    expect(main.querySelector('.railroad-terminal[data-railroad-value=" "] text')?.textContent).toBe('␠');
    expect(main.querySelector('literal')).toBeNull();
    expect(main.textContent).toContain('<literal>&');
    const forks=[...main.querySelectorAll('.railroad-fork, .railroad-join')];
    expect(forks.every(f=>f.getAttribute('y1')!==f.getAttribute('y2'))).toBe(true);
  });
  it('paints explicit terminal, reference, typography and rail colors in both themes', async () => {
    const { LIGHT_THEME, DARK_THEME } = await import('../src/types/theme');
    const app = new XMermaid({ container: document.createElement('div') });
    for (const theme of [LIGHT_THEME, DARK_THEME]) {
      const { svg } = await app.renderToSVGElement(SOURCE, { theme });
      const token = svg.querySelector('g.railroad-terminal')!;
      expect(token.querySelector('rect')?.getAttribute('fill')).toBe(theme.colors.nodeFill);
      expect(token.querySelector('text')?.getAttribute('fill')).toBe(theme.colors.nodeText);
      expect(svg.querySelector('g.railroad-reference rect')?.getAttribute('fill')).toBe(theme.colors.subgraphFill);
      expect(svg.querySelector('line.railroad-rail')?.getAttribute('stroke')).toBe(theme.colors.edgeStroke);
    }
  });
  it('distinguishes skipping an atom from looping back before starting it again', async () => {
    const source = 'railroad-ebnf-beta\nnumber = sign? digit+ "!"* ;';
    const layout = render(source).railroad;
    expect(JSON.parse(compute_layout(parse_dsl(source))).railroad).toEqual(layout);
    const tokens = layout.rules[0].alternatives[0].tokens;
    expect(tokens.map((t: { quantifier: string }) => t.quantifier)).toEqual(['optional', 'one_or_more', 'zero_or_more']);
    expect(tokens.map((t: { routes: { kind: string }[] }) => t.routes.map(r=>r.kind))).toEqual([['bypass'], ['repeat'], ['bypass','repeat']]);
    const { svg } = await new XMermaid({ container: document.createElement('div') }).renderToSVGElement(source);
    expect([...svg.querySelectorAll('[data-railroad-route]')].map(r=>r.getAttribute('data-railroad-route'))).toEqual(['bypass','repeat','bypass','repeat']);
  });
  it('preserves nested group choices and quantifies the group rather than its lanes', async () => {
    const source = 'railroad-ebnf-beta\nexpr = first (( "+" | "-" ) term)* ;';
    const layout = render(source).railroad;
    expect(JSON.parse(compute_layout(parse_dsl(source))).railroad).toEqual(layout);
    const whole = layout.rules[0].alternatives[0].tokens[1];
    expect(whole.routes.map((r: { kind: string })=>r.kind)).toEqual(['bypass','repeat']);
    expect(whole.group.alternatives[0].tokens[0].group.alternatives).toHaveLength(2);
    const { svg } = await new XMermaid({ container: document.createElement('div') }).renderToSVGElement(source);
    expect(svg.querySelectorAll('.railroad-group')).toHaveLength(2);
    expect(svg.querySelectorAll('.railroad-group[data-railroad-quantifier]')).toHaveLength(1);
    expect(svg.querySelectorAll('.railroad-group-fork, .railroad-group-join')).toHaveLength(2);
  });
  it('lowers matched ISO optionals and repetitions to the same connected layout as postfix equivalents', async () => {
    const iso = 'railroad-ebnf-beta\nlist = "[" [ item { "," , item } ] "]" ;';
    const equivalent = 'railroad-ebnf-beta\nlist = "[" ( item ( "," item )* )? "]" ;';
    const app = new XMermaid({ container: document.createElement('div') });
    expect(JSON.parse(parse_dsl(iso))).toEqual(JSON.parse(parse_dsl(equivalent)));
    expect(render(iso).railroad).toEqual(render(equivalent).railroad);
    expect((await app.renderToSVGElement(iso)).svg.outerHTML).toBe((await app.renderToSVGElement(equivalent)).svg.outerHTML);
    await expect(app.renderToSVGElement('railroad-ebnf-beta\nroot = [ token } ;')).rejects.toThrow(/expecting/);
  });
  it('rejects unsupported operators and other notations without drawing a partial grammar', async () => {
    const app = new XMermaid({ container: document.createElement('div') });
    for (const [source,pattern] of [
      ['railroad-ebnf-beta\\nr = x?? ;', /postfix modifier/i],
      ['railroad-peg-beta\\nr <- "a" ;', /only Railroad EBNF/i],
      ['railroad-abnf-beta\\nr = "a" ;', /only Railroad EBNF/i],
      ['railroad-ebnf-beta\\nr = "a" | ;', /expected a terminal/i],
    ] as const) {
      await expect(app.renderToSVGElement(source.replace('\\n','\n'))).rejects.toThrow(pattern);
    }
    expect(analyzeSupport(SOURCE)).toMatchObject({diagramType:'railroad', status:'partial', unsupportedFeatures:[]});
  });
});
