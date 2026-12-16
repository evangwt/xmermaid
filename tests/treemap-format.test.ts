import { describe, expect, it } from 'vitest';
import { makeTreemapFormatter, treemapReadableInk } from '../src/renderer/treemap-format';

describe('Treemap display values', () => {
  it('keeps money grouping distinct from percentage conversion', () => {
    expect(makeTreemapFormatter('$0,0')?.(700000)).toBe('$700,000');
    expect(makeTreemapFormatter('$.1%')?.(0.35)).toBe('$35.0%');
    expect(makeTreemapFormatter('.2f')?.(0.35)).toBe('0.35');
    expect(makeTreemapFormatter('$,.2f')?.(10000.2)).toBe('$10,000.20');
  });
  it('keeps value ink readable on dark groups and light leaves', () => {
    expect(treemapReadableInk('#a0a5a9', '#171a21', .84)).toBe('#000000');
    expect(treemapReadableInk('#a0a5a9', '#171a21', .18)).toBe('#ffffff');
    expect(treemapReadableInk('invalid-color', '#171a21', .84)).toBeUndefined();
  });
  it('does not accept arbitrary format languages or URLs', () => {
    expect(makeTreemapFormatter('.9%')).toBeUndefined();
    expect(makeTreemapFormatter('url(about:blank)')).toBeUndefined();
  });
});
