type Rgb = [number, number, number];
const BLACK: Rgb = [0, 0, 0];
const WHITE: Rgb = [255, 255, 255];
const MIN_PACKET_CONTRAST = 4.5;

function decode(hex: string): Rgb | undefined {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex.trim());
  if (!match) return undefined;
  const value = match[1]!;
  const pair = (i: number) => parseInt(value.length === 3 ? value[i]! + value[i]! : value.slice(i * 2, i * 2 + 2), 16);
  return [pair(0), pair(1), pair(2)];
}

function encode(color: Rgb): string {
  return '#' + color.map(c => c.toString(16).padStart(2, '0')).join('');
}

function blend(over: Rgb, under: Rgb, opacity: number): Rgb {
  const channel = (i: 0 | 1 | 2) => Math.round(over[i] * opacity + under[i] * (1 - opacity));
  return [channel(0), channel(1), channel(2)];
}

function luminance([r, g, b]: Rgb): number {
  const srgb = (c: number) => { const a = c / 255; return a <= .04045 ? a / 12.92 : ((a + .055) / 1.055) ** 2.4; };
  return .2126 * srgb(r) + .7152 * srgb(g) + .0722 * srgb(b);
}

/** Keep the theme ink when it clears normal-text contrast. Packet fields
 * have a translucent fill, so compare ink to the composited color. */
export function packetInk(preferred: string, canvas: string, panel?: string, opacity = 1, preserveHue = false): string {
  const under = decode(canvas), fg = decode(preferred), over = panel ? decode(panel) : under;
  // A caller-defined paint with an unknown base cannot be measured here.
  if (!under || !over || !fg) return preferred;
  const bg = luminance(blend(over, under, opacity));
  const ratio = (rgb: Rgb) => {
    const l = luminance(rgb);
    return (Math.max(l,bg)+.05) / (Math.min(l,bg)+.05);
  };
  if (ratio(fg) >= MIN_PACKET_CONTRAST) return preferred;
  const safe = ratio(BLACK) >= ratio(WHITE) ? BLACK : WHITE;
  if (!preserveHue) return encode(safe);
  // For a source-requested hue, use the closest tested safe shade rather
  // than replacing the requested color with unrelated theme ink.
  let failing = 0, passing = 255;
  while (passing - failing > 1) {
    const step = (passing + failing) >> 1;
    if (ratio(blend(safe, fg, step / 255)) >= MIN_PACKET_CONTRAST) passing = step;
    else failing = step;
  }
  return encode(blend(safe, fg, passing / 255));
}
