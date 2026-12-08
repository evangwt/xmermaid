import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeAll, describe, expect, it } from 'vitest';
import initWasmPackage, * as wasmPkg from '../pkg/xmermaid_wasm.js';
import { XMermaid } from '../src/xmermaid';
import { LIGHT_THEME } from '../src/types/theme';
import { __setWasmModuleLoaderForTests } from '../src/wasm';
import { MERMAID_COMPATIBILITY_VERSION } from '../src/diagram-catalog';
import { XMermaidError } from '../src/types/error';
import { CORPUS, FAMILIES } from '../scripts/ai-syntax-scan/corpus.mjs';
import {
  buildReport,
  classifyOutcome,
  scanSvgForInjection,
  scanSerializedForTags,
  tallyVerdicts,
} from '../scripts/ai-syntax-scan/harness.mjs';

/**
 * AI-emitted syntax scan — diagnostic only.
 *
 * Runs the entire corpus through the real WASM-backed pipeline
 * (`XMermaid.renderToSVGElement`), classifies every outcome, and writes the
 * Markdown gap report to `docs/ai-syntax-scan.md`. This test intentionally
 * does NOT fail on gaps: it is a measurement, not an assertion of support.
 * It only fails if the corpus itself is malformed or the harness breaks.
 */

const REPORT_PATH = resolve(process.cwd(), 'docs/ai-syntax-scan.md');
/** The report without the one line every run rewrites. */
const withoutGeneratedTime = (report: string): string => report.replace(/^- Generated: .*$/m, '');

/**
 * Gap thresholds. The scan used to be diagnostic-only; these lock in the
 * current tolerance so an accidental regression (a syntax that starts throwing
 * again, a silent content drop, or a label that leaks literal markup) fails
 * loudly instead of quietly widening the gap. `renders` must not fall and the
 * `throws`/`silent-drop`/`literal-markup` ceilings must not rise. Raise/lower
 * deliberately when the corpus changes.
 *
 * Last moved for the fence-unwrapping round: 225 -> 236 probes, with seven fence
 * variants moving from `throws` to `renders` (```mermaid, ~~~mermaid, bare ```,
 * truncated, fenced en-dash arrow, trailing prose, trailing payload) and one
 * documented `throws` entry added (a ```js fence stays a code sample).
 *
 * Moved again for the `<br/>` label-fidelity round: the corpus grew from 236 to
 * 266 probes with one `<br/>BRPROBE` probe per documented family (30 total), and
 * the harness gained the opt-in `literal-markup` verdict. That verdict is an
 * independent class, so the 28 probes whose families still paint `<br/>` as
 * literal text no longer count as `renders`; only the 2 positive controls
 * (flowchart, sequence) raise the floor: 205 + 2 = 207. `throws` and
 * `silent-drop` are untouched by this defect (205 -> 207 is the whole change).
 *
 * Lowered for the batch-1 parser fix: the 12 families that only missed the
 * `sanitize_label_text` call site (class, state, er, architecture, user-journey,
 * timeline, mindmap, treeview, requirement, gitgraph, c4, zenuml) now convert
 * `<br/>` into a real line break, so their probes moved from `literal-markup`
 * to `renders`: LITERAL_MARKUP_CEILING 28 -> 16 and RENDERS_FLOOR 207 -> 219
 * (12 flipped). `throws`/`silent-drop` are unchanged.
 *
 * Closed out by the batch-2/3/4 round: the remaining 16 families (swimlanes,
 * gantt, pie, quadrant, sankey, xychart, block, packet, kanban, radar,
 * event-modeling, treemap, venn, ishikawa, wardley, cynefin) now sanitize
 * their labels in the parser and split the resulting line breaks into tspans
 * in the renderer, so every BRPROBE probe renders: RENDERS_FLOOR 219 -> 235,
 * LITERAL_MARKUP_CEILING 16 -> 0.
 *
 * Adjusted for the self-review fixes: a quadrant point whose label is nothing
 * but markup (`sec-quadrant-html-point`) is now rejected at parse time
 * instead of rendering an invisible empty point — THROWS_CEILING 19 -> 20,
 * with the expectation documented in the corpus.
 *
 * Notes round: class notes render as dashed-linked boxes (the last
 * silent-drop) and sequence notes wrap on explicit `<br/>` breaks, plus a
 * br-sequence-note probe — corpus 266 -> 267, RENDERS_FLOOR 234 -> 236,
 * SILENT_DROP_CEILING 1 -> 0.
 *
 * ZenUML round: `if` / `else` / `loop` / `for` / `while` control blocks
 * (including one-line `} else {` closers) lower onto the sequence layout as
 * frames, so zenuml renders as the sequence dialect it is. The if-block probe
 * flipped throws -> renders and an if/else/loop probe joined: corpus 267 ->
 * 268, RENDERS_FLOOR 236 -> 238, THROWS_CEILING 20 -> 19.
 *
 * ZenUML lifecycle round: `create` / `destroy` (sequence events already
 * exist) and sequence-style `->>` / `-->>` arrows (accepted call/return
 * aliases) render; the TS gate narrows to sequence-style keywords and bare
 * return statements. Corpus 268 -> 270, RENDERS_FLOOR 238 -> 240.
 *
 * Sankey config round: `config:` blocks and YAML fences are accepted,
 * showValues draws link values, unknown keys are ignored with a non-blocking
 * warning. The config probe flips throws -> renders and two config probes
 * join: corpus 270 -> 272, RENDERS_FLOOR 240 -> 242.
 *
 * Wardley evolution round: `evolve Component target [Label]` draws a dashed
 * arrow along the evolution axis; the evolve probe flips throws -> renders
 * and a labeled variant joins: corpus 272 -> 273, RENDERS_FLOOR 242 -> 243.
 *
 * Kanban metadata round: assigned/priority render as a card subtitle,
 * unknown keys warn without blocking; the metadata probe flips throws ->
 * renders and an unknown-key probe joins: corpus 273 -> 275,
 * RENDERS_FLOOR 243 -> 245.
 *
 * Block nesting round: named/anonymous composite blocks (`block:id ... end`)
 * lay out their own nested grids and render as framed containers; the nested
 * probe flips throws -> renders and a labeled-span probe joins. Corpus
 * 274 -> 275; the floor/ceiling move to the measured 249 renders / 15 throws
 * (the declared 245/19 pair had drifted from the measured 247/16).
 *
 * Gantt section round: section labels now take the same sanitizer as task and
 * title labels (the gantt layout joins section + task into one visible label,
 * so a raw <br/> leaked literal markup). The br-gantt probe now covers the
 * section label too; corpus and thresholds stay at 275 / 249 / 15.
 *
 * Architecture round: 'align row|column' hints are parsed and recorded (the
 * delegated layout cannot enforce them, so the TS gate warns instead of
 * blocking) and a junction may live in a group. The align probe flips
 * throws -> renders and a junction-in-group probe joins: corpus 275 -> 276,
 * RENDERS_FLOOR 249 -> 251, THROWS_CEILING 15 -> 14.
 *
 * Architecture icons and groups round: a service may omit its icon or its
 * title, may carry icon text, and its id may contain `--`; groups nest
 * through `in <parent>`, an empty group stays a dashed box, and the five
 * built-in icons draw their glyph; relationships take a `-[title]` label, a
 * `{group}` end, and `<--`; `title`, `accTitle:`, and `accDescr:` are
 * metadata. Nine architecture probes join, and four Font Awesome probes pin
 * the label fixes (alternate names, mirrored aliases, icons that omit their
 * size, an icon on a label that continues on the next line). Corpus
 * 276 -> 289, RENDERS_FLOOR 251 -> 264; throws stay at 14.
 *
 * Block inline round: a block line may hold several statements, as in
 * Mermaid's grammar — a composite opens and closes anywhere on a line
 * (`block:g A B end`, `A block:g B end C`, `end B`), a relationship shares a
 * line with the cells after it, and `columns auto` names the width the
 * diagram already infers. Five block probes join: corpus 289 -> 294,
 * RENDERS_FLOOR 264 -> 269; throws stay at 14.
 */
const RENDERS_FLOOR = 269;
const THROWS_CEILING = 14;
const SILENT_DROP_CEILING = 0;
const LITERAL_MARKUP_CEILING = 0;

const packageVersion = JSON.parse(
  readFileSync(resolve(process.cwd(), 'package.json'), 'utf8'),
).version as string;

beforeAll(async () => {
  // Initialise the wasm-bindgen package once from the local build artefact...
  await initWasmPackage({ module_or_path: readFileSync('pkg/xmermaid_wasm_bg.wasm') });
  // ...then let the SDK's loader hand back the already-initialised module so
  // the full XMermaid pipeline (support analysis + security policy + renderer
  // + sanitizer) runs against the real WASM instead of a mock.
  __setWasmModuleLoaderForTests(async () => wasmPkg as never);
});

interface OutcomeOk {
  status: 'ok';
  svg: SVGSVGElement;
  serialized: string;
  textContent: string;
  diagnostics: unknown[];
}

interface OutcomeErr {
  status: 'error';
  error: unknown;
  errorCode: string | null;
  diagnostics: unknown[];
}

type Outcome = OutcomeOk | OutcomeErr;

const container = document.createElement('div');
const renderer = new XMermaid({ container });

async function renderOnce(source: string, sanitizeSvg: boolean): Promise<Outcome> {
  try {
    const result = await renderer.renderToSVGElement(source, {
      theme: LIGHT_THEME,
      securityPolicy: sanitizeSvg ? undefined : { sanitizeSvg: false },
    });
    return {
      status: 'ok',
      svg: result.svg,
      serialized: new XMLSerializer().serializeToString(result.svg),
      textContent: result.svg.textContent ?? '',
      diagnostics: result.diagnostics,
    };
  } catch (error) {
    return {
      status: 'error',
      error,
      errorCode: error instanceof XMermaidError ? error.code : null,
      diagnostics: error instanceof XMermaidError ? error.diagnostics : [],
    };
  }
}

describe('AI-syntax scan (diagnostic)', () => {
  it('has a well-formed corpus', () => {
    const ids = CORPUS.map(entry => entry.id);
    expect(new Set(ids).size).toBe(ids.length);
    const families = new Set(CORPUS.map(entry => entry.family));
    for (const family of families) {
      expect(FAMILIES).toContain(family);
    }
  });

  it('scans every family and writes the gap report', async () => {
    const rows: Record<string, unknown>[] = [];

    for (const entry of CORPUS) {
      const final = await renderOnce(entry.source, true);
      const outcome: { final: Outcome; raw?: Outcome | null } = { final };
      if (entry.security) {
        outcome.raw = await renderOnce(entry.source, false);
      }
      const row = classifyOutcome(entry, outcome) as Record<string, unknown>;

      if (entry.security && outcome.raw) {
        const raw = outcome.raw;
        row.rawStatus = raw.status;
        if (raw.status === 'error') {
          row.rawErrorCode = raw.errorCode;
          row.rawLeaks = [];
        } else {
          row.rawLeaks = [
            ...scanSvgForInjection(raw.svg),
            ...scanSerializedForTags(raw.serialized),
          ];
        }
      }
      rows.push(row);
    }

    const report = buildReport({
      rows,
      entries: CORPUS,
      families: FAMILIES,
      meta: {
        version: packageVersion,
        mermaidVersion: MERMAID_COMPATIBILITY_VERSION,
        generatedAt: new Date().toISOString(),
        command: 'npx vitest run tests/ai-syntax-scan.test.ts',
        caseCount: CORPUS.length,
      },
    });
    // A run that found nothing new leaves the file as it is. Rewriting it for
    // the sake of the generation time alone would leave a clean tree dirty,
    // and the release preflight refuses a dirty tree.
    const onDisk = existsSync(REPORT_PATH) ? readFileSync(REPORT_PATH, 'utf8') : '';
    if (withoutGeneratedTime(onDisk) !== withoutGeneratedTime(report)) {
      writeFileSync(REPORT_PATH, report, 'utf8');
    }

    // Hard security assertion: no injection probe may render executable
    // content, neither under the default policy nor with the post-render
    // sanitizer disabled. This is the §3.3 requirement that upgrades the scan
    // from "diagnostic" to "fail-closed".
    const securityLeaks = rows.filter(row => row.verdict === 'security-leak');
    const rawLeaks = rows.filter(row => Array.isArray(row.rawLeaks) && (row.rawLeaks as unknown[]).length > 0);
    expect(securityLeaks.map(row => row.id), 'security-leak probes').toEqual([]);
    expect(rawLeaks.map(row => row.id), 'sanitizeSvg:false leaks').toEqual([]);

    // Gap thresholds: a support regression must fail the scan.
    const tally = tallyVerdicts(rows);
    const renders = tally.get('renders') ?? 0;
    const throws = tally.get('throws') ?? 0;
    const silentDrops = tally.get('silent-drop') ?? 0;
    const literalMarkup = tally.get('literal-markup') ?? 0;
    expect(renders, 'renders fell below the locked-in floor').toBeGreaterThanOrEqual(RENDERS_FLOOR);
    expect(throws, 'throws rose above the locked-in ceiling').toBeLessThanOrEqual(THROWS_CEILING);
    expect(silentDrops, 'silent-drop rose above the locked-in ceiling').toBeLessThanOrEqual(SILENT_DROP_CEILING);
    expect(literalMarkup, 'literal-markup rose above the locked-in ceiling').toBeLessThanOrEqual(LITERAL_MARKUP_CEILING);

    // Coverage sanity: at least one probe per documented family.
    const coveredFamilies = new Set(rows.map(row => row.family));
    expect(coveredFamilies.size).toBe(FAMILIES.length);

    // eslint-disable-next-line no-console
    console.log(`\nAI-syntax scan: ${rows.length} probes -> ${REPORT_PATH} (renders=${renders}, throws=${throws}, silent-drop=${silentDrops}, literal-markup=${literalMarkup})`);
  }, 120_000);
});
