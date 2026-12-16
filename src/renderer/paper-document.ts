import type { Bounds, NodeShape, Point } from '../types';

// Keep these contour parameters in sync with the Rust flowchart layout.
const waveInset = 8;
const waveRise = 10;
const pageOffset = 7;
const ruleInset = 10;
const tagSize = 14;

type PaperShape = 'Document' | 'LinedDocument' | 'StackedDocument' | 'TaggedDocument';

export function isPaperShape(shape: NodeShape | undefined): shape is PaperShape {
  return shape === 'Document' || shape === 'LinedDocument' || shape === 'StackedDocument' || shape === 'TaggedDocument';
}

/** Back-to-front paint order, with the first page top-right. */
function sheets(bounds: Bounds, shape: PaperShape): Bounds[] {
  if (shape !== 'StackedDocument') return [bounds];
  const spread = 2 * pageOffset;
  return [2, 1, 0].map(i => ({
    x: bounds.x + i * pageOffset,
    y: bounds.y + (2 - i) * pageOffset,
    width: bounds.width - spread,
    height: bounds.height - spread,
  }));
}

function waveY(page: Bounds, x: number): number {
  const u = (x - page.x) / page.width;
  // X controls at 1/3 and 2/3 make the Bézier parameter linear in X.
  return page.y + page.height - waveInset + 3 * waveRise * u * (1 - u) * (1 - 2 * u);
}

/** Clip the edge to the union of the visible sheets, not to a bounding rectangle. */
export function paperPort(bounds: Bounds, shape: PaperShape, center: Point, boxPort: Point): Point {
  const pages = sheets(bounds, shape);
  const dx = boxPort.x - center.x, dy = boxPort.y - center.y;
  const at = (t: number) => ({ x: center.x + dx * t, y: center.y + dy * t });
  const contains = ({x, y}: Point) => pages.some(p =>
    x >= p.x - 1e-7 && x <= p.x + p.width + 1e-7 && y >= p.y - 1e-7 && y <= waveY(p, x));
  if (contains(boxPort)) return boxPort;
  let lo = 0, hi = 1;
  for (let i = 0; i < 30; i++) {
    const t = (lo + hi) / 2;
    if (contains(at(t))) lo = t;
    else hi = t;
  }
  return at((lo + hi) / 2);
}

export function paperCaption(bounds: Bounds, shape: PaperShape): Point {
  const page = sheets(bounds, shape).at(-1)!;
  const dx = shape === 'LinedDocument' ? ruleInset : shape === 'TaggedDocument' ? -tagSize : 0;
  return { x: page.x + (page.width + dx) / 2, y: page.y + (page.height - waveInset) / 2 };
}

export function paperGeometry(bounds: Bounds, shape: PaperShape) {
  const pages = sheets(bounds, shape);
  const paths = pages.map(p => {
    const {x,y,width:w} = p, right = x + w, base = y + p.height - waveInset;
    return ["M", x,y,"H",right,"V",base,"C",x+2*w/3,base-waveRise,x+w/3,base+waveRise,x,base,"Z"].join(' ');
  });
  const p = pages.at(-1)!;
  const right = p.x + p.width;
  const rule = shape === 'LinedDocument'
    ? "M " + (p.x + ruleInset) + " " + p.y + " V " + waveY(p,p.x + ruleInset)
    : shape === 'TaggedDocument'
      ? "M " + (right - tagSize) + " " + waveY(p,right - tagSize) + " L " + right + " " + (waveY(p,right) - tagSize)
      : undefined;
  return {paths, rule};
}

