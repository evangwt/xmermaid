import { expect, it } from 'vitest';
import { placeWardleyNotes } from '../src/renderer/wardley-notes';
import { wardleyCaptionIntersects } from '../src/renderer/wardley-node-captions';
import { wardleySegmentIntersects } from '../src/renderer/wardley-links';

const plot = { x: 96, y: 94, width: 760, height: 460 };
it('preserves an authored note pin and keeps its caption away from old content', () => {
  const position = { x: 514, y: 255 };
  const old = { x: 531, y: 191, width: 145, height: 42 };
  const relation = { from: { x: 420, y: 276 }, to: { x: 730, y: 276 } };
  const [item] = placeWardleyNotes([{ position, width: 150, height: 26 }], plot, [old], [relation], 594);
  expect(item.guide?.from).toEqual(position);
  expect(wardleyCaptionIntersects(item.box, old)).toBe(false);
  expect(wardleySegmentIntersects(relation, item.box)).toBe(false);
});

it('preserves distinct references for coincident notes and never moves the data plot', () => {
  const position = { x: 498, y: 287 };
  const covered = { x: 450, y: 270, width: 96, height: 34 };
  const items = placeWardleyNotes([
    { position, width: 137, height: 27 }, { position, width: 102, height: 27 },
  ], plot, [covered], [], 594);
  expect(items.map(item => !!item.guide)).toEqual([false, false]);
  expect(items[0].badge).toBeDefined(); expect(items[1].badge).toBeDefined();
  expect(wardleyCaptionIntersects(items[0].badge!, items[1].badge!)).toBe(false);
  expect(items[1].box.y).toBeGreaterThan(items[0].box.y + items[0].box.height);
  expect(items.every(item => !wardleyCaptionIntersects(covered, item.box))).toBe(true);
});
