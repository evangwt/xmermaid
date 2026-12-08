import { icons as fontAwesomeIconSet } from '@iconify-json/fa';

export type FontAwesomeIcon = {
  body: string;
  width?: number;
  height?: number;
  /** Mirror the glyph: Font Awesome 4 aliases such as `arrow-right` are their parent flipped. */
  hFlip?: boolean;
  vFlip?: boolean;
};

/**
 * An icon without `width`/`height` is drawn in the set's default box. The
 * Font Awesome 4 set defaults to 1536, not 16: falling back to 16 drew most
 * glyphs as a blown-up corner of themselves.
 */
const DEFAULT_ICON_WIDTH = fontAwesomeIconSet.width ?? 16;
const DEFAULT_ICON_HEIGHT = fontAwesomeIconSet.height ?? 16;

export function fontAwesomeViewBox(icon: FontAwesomeIcon): string {
  return `0 0 ${icon.width ?? DEFAULT_ICON_WIDTH} ${icon.height ?? DEFAULT_ICON_HEIGHT}`;
}

/**
 * The SVG body to draw for an icon: the glyph itself, or the glyph mirrored
 * about the center of its box when the icon is a flipped alias. The mirror is
 * written in viewBox units, which is the coordinate system the body uses.
 */
export function fontAwesomeBody(icon: FontAwesomeIcon): string {
  const flipX = Boolean(icon.hFlip);
  const flipY = Boolean(icon.vFlip);
  if (!flipX && !flipY) return icon.body;
  const width = icon.width ?? DEFAULT_ICON_WIDTH;
  const height = icon.height ?? DEFAULT_ICON_HEIGHT;
  const transform = `translate(${flipX ? width : 0} ${flipY ? height : 0}) scale(${flipX ? -1 : 1} ${flipY ? -1 : 1})`;
  return `<g transform="${transform}">${icon.body}</g>`;
}

export function getFontAwesomeIcon(name: string): FontAwesomeIcon | undefined {
  const icon = fontAwesomeIconSet.icons[name] as FontAwesomeIcon | undefined;
  if (icon) return icon;
  // Font Awesome 4 also answers to alternate names (`save` → `floppy-o`).
  // They are part of the set, so they must not be reported as unknown.
  const alias = fontAwesomeIconSet.aliases?.[name];
  if (!alias) return undefined;
  const parent = fontAwesomeIconSet.icons[alias.parent] as FontAwesomeIcon | undefined;
  if (!parent) return undefined;
  return { ...parent, hFlip: alias.hFlip, vFlip: alias.vFlip };
}

const TOKEN_PATTERN = /\bfa:fa-([A-Za-z0-9-]+)\b/;

export interface FontAwesomeLabel {
  name: string;
  icon: FontAwesomeIcon;
  text: string;
}

const ICON_TOKEN_PATTERN = /\bfa:fa-([A-Za-z0-9-]+)\b[ \t]*/g;

/**
 * Drop `fa:fa-name` icon tokens whose icon is outside the supported
 * FontAwesome 4 set, so unknown names degrade to the remaining label text
 * instead of leaking the raw token into the drawing.
 */
export function stripUnknownFontAwesomeToken(line: string): string {
  const stripped = line.replace(ICON_TOKEN_PATTERN, (token, name: string) =>
    getFontAwesomeIcon(name) ? token : '');
  return stripped.trim() === '' ? line : stripped;
}

export function parseFontAwesomeLabel(label: string): FontAwesomeLabel | undefined {
  const match = TOKEN_PATTERN.exec(label);
  if (!match) return undefined;

  const name = match[1]!;
  const icon = getFontAwesomeIcon(name);
  if (!icon) return undefined;

  return {
    name,
    icon,
    text: `${label.slice(0, match.index)}${label.slice(match.index + match[0].length)}`.trim(),
  };
}

/**
 * Mermaid's built-in architecture icons, drawn with the Font Awesome 4 glyph
 * of the same meaning. Mermaid ships artwork for exactly these five names and
 * answers anything else — another name, or another icon set such as
 * `logos:*` — with a `?` placeholder; the renderer draws the same five and
 * falls back to the same placeholder.
 */
const ARCHITECTURE_ICONS: Readonly<Record<string, string>> = {
  database: 'database',
  server: 'server',
  disk: 'hdd-o',
  internet: 'globe',
  cloud: 'cloud',
};

export function getArchitectureIconGlyph(name: string): FontAwesomeIcon | undefined {
  const glyph = ARCHITECTURE_ICONS[name];
  return glyph === undefined ? undefined : getFontAwesomeIcon(glyph);
}
