import { describe, expect, it } from 'vitest';
import { packetInk } from '../src/renderer/packet-color';

describe('packet contrast', () => {
  it('uses paint opacity and preserves already-readable theme ink', () => {
    const foreground = '#f4f5f6', background = '#090a0c';
    expect(packetInk(foreground, background, '#b7bec6', .82)).toBe('#000000');
    expect(packetInk(foreground, background, '#101215', .82)).toBe(foreground);
    expect(packetInk(foreground, background, '#ffffff', 0)).toBe(foreground);
  });
  it('keeps a requested readable red or uses a safe darker red on a light canvas', () => {
    expect(packetInk('#ff0000', '#090a0c', undefined, 1, true)).toBe('#ff0000');
    const light = packetInk('#ff0000', '#f3f4f5', undefined, 1, true);
    expect(light).toMatch(/^#[0-9a-f]{2}0000$/);
    expect(light).not.toBe('#ff0000');
    expect(light).not.toBe('#000000');
  });
});
