import { describe, expect, it } from 'vitest';
import { compactWardleyDualArrows } from '../src/renderer/wardley-links';

describe('Wardley dual arrow capacity', () => {
  it('compacts usable short spans in either displayed direction without rounding screen coordinates', () => {
    expect(compactWardleyDualArrows({ from: { x: 50, y: 8 }, to: { x: 68, y: 8 } },
      { from: { x: 0, y: 8 }, to: { x: 120, y: 8 } })).toBe(true);
    expect(compactWardleyDualArrows({ from: { x: 50, y: 61 }, to: { x: 50, y: 44 } },
      { from: { x: 50, y: 100 }, to: { x: 50, y: 0 } })).toBe(true);
  });

  it('does not guess reversed, too-short, zero-axis or long spans', () => {
    const axis = { from: { x: 0, y: 0 }, to: { x: 100, y: 0 } };
    for (const span of [-20, 0, 8, 13.9, 24, 48]) {
      expect(compactWardleyDualArrows({ from: { x: 40, y: 0 }, to: { x: 40 + span, y: 0 } }, axis)).toBe(false);
    }
    expect(compactWardleyDualArrows({ from: { x: 0, y: 0 }, to: { x: 20, y: 0 } },
      { from: { x: 5, y: 0 }, to: { x: 5, y: 0 } })).toBe(false);
  });
});
