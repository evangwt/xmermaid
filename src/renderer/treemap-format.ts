/** Display formatting only: raw values still determine every rectangle. */
export function makeTreemapFormatter(pattern: string): ((value: number) => string) | undefined {
  const currency = pattern.startsWith('$');
  const special = pattern === '$0,0';
  const value = special ? ',' : currency ? pattern.slice(1) : pattern;
  const precision = /^(,?)\.([0-6])([f%])$/.exec(value);
  if (!precision && value !== ',' && !(currency && value === '')) return undefined;
  const decimals = precision ? Number(precision[2]) : undefined;
  const options: Intl.NumberFormatOptions = {
    style: precision?.[3] === '%' ? 'percent' : 'decimal',
    useGrouping: value.startsWith(','),
    ...(decimals === undefined
      ? { maximumSignificantDigits: 12 }
      : { minimumFractionDigits: decimals, maximumFractionDigits: decimals }),
  };
  const formatter = new Intl.NumberFormat('en-US', options);
  return number => (currency ? '$' : '') + formatter.format(number);
}

/** Choose readable ink against known, composited SVG colors. */
export function treemapReadableInk(fill: string, backdrop: string, opacity: number): string | undefined {
  const rgb = (value: string) => {
    const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(value)?.[1];
    if (!hex) return undefined;
    const six = hex.length === 3 ? Array.from(hex, digit => digit + digit).join('') : hex;
    return [0, 2, 4].map(index => parseInt(six.slice(index, index + 2), 16) / 255);
  };
  const color = rgb(fill), bg = rgb(backdrop);
  if (!color || !bg) return undefined;
  const linear = color.map((channel, index) => {
    const mix = channel * opacity + bg[index]! * (1 - opacity);
    return mix <= 0.04045 ? mix / 12.92 : ((mix + 0.055) / 1.055) ** 2.4;
  });
  const surface = 0.2126 * linear[0]! + 0.7152 * linear[1]! + 0.0722 * linear[2]!;
  return (surface + .05) / .05 >= 1.05 / (surface + .05) ? '#000000' : '#ffffff';
}
