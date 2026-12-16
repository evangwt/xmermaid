import {
  DIAGRAM_CATALOG,
  MERMAID_COMPATIBILITY_VERSION,
  detectDiagramType,
  type DetectedDiagramType,
  type DiagramType,
} from './diagram-catalog';
import { getFontAwesomeIcon } from './renderer/fontawesome';

declare const __XMERMAID_VERSION__: string;

export type { DetectedDiagramType, DiagramType } from './diagram-catalog';

export type SupportStatus = 'supported' | 'partial' | 'unsupported';
export type DiagramSupportStatus = 'supported' | 'partial' | 'planned';

export type UnsupportedFeatureId =
  | `diagram.${DetectedDiagramType}`
  | 'flowchart.class'
  | 'flowchart.classDef'
  | 'flowchart.style'
  | 'flowchart.click'
  | 'flowchart.quotedLabel'
  | 'flowchart.entityCodeLabel'
  | 'flowchart.fontAwesomeLabel'
  | 'flowchart.invalidDirection'
  | 'flowchart.unterminatedLabel'
  | 'flowchart.expandedShape'
  | 'flowchart.stadiumShape'
  | 'flowchart.cylinderShape'
  | 'flowchart.thickLineEdge'
  | 'flowchart.extendedLineEdge'
  | 'gitgraph.parallel-ignored'
  | 'flowchart.extendedThickEdge'
  | 'flowchart.bidirectionalEdge'
  | 'flowchart.circleEdge'
  | 'flowchart.crossEdge'
  | 'flowchart.inlineEdgeLabel'
  | 'flowchart.edgeToSubgraph'
  | 'flowchart.hyphenatedNodeId'
  | 'flowchart.inlineClass'
  | 'flowchart.linkStyle'
  | 'sequence.advanced'
  | 'class.advanced'
  | 'state.advanced'
  | 'mindmap.advanced'
  | 'zenuml.advanced'
  | 'xychart.numericXAxis'
  | 'xychart.horizontal'
  | 'xychart.advanced'
  | 'sankey.invalidCsv'
  | 'sankey.invalidValue'
  | 'sankey.cycle'
  | 'sankey.advanced'
  | 'sankey.config-ignored'
  | 'quadrant.advanced'
  | 'architecture.advanced'
  | 'architecture.align-ignored'
  | 'block.advanced'
  | 'kanban.advanced'
  | 'kanban.metadata-ignored'
  | 'treemap.style'
  | 'treemap.config'
  | 'treemap.advanced'
  | 'radar.advanced'
  | 'packet.advanced'
  | 'venn.advanced'
  | 'swimlanes.advanced'
  | 'treeview.advanced'
  | 'wardley.advanced'
  | 'railroad.dialect'
  | 'railroad.configuration'
  | 'cynefin.advanced'
  | 'usecase.config'
  | 'usecase.engine-native';

export interface SupportSourceRange {
  startOffset: number;
  endOffset: number;
  startLine: number;
  startColumn: number;
  endLine: number;
  endColumn: number;
}

export interface UnsupportedFeature {
  id: UnsupportedFeatureId;
  range: SupportSourceRange | null;
  severity: 'warning' | 'error';
  message: string;
}

export interface SyntaxCapability {
  id: string;
  label: string;
  status: SupportStatus;
  notes?: string;
}

export interface DiagramSupportEntry {
  diagramType: DiagramType;
  status: DiagramSupportStatus;
  supportedSyntax: SyntaxCapability[];
  unsupportedSyntax: SyntaxCapability[];
}

export interface SupportMatrix {
  version: string;
  mermaidVersion: typeof MERMAID_COMPATIBILITY_VERSION;
  entries: DiagramSupportEntry[];
}

export interface SupportReport {
  diagramType: DetectedDiagramType;
  status: DiagramSupportStatus | 'unsupported';
  message: string;
  unsupportedFeatures: UnsupportedFeature[];
}

/// Declared explicitly in every non-planned entry below (spread into each
/// `supportedSyntax` head) so the SUPPORT_MATRIX literal equals the shipped
/// matrix: `<br>` labels become real line breaks and other markup is stripped
/// to plain text (never rendered as trusted HTML).
const HTML_LABEL_LINE_BREAKS: SyntaxCapability = {
  id: 'labels.htmlSanitized',
  label: '<br> labels become real line breaks and other markup is stripped to plain text (never rendered as trusted HTML)',
  status: 'supported',
};

const SUPPORT_MATRIX: SupportMatrix = {
  version: __XMERMAID_VERSION__,
  mermaidVersion: MERMAID_COMPATIBILITY_VERSION,
  entries: [
    {
      diagramType: 'flowchart',
      status: 'partial',
      supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
        { id: 'flowchart.basic-graph', label: 'graph/flowchart declarations', status: 'supported' },
        { id: 'flowchart.basic-edges', label: 'directed, dotted, thick, invisible, and plain line edges', status: 'supported' },
        { id: 'flowchart.basic-labels', label: 'square-bracket node labels and pipe edge labels', status: 'supported' },
        { id: 'flowchart.basic-shapes', label: 'rectangle, rounded, stadium, cylinder/database, circle, double-circle, diamond, hexagon, parallelogram, trapezoid, subroutine, and asymmetric shapes', status: 'supported' },
        { id: 'flowchart.subgraph-parse', label: 'subgraph parsing', status: 'partial' },
        { id: 'flowchart.classDef', label: 'safe hexadecimal fill, stroke, and color class definitions, plus accepted-and-ignored cosmetic properties such as font-size', status: 'supported' },
        { id: 'flowchart.class', label: 'class assignments to declared nodes', status: 'supported' },
        { id: 'flowchart.style', label: 'inline style statements with safe hexadecimal fill, stroke, and color values, plus accepted-and-ignored cosmetic properties', status: 'supported' },
        { id: 'flowchart.fontAwesomeLabel', label: 'FontAwesome 4 icon labels embedded as SVG; unknown icon names degrade to plain text', status: 'supported' },
        { id: 'flowchart.htmlLabel', label: 'HTML labels sanitized to plain text with <br> line breaks in every diagram family (never rendered as markup)', status: 'supported' },
        { id: 'flowchart.markdownLabel', label: 'Markdown string labels sanitized to plain text', status: 'supported' },
        { id: 'flowchart.edgeId', label: 'edge IDs (A e1@--> B) parsed and dropped', status: 'supported' },
        { id: 'flowchart.quoted-edge-labels', label: 'quoted inline edge labels such as A -- "text" --> B', status: 'supported' },
        { id: 'flowchart.edge-endings', label: 'circle (o), cross (x), and bidirectional edge endings on both endpoints', status: 'supported' },
        { id: 'flowchart.inline-edge-labels', label: 'inline edge labels such as A -- text --> B and A -. text .-> B', status: 'supported' },
        { id: 'flowchart.extended-length', label: 'extended edge lengths via extra dashes or equals signs', status: 'supported' },
        { id: 'flowchart.chained-ampersand', label: 'A & B --> C & D multi-source and multi-target edges', status: 'supported' },
        { id: 'flowchart.subgraph-containers', label: 'subgraph containers rendered as labeled boxes, including edges to container ids', status: 'supported' },
        { id: 'flowchart.flat-subgraph-direction', label: 'independent directions for eligible named top-level leaf groups in horizontal flowcharts; direct outside-to-member links inherit the outer direction', status: 'partial' },
        { id: 'flowchart.hyphenatedNodeId', label: 'hyphenated node ids', status: 'supported' },
        { id: 'flowchart.entityCodeLabel', label: 'HTML entity code labels decoded to characters', status: 'supported' },
        { id: 'flowchart.inlineClass', label: 'inline ::: class assignments', status: 'supported' },
        { id: 'flowchart.linkStyle', label: 'linkStyle statements with safe color, stroke-width, and stroke-dasharray values', status: 'supported' },
        { id: 'flowchart.expandedShape', label: 'A@{ shape: ..., label: ... } expanded shapes, including subproc, cyl, lean-r/lean-l, trap-b/trap-t, dbl-circ, odd, datastore, text, notch-rect, lin-rect, div-rect, win-pane, tag-rect, doc, lin-doc, docs, tag-doc, flip-tri, sl-rect, st-rect, flag, sm-circ, fr-circ, f-circ, cross-circ, fork/join, delay, h-cyl, lin-cyl, curv-trap, hourglass, brace/brace-r/braces, bolt, tri, notch-pent, and bow-rect', status: 'supported' },
        { id: 'flowchart.namedColors', label: 'CSS named colors, transparent, none, and currentColor in styles', status: 'supported' },
      ],
      unsupportedSyntax: [
        { id: 'flowchart.style', label: 'style or linkStyle statements with unsafe or unsupported property values', status: 'unsupported' },
        { id: 'flowchart.click', label: 'click callbacks and links (accepted, no effect in static output)', status: 'unsupported' },
        { id: 'flowchart.invalidDirection', label: 'invalid graph/flowchart directions', status: 'unsupported' },
        { id: 'flowchart.unterminatedLabel', label: 'unterminated node or edge labels', status: 'unsupported' },
        { id: 'flowchart.expandedShapeUnsupported', label: 'expanded shape declarations with unsupported shape names or properties', status: 'unsupported' },
        { id: 'flowchart.subgraph-direction', label: 'nested or complex local subgraph directions outside the flat-group layout support (preserved in source)', status: 'unsupported' },
      ],
    },
    ...DIAGRAM_CATALOG
      .filter(([diagramType]) => diagramType !== 'flowchart')
      .map(([diagramType]) => diagramType === 'usecase' ? partialUsecase() : diagramType === 'sequence'
        ? partialSequence()
        : diagramType === 'class'
          ? partialClass()
          : diagramType === 'state'
            ? partialState()
              : diagramType === 'er'
                ? partialEr()
                : diagramType === 'user-journey'
                  ? fullySupported('user-journey', [
                      { id: 'user-journey.scored-task', label: 'sectioned tasks with 1–5 scores and actors', status: 'supported' },
                      { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' },
                      { id: 'theme.init-directive', label: '%%{init}%% theme directive selecting the default, dark, light, neutral, forest, or minimal theme', status: 'supported' },
                    ])
                  : diagramType === 'timeline'
                    ? partialTimeline()
                  : diagramType === 'gantt'
                ? fullySupported('gantt', [
                    { id: 'gantt.title', label: 'chart titles drawn above the timeline (multi-line titles supported)', status: 'supported' },
                    { id: 'gantt.dated-task', label: 'sectioned tasks with ISO start dates and Nd/Nw/Nh durations', status: 'supported' },
                    { id: 'gantt.civil-axis', label: 'civil-day time scale and date axis (common axisFormat date tokens)', status: 'supported' },
                    { id: 'gantt.states', label: 'done, active, and crit task states rendered with colors', status: 'supported' },
                    { id: 'gantt.milestones', label: 'milestone tasks rendered as diamonds', status: 'supported' },
                    { id: 'gantt.dependencies', label: 'after <task> start dependencies', status: 'supported' },
                    { id: 'gantt.until', label: 'until <task IDs> uses the earliest referenced start', status: 'supported' },
                    { id: 'gantt.date-format', label: 'dateFormat full dates use YYYY, MM, and DD in declared order, with -, /, ., or no separator', status: 'supported' },
                    { id: 'gantt.unix-date-format', label: 'dateFormat X, x, and unix on an exact millisecond UTC time scale', status: 'supported' },
                    { id: 'gantt.clock', label: 'dateFormat HH:mm same-day clock schedules and milestone midpoints', status: 'supported' },
                    { id: 'gantt.vertical', label: 'vert full-height markers do not consume a task row', status: 'supported' },
                    { id: 'gantt.multi-dependency', label: 'multiple after anchors (after t1 t2 starts after all finish)', status: 'supported' },
                    { id: 'gantt.excludes', label: 'excludes weekends, weekdays, and dates with working-day duration expansion', status: 'supported' },
                    { id: 'gantt.weekend', label: 'weekend friday or saturday controls which days excludes weekends skips', status: 'supported' },
                    { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' },
                    { id: 'theme.init-directive', label: '%%{init}%% theme directive selecting the default, dark, light, neutral, forest, or minimal theme', status: 'supported' },
                  ])
                : diagramType === 'pie'
                  ? fullySupported('pie', [
                      { id: 'pie.value', label: 'numeric labeled slices', status: 'supported' },
                      { id: 'pie.title', label: 'pie titles rendered above the chart, standalone or in the header', status: 'supported' },
                      { id: 'pie.showData', label: 'showData directive rendering the slice value table', status: 'supported' },
                      { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' },
                      { id: 'theme.init-directive', label: '%%{init}%% theme directive selecting the default, dark, light, neutral, forest, or minimal theme', status: 'supported' },
                    ])
                  : diagramType === 'mindmap'
                    ? partialMindmap()
                    : diagramType === 'requirement'
                      ? partialRequirement()
                      : diagramType === 'gitgraph'
                        ? partialGitGraph()
                        : diagramType === 'c4'
                          ? partialC4()
                          : diagramType === 'zenuml'
                            ? partialZenUml()
                            : diagramType === 'sankey'
                              ? partialSankey()
                            : diagramType === 'quadrant'
                              ? partialQuadrant()
                            : diagramType === 'xychart'
                              ? partialXyChart()
                              : diagramType === 'architecture'
                                ? partialArchitecture()
                              : diagramType === 'block'
                                ? partialBlock()
                              : diagramType === 'kanban'
                                ? partialKanban()
                                : diagramType === 'treemap'
                                  ? partialTreemap()
                                : diagramType === 'radar'
                                  ? partialRadar()
                                  : diagramType === 'packet'
                                    ? partialPacket()
                                    : diagramType === 'venn'
                                      ? partialVenn()
                                      : diagramType === 'swimlanes'
                                        ? partialSwimlanes()
                                      : diagramType === 'treeview'
                                        ? partialTreeview()
                                        : diagramType === 'ishikawa'
                                          ? partialIshikawa()
                                          : diagramType === 'event-modeling'
                                            ? partialEventModeling()
                                            : diagramType === 'wardley'
                                              ? partialWardley()
                                              : diagramType === 'cynefin'
                                                ? partialCynefin()
                                                : diagramType === 'railroad'
                                                  ? partialRailroad()
                            : planned(diagramType)),
  ],
};

export function getSupportMatrix(): SupportMatrix {
  return {
    version: SUPPORT_MATRIX.version,
    mermaidVersion: SUPPORT_MATRIX.mermaidVersion,
    entries: SUPPORT_MATRIX.entries.map(cloneEntry),
  };
}

export function getDiagramSupport(diagramType: DiagramType): DiagramSupportEntry | undefined {
  const entry = SUPPORT_MATRIX.entries.find(item => item.diagramType === diagramType);
  return entry ? cloneEntry(entry) : undefined;
}

export function analyzeSupport(source: string): SupportReport {
  const diagramType = detectDiagramType(source);
  const unsupportedFeatures = detectUnsupportedFeatures(source);
  const support = diagramType === 'unknown' ? undefined : getDiagramSupport(diagramType);
  if (!support) {
    return {
      diagramType,
      status: 'unsupported',
      message: 'Unknown diagram type is not supported yet.',
      unsupportedFeatures,
    };
  }

  return {
    diagramType,
    status: support.status,
    message: support.status === 'partial'
      ? 'Mermaid rendering has partial support. Check the support matrix for unsupported syntax.'
      : support.status === 'supported'
        ? 'Mermaid rendering is fully supported for this diagram type.'
        : unsupportedDiagramMessage(diagramType),
    unsupportedFeatures,
  };
}

export function detectUnsupportedFeatures(source: string): UnsupportedFeature[] {
  const diagramType = detectDiagramType(source);
  if (diagramType === 'usecase') return detectUnsupportedUsecaseFeatures(source);
  if (diagramType === 'railroad') return detectUnsupportedRailroadFeatures(source);
  if (diagramType === 'sequence') {
    return detectUnsupportedSequenceFeatures(source);
  }
  if (diagramType === 'class') {
    return detectUnsupportedClassFeatures(source);
  }
  if (diagramType === 'zenuml') {
    return detectUnsupportedZenUmlFeatures(source);
  }
  if (diagramType === 'xychart') {
    return detectUnsupportedXyChartFeatures(source);
  }
  if (diagramType === 'sankey') {
    return detectUnsupportedSankeyFeatures(source);
  }
  if (diagramType === 'quadrant') {
    return detectUnsupportedQuadrantFeatures(source);
  }
  if (diagramType === 'architecture') {
    return detectUnsupportedArchitectureFeatures(source);
  }
  if (diagramType === 'block') {
    return detectUnsupportedBlockFeatures(source);
  }
  if (diagramType === 'kanban') {
    return detectUnsupportedKanbanFeatures(source);
  }
  if (diagramType === 'treemap') {
    return detectUnsupportedTreemapFeatures(source);
  }
  if (diagramType === 'radar') {
    return detectUnsupportedRadarFeatures(source);
  }
  if (diagramType === 'packet') {
    return detectUnsupportedPacketFeatures(source);
  }
  if (diagramType === 'venn') return detectUnsupportedVennFeatures(source);
  if (diagramType === 'swimlanes') return detectUnsupportedSwimlaneFeatures(source);
  if (diagramType === 'treeview') return [];
  if (diagramType === 'ishikawa') return [];
  if (diagramType === 'event-modeling') return [];
  if (diagramType === 'wardley') return detectUnsupportedWardleyFeatures(source);
  if (diagramType === 'cynefin') return detectUnsupportedCynefinFeatures(source);
  if (diagramType === 'state') {
    const features: UnsupportedFeature[] = [];
    for (const line of linesWithRanges(source)) {
      if (/^\s*--\s*$/.test(line.text)) {
        features.push(unsupportedSyntax(
          'state.advanced',
          line,
          'State concurrent regions are flattened into a single combined graph; parallel region lanes are not drawn separately.',
          'warning',
        ));
      }
    }
    return features;
  }
  if (diagramType === 'er') return [];
  if (diagramType === 'gantt') return [];
  if (diagramType === 'pie') return [];
  if (diagramType === 'user-journey') return [];
  if (diagramType === 'timeline') return [];
  if (diagramType === 'mindmap') {
    const features: UnsupportedFeature[] = [];
    for (const line of linesWithRanges(source)) {
      const match = /^\s*::icon\(([^)\r\n]+)\)/.exec(line.text);
      if (match) {
        const raw = match[1]!.trim();
        // `fa fa-book` / `fa:fa-book` / `fa-book` / `book` all name the icon
        // `book` in the FontAwesome 4 set.
        const name = raw.replace(/^fa[\s:]/, '').replace(/^fa-/, '');
        if (!getFontAwesomeIcon(name)) {
          features.push(unsupportedSyntax(
            'mindmap.advanced',
            line,
            `Mindmap icon "${raw}" is not in the supported FontAwesome 4 set; it is rendered as plain text.`,
            'warning',
          ));
        }
      }
    }
    return features;
  }
  if (diagramType === 'requirement') return [];
  if (diagramType === 'gitgraph') {
    // This option changes what position means. Warn rather than silently
    // present chronological positions as parallel ancestry columns.
    const lines = linesWithRanges(source);
    const first = lines.findIndex(line => line.text.trim() !== '');
    if (first < 0 || lines[first]?.text.trim() !== '---') return [];
    const end = lines.findIndex((line, i) => i > first && line.text.trim() === '---');
    if (end < 0) return [];
    const option = lines.slice(first + 1, end).find(line => /^\s*parallelCommits:\s*true\s*(?:#.*)?$/.test(line.text));
    return option ? [unsupportedSyntax('gitgraph.parallel-ignored', option,
      'GitGraph parallelCommits is not supported; positions still show chronological commit order.')] : [];
  }
  if (diagramType === 'c4') return [];
  if (diagramType !== 'flowchart') {
    return [unsupportedDiagramFeature(source, diagramType)];
  }

  const features: UnsupportedFeature[] = [];
  const lines = linesWithRanges(source);
  const statementScan = scanFlowchartStatements(source);
  const statements = statementScan.statements;
  if (statementScan.unterminatedLabel) {
    features.push({
      id: 'flowchart.unterminatedLabel',
      range: statementScan.unterminatedLabel,
      severity: 'error',
      message: 'Flowchart labels cannot be unterminated; add the matching closing delimiter.',
    });
  }
  const statementsByLine = new Map<number, SourceLine[]>();
  for (const statement of statements) {
    const lineStatements = statementsByLine.get(statement.lineNumber) ?? [];
    lineStatements.push(statement);
    statementsByLine.set(statement.lineNumber, lineStatements);
  }
  const subgraphIds = collectSubgraphIds(lines);
  let previousWasClassDefinition: SourceLine | null = null;
  for (const line of lines) {
    const trimmed = line.text.trimStart();
    if (!trimmed) continue;

    if (/^(graph|flowchart)\b/i.test(trimmed) && !/^(graph|flowchart)\s+(TD|TB|BT|LR|RL)\b/i.test(trimmed)) {
      features.push(unsupportedSyntax(
        'flowchart.invalidDirection',
        line,
        'Flowchart declarations must use direction TD, TB, BT, LR, or RL.',
        'error',
      ));
    }

    // Deliberately not flagged here: expanded shapes are validated by the
    // parser itself, edge IDs are parsed and dropped, and HTML and Markdown
    // labels are sanitized to plain text by the parser.

    const fontAwesomeMatch = /\[[^\]\r\n]*\bfa:fa-([A-Za-z0-9-]+)[^\]\r\n]*\]/.exec(line.text);
    if (fontAwesomeMatch && !getFontAwesomeIcon(fontAwesomeMatch[1]!)) {
      features.push(unsupportedSyntax('flowchart.fontAwesomeLabel', line, `FontAwesome icon "fa:fa-${fontAwesomeMatch[1]}" is outside the supported FontAwesome 4 set; it is rendered as plain text.`, 'warning'));
    }

    for (const statement of statementsByLine.get(line.lineNumber) ?? []) {
      const statementTrimmed = trimFlowchartWhitespace(statement.text);
      const classKeyword = flowchartClassStyleKeyword(statementTrimmed);
      if (classKeyword === 'classDef') {
        if (!isSafeFlowchartClassDefinition(statementTrimmed)) {
          features.push(unsupportedSyntax('flowchart.classDef', statement, 'Flowchart classDef statements support fill, stroke, color, stroke-width, stroke-dasharray, and cosmetic properties with valid values.', 'error'));
        }
        previousWasClassDefinition = statement;
        continue;
      }
      if (previousWasClassDefinition && isFlowchartClassPropertyStatement(statementTrimmed)) {
        features.push(unsupportedSyntax('flowchart.classDef', previousWasClassDefinition, 'Flowchart class definitions require comma-separated properties.', 'error'));
      }
      previousWasClassDefinition = null;

      if (classKeyword === 'class') {
        if (!isSafeFlowchartClassAssignment(statementTrimmed)) {
          features.push(unsupportedSyntax('flowchart.class', statement, 'Flowchart class assignments require comma-separated node ids and a declared class name.', 'error'));
        }
      } else if (/^style\b/.test(statementTrimmed)) {
        if (!isSafeFlowchartStyleStatement(statementTrimmed)) {
          features.push(unsupportedSyntax('flowchart.style', statement, 'Flowchart style statements only support fill, stroke, and color with safe color values plus numeric stroke-width and stroke-dasharray.', 'error'));
        }
      } else if (/^click\b/.test(statementTrimmed)) {
        features.push(unsupportedSyntax('flowchart.click', statement, 'Flowchart click callbacks and links have no effect in static output.', 'warning'));
      } else if (/^linkStyle\b/.test(statementTrimmed)) {
        if (!isSafeFlowchartLinkStyleStatement(statementTrimmed)) {
          features.push(unsupportedSyntax('flowchart.style', statement, 'Flowchart linkStyle statements only support fill, stroke, and color properties with safe color values plus numeric stroke-width and stroke-dasharray.', 'error'));
        }
      }
    }
  }

  return features;
}

const FLOWCHART_IDENTIFIER_CHARACTERS = '\\p{Alphabetic}\\p{Number}_';
const FLOWCHART_IDENTIFIER = `[${FLOWCHART_IDENTIFIER_CHARACTERS}]+`;
const FLOWCHART_IDENTIFIER_CHARACTER = new RegExp(`[${FLOWCHART_IDENTIFIER_CHARACTERS}]`, 'u');
const FLOWCHART_SPACE = '[ \\t]';
const HEX_COLOR = `#${FLOWCHART_SPACE}*(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})`;
const CSS_NAMED_COLORS = [
  'aliceblue','antiquewhite','aqua','aquamarine','azure','beige','bisque','black',
  'blanchedalmond','blue','blueviolet','brown','burlywood','cadetblue','chartreuse',
  'chocolate','coral','cornflowerblue','cornsilk','crimson','cyan','darkblue',
  'darkcyan','darkgoldenrod','darkgray','darkgreen','darkgrey','darkkhaki',
  'darkmagenta','darkolivegreen','darkorange','darkorchid','darkred','darksalmon',
  'darkseagreen','darkslateblue','darkslategray','darkslategrey','darkturquoise',
  'darkviolet','deeppink','deepskyblue','dimgray','dimgrey','dodgerblue',
  'firebrick','floralwhite','forestgreen','fuchsia','gainsboro','ghostwhite',
  'gold','goldenrod','gray','green','greenyellow','grey','honeydew','hotpink',
  'indianred','indigo','ivory','khaki','lavender','lavenderblush','lawngreen',
  'lemonchiffon','lightblue','lightcoral','lightcyan','lightgoldenrodyellow',
  'lightgray','lightgreen','lightgrey','lightpink','lightsalmon','lightseagreen',
  'lightskyblue','lightslategray','lightslategrey','lightsteelblue','lightyellow',
  'lime','limegreen','linen','magenta','maroon','mediumaquamarine','mediumblue',
  'mediumorchid','mediumpurple','mediumseagreen','mediumslateblue',
  'mediumspringgreen','mediumturquoise','mediumvioletred','midnightblue',
  'mintcream','mistyrose','moccasin','navajowhite','navy','oldlace','olive',
  'olivedrab','orange','orangered','orchid','palegoldenrod','palegreen',
  'paleturquoise','palevioletred','papayawhip','peachpuff','peru','pink','plum',
  'powderblue','purple','rebeccapurple','red','rosybrown','royalblue',
  'saddlebrown','salmon','sandybrown','seagreen','seashell','sienna','silver',
  'skyblue','slateblue','slategray','slategrey','snow','springgreen','steelblue',
  'tan','teal','thistle','tomato','turquoise','violet','wheat','white',
  'whitesmoke','yellow','yellowgreen',
];
const SAFE_FLOWCHART_COLOR = `(?:${HEX_COLOR}|transparent|none|currentColor|${CSS_NAMED_COLORS.join('|')})`;
// Cosmetic properties accepted for source compatibility: the Rust parser
// validates their values and ignores them until per-node text styling exists.
const EXTENDED_FLOWCHART_STYLE_PROPERTIES = new Set([
  'font-size', 'font-weight', 'text-align', 'font-family',
  'letter-spacing', 'opacity', 'rx', 'ry',
]);
// `stroke-width` / `stroke-dasharray` values the Rust parser accepts: bare
// numbers, space/comma separated number lists, each with an optional `px`
// suffix. `(?:px)?` makes the unit optional; the earlier `px?` was a literal
// `p` + optional `x`, which rejected every unitless value and every dasharray.
const SAFE_FLOWCHART_LENGTH = /^(?:stroke-width|stroke-dasharray)[ \t]*:[ \t]*[0-9.]+(?:[ ,]+[0-9.]+)*(?:px)?$/;

/** The extended property name when `property` is `name: value`, else null. */
function extendedFlowchartStyleProperty(property: string): string | null {
  const match = /^(.+?):[^:]*$/.exec(property);
  const name = match?.[1]?.trim();
  return name && EXTENDED_FLOWCHART_STYLE_PROPERTIES.has(name) ? name : null;
}
const FLOWCHART_CLASS_RESERVED_WORDS = new Set([
  'graph', 'flowchart', 'subgraph', 'end', 'classDef', 'class', 'style', 'click', 'direction',
]);

function isSafeFlowchartClassDefinition(source: string): boolean {
  const match = new RegExp(`^classDef${FLOWCHART_SPACE}+(${FLOWCHART_IDENTIFIER})${FLOWCHART_SPACE}+(.+?)${FLOWCHART_SPACE}*$`, 'u').exec(source);
  if (!match || !isFlowchartClassIdentifier(match[1])) return false;

  const seen = new Set<string>();
  const propertyPattern = new RegExp(`^(fill|stroke|color)${FLOWCHART_SPACE}*:${FLOWCHART_SPACE}*${SAFE_FLOWCHART_COLOR}$`, 'iu');
  const lengthPattern = SAFE_FLOWCHART_LENGTH;
  const properties = match[2].split(',').map(trimFlowchartWhitespace);
  return properties.length > 0 && properties.every(property => {
    const propertyMatch = propertyPattern.exec(property);
    if (propertyMatch) {
      if (seen.has(propertyMatch[1])) return false;
      seen.add(propertyMatch[1]);
      return true;
    }
    const lengthMatch = lengthPattern.exec(property);
    if (lengthMatch) {
      const name = property.split(':')[0].trim();
      if (seen.has(name)) return false;
      seen.add(name);
      return true;
    }
    const extended = extendedFlowchartStyleProperty(property);
    if (extended) {
      if (seen.has(extended)) return false;
      seen.add(extended);
      return true;
    }
    return false;
  });
}

function isSafeFlowchartStyleStatement(source: string): boolean {
  const match = new RegExp(`^style${FLOWCHART_SPACE}+(${FLOWCHART_IDENTIFIER})${FLOWCHART_SPACE}+(.+?)${FLOWCHART_SPACE}*$`, 'u').exec(source);
  if (!match) return false;

  const seen = new Set<string>();
  const propertyPattern = new RegExp(`^(fill|stroke|color)${FLOWCHART_SPACE}*:${FLOWCHART_SPACE}*${SAFE_FLOWCHART_COLOR}$`, 'iu');
  const lengthPattern = SAFE_FLOWCHART_LENGTH;
  const properties = match[2].split(',').map(trimFlowchartWhitespace);
  return properties.length > 0 && properties.every(property => {
    const propertyMatch = propertyPattern.exec(property);
    if (propertyMatch) {
      if (seen.has(propertyMatch[1])) return false;
      seen.add(propertyMatch[1]);
      return true;
    }
    const lengthMatch = lengthPattern.exec(property);
    if (lengthMatch) {
      const name = property.split(':')[0].trim();
      if (seen.has(name)) return false;
      seen.add(name);
      return true;
    }
    const extended = extendedFlowchartStyleProperty(property);
    if (extended) {
      if (seen.has(extended)) return false;
      seen.add(extended);
      return true;
    }
    return false;
  });
}

function isSafeFlowchartLinkStyleStatement(source: string): boolean {
  // `\d` must be escaped as `\\d` here: this pattern is built from a template
  // literal, where a bare `\d` is an unrecognized escape that collapses to the
  // literal letter `d`, so the index would only ever match a "d" and every
  // numeric linkStyle index would be rejected as unsafe.
  const match = new RegExp(`^linkStyle${FLOWCHART_SPACE}+(?:default|(?:\\d+${FLOWCHART_SPACE}*,${FLOWCHART_SPACE}*)*\\d+)${FLOWCHART_SPACE}+(.+?)${FLOWCHART_SPACE}*$`, 'iu').exec(source);
  if (!match) return false;
  const seen = new Set<string>();
  const colorPattern = new RegExp(`^(fill|stroke|color)${FLOWCHART_SPACE}*:${FLOWCHART_SPACE}*${SAFE_FLOWCHART_COLOR}$`);
  const lengthPattern = SAFE_FLOWCHART_LENGTH;
  const properties = match[1].split(',').map(trimFlowchartWhitespace);
  return properties.length > 0 && properties.every(property => {
    const colorMatch = colorPattern.exec(property);
    if (colorMatch) {
      if (seen.has(colorMatch[1])) return false;
      seen.add(colorMatch[1]);
      return true;
    }
    if (lengthPattern.test(property)) {
      const name = property.split(':')[0].trim();
      if (seen.has(name)) return false;
      seen.add(name);
      return true;
    }
    const extended = extendedFlowchartStyleProperty(property);
    if (extended) {
      if (seen.has(extended)) return false;
      seen.add(extended);
      return true;
    }
    return false;
  });
}

function isSafeFlowchartClassAssignment(source: string): boolean {
  const match = new RegExp(`^class${FLOWCHART_SPACE}+(.+?)${FLOWCHART_SPACE}+(${FLOWCHART_IDENTIFIER})${FLOWCHART_SPACE}*$`, 'u').exec(source);
  if (!match || !isFlowchartClassIdentifier(match[2])) return false;
  return match[1].split(',').map(trimFlowchartWhitespace).every(isFlowchartClassIdentifier);
}

function isFlowchartClassIdentifier(value: string): boolean {
  return new RegExp(`^${FLOWCHART_IDENTIFIER}$`, 'u').test(value)
    && !FLOWCHART_CLASS_RESERVED_WORDS.has(value);
}

function isFlowchartClassPropertyStatement(source: string): boolean {
  return /^(?:fill|stroke|color)[ \t]*:[ \t]*\S/.test(source);
}

function trimFlowchartWhitespace(value: string): string {
  return value.replace(/^[ \t]+|[ \t]+$/g, '');
}

function flowchartClassStyleKeyword(source: string): 'classDef' | 'class' | null {
  if (startsWithFlowchartKeyword(source, 'classDef')) return 'classDef';
  if (startsWithFlowchartKeyword(source, 'class')) return 'class';
  return null;
}

function startsWithFlowchartKeyword(source: string, keyword: string): boolean {
  if (!source.startsWith(keyword)) return false;
  const next = source[keyword.length];
  return next === undefined || !FLOWCHART_IDENTIFIER_CHARACTER.test(next);
}

interface FlowchartStatementScan {
  statements: SourceLine[];
  unterminatedLabel: SupportSourceRange | null;
}

function scanFlowchartStatements(source: string): FlowchartStatementScan {
  const statements: SourceLine[] = [];
  let startOffset = 0;
  let lineStartOffset = 0;
  let lineNumber = 1;
  let statementLine = 1;
  let labelCloser: string | null = null;
  let labelRange: SupportSourceRange | null = null;
  let inComment = false;

  const push = (endOffset: number) => {
    const text = source.slice(startOffset, endOffset);
    if (!text.trim()) return;
    statements.push({ text, startOffset, endOffset, lineNumber: statementLine });
  };

  for (let index = 0; index < source.length; index += 1) {
    const character = source[index];
    if (inComment) {
      if (character === '\n' || character === '\r') {
        inComment = false;
        if (character === '\r' && source[index + 1] === '\n') index += 1;
        startOffset = index + 1;
        lineStartOffset = startOffset;
        lineNumber += 1;
        statementLine = lineNumber;
      }
      continue;
    }
    if (labelCloser === null && character === '%' && source[index + 1] === '%') {
      push(index);
      index += 1;
      inComment = true;
      continue;
    }
    // Inside a pipe edge label a backslash escapes the next character, so
    // `A -->|a \| b| B` does not close the label at the escaped pipe. This
    // mirrors the Rust lexer's edge-label reading (lexer.rs `InEdgeLabel`).
    if (labelCloser === '|' && character === '\\') {
      index += 1;
      continue;
    }
    let closer: string | null = null;
    if (labelCloser === null) {
      if (character === '[') closer = ']';
      else if (character === '(') closer = ')';
      else if (character === '{') closer = '}';
      else if (character === '>' && startsAsymmetricFlowchartLabel(source, index)) closer = ']';
      else if (character === '|') closer = '|';
    }
    if (closer !== null) {
      labelCloser = closer;
      const startColumn = index - lineStartOffset + 1;
      labelRange = {
        startOffset: index,
        endOffset: index + 1,
        startLine: lineNumber,
        startColumn,
        endLine: lineNumber,
        endColumn: startColumn + 1,
      };
    } else if (labelCloser === character) {
      labelCloser = null;
      labelRange = null;
    } else if (character === ';' && labelCloser === null) {
      push(index);
      startOffset = index + 1;
      statementLine = lineNumber;
    } else if (character === '\n' || character === '\r') {
      if (labelCloser === null) push(index);
      if (character === '\r' && source[index + 1] === '\n') index += 1;
      lineNumber += 1;
      lineStartOffset = index + 1;
      if (labelCloser === null) {
        startOffset = lineStartOffset;
        statementLine = lineNumber;
      }
    }
  }
  if (!inComment) push(source.length);
  return { statements, unterminatedLabel: labelRange };
}

export function topLevelFlowchartClassStyleRange(source: string): number | null {
  for (const statement of scanFlowchartStatements(source).statements) {
    const leading = statement.text.search(/[^ \t]/);
    if (leading >= 0 && flowchartClassStyleKeyword(statement.text.slice(leading)) !== null) {
      return statement.startOffset + leading;
    }
  }
  return null;
}

function startsAsymmetricFlowchartLabel(source: string, index: number): boolean {
  // A `>` is an asymmetric-shape opener only when it is not preceded by an
  // arrow character. Smart/full-width dashes are included so that an
  // un-normalized `A –> B` is not mistaken for an unterminated label either.
  return index === 0 || !/[-.=~>\u2013\u2014\u2212\uFF0D]/.test(source[index - 1]);
}

function detectUnsupportedSequenceFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  for (const line of linesWithRanges(source)) {
    if (/^\s*rect\b/i.test(line.text) && !isSupportedSequenceRect(line.text)) {
      features.push(unsupportedSyntax(
        'sequence.advanced',
        line,
        'Sequence rect frames require rgb() or hexadecimal colors.',
        'error',
      ));
    }
  }
  return features;
}

function isSupportedSequenceRect(source: string): boolean {
  const rgb = /^\s*rect\s+rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)\s*$/i.exec(source);
  if (rgb !== null) return rgb.slice(1).every(channel => Number(channel) <= 255);
  // rgba() is shape-checked here; the parser performs the authoritative
  // channel and alpha validation with a precise parse diagnostic.
  const rgba = /^\s*rect\s+rgba\(\s*[+-]?[\d.]+\s*,\s*[+-]?[\d.]+\s*,\s*[+-]?[\d.]+\s*,\s*[+-]?[\d.]+\s*\)\s*$/i.exec(source);
  if (rgba !== null) return true;
  const hex = /^\s*rect\s+#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\s*$/i.exec(source);
  return hex !== null;
}

function detectUnsupportedClassFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  for (const line of linesWithRanges(source)) {
    if (/^\s*click\b/i.test(line.text)) {
      features.push(unsupportedSyntax(
        'class.advanced',
        line,
        'Class click callbacks and links are ignored in static output.',
        'warning',
      ));
    } else if (/^\s*cssClass\b/i.test(line.text)) {
      features.push(unsupportedSyntax(
        'class.advanced',
        line,
        'Class cssClass directives are accepted but have no visual effect.',
        'warning',
      ));
    }
  }
  return features;
}

function detectUnsupportedZenUmlFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  for (const line of linesWithRanges(source)) {
    // `if` / `else` / `loop` / `for` / `foreach` / `while` control blocks and
    // `create` / `destroy` lifecycle lines are supported (lowered onto the
    // sequence layout); sequence-style `->>` / `-->>` arrows are accepted
    // aliases. What remains unsupported: sequence-style block keywords that
    // do not exist in the ZenUML dialect, and bare `return` statements.
    if (/^\s*(?:return|alt|opt|par|critical|break|end)\b/i.test(line.text)) {
      features.push(unsupportedSyntax(
        'zenuml.advanced',
        line,
        'ZenUML sequence-style block keywords and bare return statements are not supported yet.',
        'error',
      ));
    }
  }
  return features;
}

function detectUnsupportedXyChartFeatures(_source: string): UnsupportedFeature[] {
  // Numeric x-axis ranges, horizontal orientation, axis titles, auto ranges,
  // and accTitle/accDescr are all supported; unsupported configuration only
  // appears via front-matter, which fails parsing with a precise diagnostic.
  return [];
}

function detectUnsupportedSankeyFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  const records: { source: string; target: string; line: SourceLine }[] = [];
  // `accTitle:` / `accDescr:` are shared accessibility metadata: the parser
  // strips them for every family, so they must pass this gate instead of being
  // mistaken for a configuration directive or a malformed CSV record. A
  // multi-line `accDescr { ... }` block is skipped as a unit.
  let inAccessibilityBlock = false;
  // `config:` blocks and `---` YAML fences are accepted; `showValues` renders
  // link values, any other key is ignored with a non-blocking warning.
  let inConfigBlock = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (inAccessibilityBlock) {
      if (trimmed === '}') inAccessibilityBlock = false;
      continue;
    }
    if (!trimmed || trimmed.startsWith('%%') || /^sankey(?:-beta)?\b/i.test(trimmed)) continue;
    if (/^accDescr\s*\{$/i.test(trimmed)) {
      inAccessibilityBlock = true;
      continue;
    }
    if (/^acc(?:Title|Descr)\b/i.test(trimmed)) continue;
    if (trimmed === '---') {
      inConfigBlock = !inConfigBlock;
      continue;
    }
    if (/^(?:config|sankey):\s*$/i.test(trimmed)) {
      inConfigBlock = true;
      continue;
    }
    if (inConfigBlock) {
      if (/^\s/.test(line.text)) {
        const entry = /^\s*([\w-]+)\s*:/i.exec(line.text);
        if (entry && entry[1]!.toLowerCase() !== 'showvalues') {
          features.push(unsupportedSyntax(
            'sankey.config-ignored',
            line,
            `Sankey config key "${entry[1]}" has no effect and is ignored.`,
            'warning',
          ));
        }
        continue;
      }
      inConfigBlock = false;
    }
    const fields = parseSankeyCsvRecord(line.text);
    if (!fields || fields.length !== 3 || !fields[0] || !fields[1]) {
      features.push(unsupportedSyntax('sankey.invalidCsv', line, 'Sankey rows must be valid three-column source,target,value CSV records.', 'error'));
      continue;
    }
    const value = Number(fields[2]);
    if (!Number.isFinite(value) || value <= 0) {
      features.push(unsupportedSyntax('sankey.invalidValue', line, 'Sankey values must be finite positive numbers.', 'error'));
      continue;
    }
    records.push({ source: fields[0], target: fields[1], line });
  }
  if (!features.some(feature => feature.id === 'sankey.invalidCsv') && sankeyHasCycle(records)) {
    features.push(unsupportedSyntax('sankey.cycle', records[0]?.line ?? linesWithRanges(source)[0], 'Sankey diagrams cannot contain cycles.', 'error'));
  }
  return features;
}

function detectUnsupportedQuadrantFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let header: SourceLine | undefined;
  let body = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%')) continue;
    if (!body && trimmed === '---') {
      if (header) { header = undefined; body = true; }
      else header = line;
      continue;
    }
    if (header) {
      // The native parser verifies nesting, duplicates, exact values and bounds.
      if (!trimmed.startsWith('#') && !/^(config|quadrantChart|chartWidth|chartHeight|themeVariables|quadrant[1-4]TextFill):(?:\s|$)/.test(trimmed)) {
        features.push(unsupportedSyntax('quadrant.advanced', line,
          'Quadrant frontmatter only supports chartWidth, chartHeight and quadrant text fills.', 'error'));
      }
      continue;
    }
    body = true;
    if (/^(?:---|config:|themeVariables:)/i.test(trimmed)) features.push(unsupportedSyntax('quadrant.advanced', line,
      'Quadrant configuration belongs in a leading header.', 'error'));
  }
  if (header) features.push(unsupportedSyntax('quadrant.advanced', header,
    'Quadrant frontmatter is missing its closing delimiter.', 'error'));
  return features;
}

/**
 * Mermaid's architecture `ID` terminal, `[\w]([-\w]*\w)?`: a word character,
 * then word characters or `-`, ending on a word character. `--` inside an id
 * is legal. This mirrors the Rust parser's rule;
 * `tests/architecture-real-wasm.test.ts` checks that anything the gate
 * admits also parses.
 */
function isArchitectureId(value: string | undefined): value is string {
  return typeof value === 'string' && /^[A-Za-z0-9_](?:[A-Za-z0-9_-]*[A-Za-z0-9_])?$/.test(value);
}

/** Mermaid's architecture `ARCH_ICON` terminal: `[\w-:]+`, e.g. `logos:aws-lambda`. */
function isArchitectureIcon(value: string): boolean {
  return /^[\w:-]+$/.test(value);
}

/**
 * Walk the tail of a `service` / `group` / `junction` statement the way the
 * parser does — `id (icon | "icon text")? [title]? (in <group>)`, in that
 * order — and return false when it holds anything else. Every part after the
 * id is optional; a group does not take icon text; a junction is only an id.
 */
function matchesArchitectureDeclaration(tail: string, kind: 'service' | 'group' | 'junction'): boolean {
  let rest = tail.trim();
  const id = /^[A-Za-z0-9_-]+/.exec(rest)?.[0];
  if (!isArchitectureId(id)) return false;
  rest = rest.slice(id.length).trimStart();

  if (kind !== 'junction' && rest.startsWith('(')) {
    const end = rest.indexOf(')');
    if (end === -1 || !isArchitectureIcon(rest.slice(1, end))) return false;
    rest = rest.slice(end + 1).trimStart();
  } else if (kind === 'service' && (rest.startsWith('"') || rest.startsWith("'"))) {
    const end = architectureQuotedEnd(rest);
    if (end === -1) return false;
    rest = rest.slice(end + 1).trimStart();
  }

  if (kind !== 'junction' && rest.startsWith('[')) {
    const end = architectureTitleEnd(rest);
    if (end === -1) return false;
    rest = rest.slice(end + 1).trimStart();
  }

  if (rest === '') return true;
  const parent = /^in\s+([A-Za-z0-9_-]+)\s*$/.exec(rest);
  return isArchitectureId(parent?.[1]);
}

/** Index of the quote that closes the quoted string starting at `text[0]`. */
function architectureQuotedEnd(text: string): number {
  const quote = text[0];
  for (let index = 1; index < text.length; index += 1) {
    if (text[index] === '\\') {
      index += 1;
    } else if (text[index] === quote) {
      return index;
    }
  }
  return -1;
}

/**
 * Index of the `]` that closes a title starting at `text[0] === '['`, or -1.
 * A quoted title may contain `]` and may have whitespace before its bracket;
 * an unquoted one ends at the first `]`.
 */
function architectureTitleEnd(text: string): number {
  const inner = text.slice(1);
  if (inner.startsWith('"') || inner.startsWith("'")) {
    const quoteEnd = architectureQuotedEnd(inner);
    if (quoteEnd !== -1) {
      const gap = /^\s*/.exec(inner.slice(quoteEnd + 1))![0].length;
      if (inner[quoteEnd + 1 + gap] === ']') return quoteEnd + 2 + gap;
    }
  }
  const plainEnd = inner.indexOf(']');
  return plainEnd === -1 ? -1 : plainEnd + 1;
}

/**
 * Walk a relationship the way the parser reads its tokens:
 * `id ({group})? :port (<)? (-- | - [title] -) (>)? port: id ({group})?`.
 *
 * Both ports are mandatory. `--` is one token, so its dashes must touch; a
 * title is `[\w ]+` or a quoted string between two lone dashes. Splitting on
 * `--` would not do, because an id may itself contain `--`.
 */
function matchesArchitectureRelationship(line: string): boolean {
  let rest = line.trim();
  // A token's characters may not be separated by whitespace; what follows
  // one may be preceded by it, as in Mermaid's grammar.
  const tight = (literal: string): boolean => {
    if (!rest.startsWith(literal)) return false;
    rest = rest.slice(literal.length).trimStart();
    return true;
  };
  const take = (literal: string): boolean => {
    rest = rest.trimStart();
    return tight(literal);
  };
  const takeId = (): boolean => {
    rest = rest.trimStart();
    // Dashes that would end the run belong to the arrow, not the id.
    const id = (/^[A-Za-z0-9_-]+/.exec(rest)?.[0] ?? '').replace(/-+$/, '');
    if (!isArchitectureId(id)) return false;
    rest = rest.slice(id.length);
    return true;
  };
  const takePort = (): boolean => {
    rest = rest.trimStart();
    if (!/^[TBLR]/.test(rest)) return false;
    rest = rest.slice(1).trimStart();
    return true;
  };
  // A title follows its `[` directly: `\w` and spaces, or a quoted string.
  const takeTitle = (): boolean => {
    if (rest.startsWith('"') || rest.startsWith("'")) {
      const end = architectureQuotedEnd(rest);
      if (end === -1) return false;
      rest = rest.slice(end + 1).trimStart();
      return true;
    }
    const end = rest.indexOf(']');
    if (end === -1 || !/^[\w ]+$/.test(rest.slice(0, end))) return false;
    rest = rest.slice(end);
    return true;
  };

  if (!takeId()) return false;
  take('{group}');
  if (!take(':') || !takePort()) return false;
  take('<');
  rest = rest.trimStart();
  if (rest.startsWith('-') && rest.slice(1).trimStart().startsWith('[')) {
    if (!tight('-') || !rest.startsWith('[')) return false;
    // Nothing may trim the spaces that can be part of the title.
    rest = rest.slice(1);
    if (!takeTitle() || !take(']') || !take('-')) return false;
  } else if (!rest.startsWith('--')) {
    // `--` is one token: its dashes touch.
    return false;
  } else {
    rest = rest.slice(2).trimStart();
  }
  take('>');
  if (!takePort() || !take(':') || !takeId()) return false;
  take('{group}');
  return rest.trim() === '';
}

function detectUnsupportedArchitectureFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  // `accDescr { ... }` blocks and a leading `---` frontmatter block are
  // metadata the parser strips as a unit, so their lines are skipped as a
  // unit too. Frontmatter only counts before the first line of the diagram.
  let inDescriptionBlock = false;
  let inFrontmatter = false;
  let seenContent = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (inDescriptionBlock) {
      if (trimmed === '}') inDescriptionBlock = false;
      continue;
    }
    if (inFrontmatter) {
      if (trimmed === '---') inFrontmatter = false;
      continue;
    }
    if (!trimmed || trimmed.startsWith('%%')) continue;
    if (!seenContent && trimmed === '---') {
      inFrontmatter = true;
      continue;
    }
    seenContent = true;
    if (/^(?:architecture(?:-beta)?)$/.test(trimmed)) continue;
    // `title <text>`, `accTitle:`, and `accDescr:` are metadata Mermaid keeps
    // without drawing, like the `title` of the frontmatter above.
    if (trimmed.startsWith('accTitle:') || trimmed.startsWith('accDescr:')) {
      if (/^accDescr:\s*\{$/.test(trimmed)) inDescriptionBlock = true;
      continue;
    }
    if (/^accDescr\s*\{$/.test(trimmed)) {
      inDescriptionBlock = true;
      continue;
    }
    const [keyword, tail] = splitKeyword(trimmed);
    if (keyword === 'title') continue;
    const declaration = (keyword === 'service' || keyword === 'group' || keyword === 'junction')
      && matchesArchitectureDeclaration(tail, keyword);
    const alignment = keyword === 'align' && /^align\s+(?:row|column)(?:\s+[A-Za-z0-9_-]+)*$/.test(trimmed)
      && trimmed.split(/\s+/).slice(2).every(isArchitectureId);
    const relationship = matchesArchitectureRelationship(trimmed);
    if (alignment) {
      // The hint is parsed and kept in the AST, but the delegated flowchart
      // layout cannot force row/column grouping: degrade with a warning
      // instead of failing the whole diagram.
      features.push(unsupportedSyntax(
        'architecture.align-ignored',
        line,
        'Architecture align hints are recorded but the layout does not enforce row or column grouping.',
        'warning',
      ));
      continue;
    }
    if (!declaration && !relationship) {
      features.push(unsupportedSyntax(
        'architecture.advanced',
        line,
        'Architecture statements must be service, group, junction, or align declarations, title directives, or id:port -- id:port relationships.',
        'error',
      ));
    }
  }
  return features;
}

/** Split `keyword <tail>` at the first run of whitespace; no keyword yields the whole text. */
function splitKeyword(statement: string): [string, string] {
  const match = /^(\S+)(?:\s+([\s\S]*))?$/.exec(statement);
  return match ? [match[1]!, match[2] ?? ''] : [statement, ''];
}

/** A block identifier: a letter or `_`, then letters, digits, or `_`. */
const BLOCK_ID = /^[A-Za-z_][A-Za-z0-9_]*$/;
/** A grid cell: `id`, `id["Label"]`, `space`, each with an optional `:span`. */
const BLOCK_CELL = /^(?:(?:space|[A-Za-z_][A-Za-z0-9_]*(?:\["[^"\r\n]+"\])?)(?::[1-9]\d*)?)$/;
/** Canonical quoted leaf shapes. Match pairs explicitly: a mixed closer is not a label. */
const BLOCK_SHAPES = new Map([
  ['(', ')'], ['([', '])'], ['[[', ']]'], ['[(', ')]'],
  ['((', '))'], ['(((', ')))'], ['{', '}'], ['{{', '}}'],
]);
function isBlockShape(word: string): boolean {
  const m = /^[A-Za-z_][A-Za-z0-9_]*([(\[{]{1,3})"[^"\r\n]+"([)\]}]{1,3})(?::[1-9]\d*)?$/.exec(word);
  return !!m && BLOCK_SHAPES.get(m[1]!) === m[2];
}

/** A relationship written as one word, `a-->b` or `a--b`. */
const BLOCK_RELATIONSHIP = /^[A-Za-z_][A-Za-z0-9_]*(?:--|-->)[A-Za-z_][A-Za-z0-9_]*$/;
/** Canonical quoted arrow captions; keep the legacy block-beta grammar unchanged. */
const BLOCK_ARROW_CAPTION = /^[A-Za-z_][A-Za-z0-9_]*\s*--\s*"([^"\r\n]+)"\s*-->\s*[A-Za-z_][A-Za-z0-9_]*$/;

function blockCaptionEnd(words: string[], start: number): number {
  if (!words[start]!.includes('--') && !words[start + 1]?.startsWith('--')) return start;
  for (let end = start + 1; end <= Math.min(words.length, start + 5); end++) {
    if (BLOCK_ARROW_CAPTION.exec(words.slice(start, end).join(' '))?.[1]?.trim()) return end;
  }
  return start;
}
/** A composite opener: the anonymous `block`, or `block:id["Label"][:span]`. */
const BLOCK_COMPOSITE = /^block(?::[A-Za-z_][A-Za-z0-9_]*(?:\["[^"\r\n]+"\])?(?::[1-9]\d*)?)?$/;

/**
 * Split a block line into its words. A quoted label keeps its spaces; `null`
 * when a label is left open, as in the parser.
 */
function splitBlockWords(line: string): string[] | null {
  const words: string[] = [];
  let word = '';
  let depth = 0;
  let quoted = false;
  for (const character of line) {
    if (character === '"') {
      quoted = !quoted;
      word += character;
    } else if (character === '[' && !quoted) {
      depth += 1;
      word += character;
    } else if (character === ']' && !quoted) {
      if (depth === 0) return null;
      depth -= 1;
      word += character;
    } else if (/\s/.test(character) && depth === 0 && !quoted) {
      if (word) words.push(word);
      word = '';
    } else {
      word += character;
    }
  }
  if (depth !== 0 || quoted) return null;
  if (word) words.push(word);
  return words;
}

function detectUnsupportedBlockFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  const unsupported = (line: SourceLine) => features.push(unsupportedSyntax(
    'block.advanced',
    line,
    'Block statements must be columns, cells, composites, or relationships between declared blocks. Canonical block supports quoted captions on --> links; other arrow forms, advanced shapes, classes, and styles are not supported yet.',
    'error',
  ));
  // One entry per open grid, the document's own first: whether it has
  // placed a block yet, which is where its width may no longer be declared.
  // A stray `end` is reported on its own line and a composite left open on
  // the last statement of the diagram.
  const grids: boolean[] = [false];
  let canonical = false;
  let last: SourceLine | null = null;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%')) continue;
    // Only the first statement is the diagram header. A later bare 'block'
    // opens an anonymous grid, even when the document uses the same word.
    if (!last && (trimmed === 'block' || trimmed === 'block-beta')) {
      canonical = trimmed === 'block';
      last = line;
      continue;
    }
    last = line;
    // A line may hold several statements, as in Mermaid: `A block:g B end C`.
    const words = splitBlockWords(trimmed);
    if (!words) {
      unsupported(line);
      continue;
    }
    let valid = true;
    let index = 0;
    while (index < words.length && valid) {
      const word = words[index]!;
      const captionEnd = canonical ? blockCaptionEnd(words, index) : index;
      if (captionEnd > index) {
        index = captionEnd;
      } else if (word === 'columns' && /^(?:auto|[1-9]\d*)$/.test(words[index + 1] ?? '')) {
        valid = !grids[grids.length - 1];
        index += 2;
      } else if (word === 'block' || word.startsWith('block:')) {
        valid = BLOCK_COMPOSITE.test(word);
        if (valid) {
          grids[grids.length - 1] = true;
          grids.push(false);
        }
        index += 1;
      } else if (word === 'end') {
        if (grids.length === 1) valid = false;
        else grids.pop();
        index += 1;
      } else if (BLOCK_ID.test(word) && (words[index + 1] === '--' || words[index + 1] === '-->') && BLOCK_ID.test(words[index + 2] ?? '')) {
        // A relationship is three words, or one that carries its arrow.
        index += 3;
      } else {
        valid = BLOCK_CELL.test(word) || (canonical && isBlockShape(word)) || BLOCK_RELATIONSHIP.test(word);
        if (valid) grids[grids.length - 1] = true;
        index += 1;
      }
    }
    if (!valid) unsupported(line);
  }
  if (grids.length > 1 && last) {
    features.push(unsupportedSyntax(
      'block.advanced',
      last,
      'Block composite opened without its closing end.',
      'error',
    ));
  }
  return features;
}

function detectUnsupportedKanbanFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%') || trimmed === 'kanban') continue;
    if (/^(?:---|config:|ticketBaseUrl:)/.test(trimmed)) {
      features.push(unsupportedSyntax(
        'kanban.advanced',
        line,
        'Kanban YAML configuration, ticketBaseUrl, and custom styles are not supported yet.',
        'error',
      ));
      continue;
    }
    const metadata = /@\{([^}\r\n]*)\}/.exec(trimmed);
    if (metadata) {
      // `ticket` renders in the card label, `assigned`/`priority` combine
      // into a subtitle line; unknown keys are ignored with a non-blocking
      // warning.
      const keys = metadata[1]!.split(',').map(pair => pair.split(':')[0]!.trim().toLowerCase()).filter(Boolean);
      const base = trimmed.replace(/@\{[^}\r\n]*\}/, '').trim();
      const item = /^(?:[\p{L}_][\p{L}\p{N}_-]*\[[^\]\r\n]+\]|\[[^\]\r\n]+\]|[^@\[\]\r\n]+)$/u.test(base);
      if (!item) {
        features.push(unsupportedSyntax(
          'kanban.advanced',
          line,
          'Kanban metadata lines must attach to a task or column item.',
          'error',
        ));
      }
      for (const key of keys.filter(key => key !== 'ticket' && key !== 'assigned' && key !== 'priority')) {
        features.push(unsupportedSyntax(
          'kanban.metadata-ignored',
          line,
          `Kanban metadata key "${key}" has no effect and is ignored.`,
          'warning',
        ));
      }
      continue;
    }
    const item = /^(?:[\p{L}_][\p{L}\p{N}_-]*\[[^\]\r\n]+\]|\[[^\]\r\n]+\]|[^@\[\]\r\n]+)$/u.test(trimmed);
    if (!item) {
      features.push(unsupportedSyntax(
        'kanban.advanced',
        line,
        'Kanban task metadata, ticket configuration, YAML, custom styles, and advanced syntax are not supported yet.',
        'error',
      ));
    }
  }
  return features;
}

function detectUnsupportedTreemapFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let header: SourceLine | undefined;
  let bodyStarted = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || (header ? trimmed.startsWith('#') : trimmed.startsWith('%%'))) continue;
    if (header) {
      if (trimmed === '---') {
        header = undefined;
        bodyStarted = true;
        continue;
      }
      // Only recognize scalar spellings here. WASM checks exact nesting,
      // bounds and duplicates before applying any option.
      let allowed = /^(?:title:\s*\S.*|config:|treemap:)$/.test(trimmed);
      const setting = /^(theme|diagramPadding|valueFormat):\s*(.*?)$/.exec(trimmed);
      if (setting) {
        const raw = setting[2]!;
        const unquoted = /^(["'])(.*)\1$/.exec(raw)?.[2] ?? raw;
        allowed = setting[1] === 'theme' ? unquoted === 'forest'
          : setting[1] === 'diagramPadding' ? /^\d+$/.test(raw) && Number(raw) <= 1024
            : /^(?:\$0,0|\$,?|,|\$?,?\.[0-6][f%])$/.test(unquoted);
      }
      if (!allowed) features.push(unsupportedSyntax(
        'treemap.advanced', line, 'Unsupported Treemap frontmatter option.', 'error',
      ));
      continue;
    }
    if (!bodyStarted && trimmed === '---') {
      header = line;
      continue;
    }
    bodyStarted = true;
    if (/^(?:---|config:|class\b|style\b|themeVariables:)/i.test(trimmed)) {
      features.push(unsupportedSyntax(
        'treemap.advanced', line, 'Treemap configuration belongs in a leading header. General class assignments and inline styles are unsupported.', 'error',
      ));
    }
  }
  if (header) features.push(unsupportedSyntax(
    'treemap.advanced', header, 'Treemap frontmatter is missing its closing delimiter.', 'error',
  ));
  return features;
}

function detectUnsupportedRadarFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let header: SourceLine | undefined;
  let body = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%')) continue;
    if (!body && trimmed === '---') {
      if (header) { header = undefined; body = true; }
      else header = line;
      continue;
    }
    if (header) {
      if (!trimmed.startsWith('#') && !/^title:\s*\S/.test(trimmed)) {
        features.push(unsupportedSyntax('radar.advanced', line, 'Radar frontmatter only supports a scalar title.', 'error'));
      }
      continue;
    }
    body = true;
    if (/^(?:---|config:|themeVariables:|classDef\b|class\b|style\b)/i.test(trimmed) || /:::[A-Za-z0-9_-]+/.test(trimmed)) {
      features.push(unsupportedSyntax(
        'radar.advanced', line,
        'Radar advanced YAML options, classes, and custom styles are not supported yet.', 'error',
      ));
    }
  }
  if (header) features.push(unsupportedSyntax('radar.advanced', header,
    'Radar frontmatter is missing its closing delimiter.', 'error'));
  return features;
}

function detectUnsupportedPacketFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let header: SourceLine | undefined;
  let body = false;
  for (const line of linesWithRanges(source)) {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%')) continue;
    if (!body && trimmed === '---') {
      if (header) { header = undefined; body = true; }
      else header = line;
      continue;
    }
    if (header) {
      // Layout options are interpreted and validated once in the Rust parser.
      // Keep unknown styles/configurations out of the rendering pipeline.
      if (!trimmed.startsWith('#') && !/^(title|config|packet|bitOrder|bitsPerRow|showBits|themeVariables|startByteColor):(?:\s|$)/.test(trimmed)) {
        features.push(unsupportedSyntax('packet.advanced', line,
          'Packet frontmatter only supports title, config.packet layout, and themeVariables.packet.startByteColor.', 'error'));
      }
      continue;
    }
    body = true;
    if (/^(?:---|config:|themeVariables:|classDef\b|class\b|style\b)/i.test(trimmed) || /:::[A-Za-z0-9_-]+/.test(trimmed)) {
      features.push(unsupportedSyntax('packet.advanced', line,
        'Packet classes, styles, and configuration outside a leading header are not supported.', 'error'));
    }
  }
  if (header) features.push(unsupportedSyntax('packet.advanced', header,
    'Packet frontmatter is missing its closing delimiter.', 'error'));
  return features;
}

function detectUnsupportedVennFeatures(source: string): UnsupportedFeature[] {
  return linesWithRanges(source).flatMap(line => {
    const trimmed = line.text.trim();
    if (!trimmed || trimmed.startsWith('%%') || trimmed === 'venn-beta') return [];
    return /^(?:---|config:|themeVariables:|classDef\b|class\b|style\b)/i.test(trimmed) || /:::[A-Za-z0-9_-]+/.test(trimmed)
      ? [unsupportedSyntax('venn.advanced', line, 'Venn custom styles and configuration are not supported yet.', 'error')]
      : [];
  });
}

function parseSankeyCsvRecord(line: string): string[] | null {
  const fields: string[] = [];
  let field = '';
  let quoted = false;
  for (let index = 0; index < line.trim().length; index += 1) {
    const character = line.trim()[index];
    if (character === '"' && quoted && line.trim()[index + 1] === '"') {
      field += '"';
      index += 1;
    } else if (character === '"') {
      quoted = !quoted;
    } else if (character === ',' && !quoted) {
      fields.push(field.trim());
      field = '';
    } else {
      field += character;
    }
  }
  if (quoted) return null;
  fields.push(field.trim());
  return fields;
}

function sankeyHasCycle(records: { source: string; target: string }[]): boolean {
  const graph = new Map<string, string[]>();
  for (const record of records) graph.set(record.source, [...(graph.get(record.source) ?? []), record.target]);
  const states = new Map<string, 0 | 1 | 2>();
  const visit = (node: string): boolean => {
    const state = states.get(node) ?? 0;
    if (state === 1) return true;
    if (state === 2) return false;
    states.set(node, 1);
    if ((graph.get(node) ?? []).some(visit)) return true;
    states.set(node, 2);
    return false;
  };
  return [...graph.keys()].some(visit);
}

function collectSubgraphIds(lines: SourceLine[]): Set<string> {
  const ids = new Set<string>();
  for (const line of lines) {
    const match = line.text.trimStart().match(/^subgraph\s+([A-Za-z0-9_-]+)(?:\s|$)/i);
    if (match) ids.add(match[1]);
  }
  return ids;
}



function planned(diagramType: DiagramType): DiagramSupportEntry {
  return {
    diagramType,
    status: 'planned',
    supportedSyntax: [],
    unsupportedSyntax: [
      {
        id: `diagram.${diagramType}`,
        label: `${diagramType} diagrams`,
        status: 'unsupported',
        notes: 'Planned for a future compatibility roadmap.',
      },
    ],
  };
}

function fullySupported(diagramType: DiagramType, capabilities: SyntaxCapability[]): DiagramSupportEntry {
  return {
    diagramType,
    status: 'supported',
    supportedSyntax: capabilities,
    unsupportedSyntax: [],
  };
}

function partialSequence(): DiagramSupportEntry {
  return {
    diagramType: 'sequence',
    status: 'partial',
    supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
      { id: 'sequence.participants', label: 'explicit or inferred participants and actors', status: 'supported' },
      { id: 'sequence.message', label: 'direct messages with labels', status: 'supported' },
      { id: 'sequence.activation', label: 'activation and deactivation bars', status: 'supported' },
      { id: 'sequence.note', label: 'left, right, and over notes', status: 'supported' },
      { id: 'sequence.control', label: 'loop, alternative, option, parallel, critical, and break blocks', status: 'supported' },
      { id: 'sequence.autonumber', label: 'autonumber labels with optional start and increment', status: 'supported' },
      { id: 'sequence.rect', label: 'rgb(), rgba(), and hex-framed sequence regions', status: 'supported' },
      { id: 'sequence.cross-ending', label: 'cross-ended messages: solid (-x) and dashed (--x)', status: 'supported' },
      { id: 'sequence.async-ending', label: 'async open-arrow messages (-) and --))', status: 'supported' },
      { id: 'sequence.lifecycle', label: 'create/destroy participant lifecycle with lifeline termination', status: 'supported' },
      { id: 'sequence.box', label: 'box participant groups with colors and labels', status: 'supported' },
      { id: 'sequence.bare-line', label: 'no-head line messages (-> and -->)', status: 'supported' },
      { id: 'sequence.links', label: 'bidirectional links: canonical <<->>/<<-->> and legacy <->/<-->', status: 'supported' },
    ],
    unsupportedSyntax: [
      { id: 'sequence.advanced', label: 'invalid rect colors', status: 'unsupported' },
    ],
  };
}

function partialClass(): DiagramSupportEntry {
  return {
    diagramType: 'class',
    status: 'partial',
    supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
      { id: 'class.definition', label: 'named class declarations', status: 'supported' },
      { id: 'class.members', label: 'member blocks, member shorthand lines, and classifier annotations rendered inside class boxes', status: 'supported' },
      { id: 'class.relations', label: 'inheritance, composition, aggregation, association, link, dependency, and realization relations with labels and quoted cardinalities', status: 'supported' },
      { id: 'class.namespaces', label: 'namespace containers rendered as labeled boxes', status: 'supported' },
      { id: 'class.style', label: 'style directives and classDef definitions with safe hexadecimal or CSS named colors, stroke-width, and stroke-dasharray', status: 'supported' },
      { id: 'class.notes', label: 'note for / left of / right of / floating class notes rendered as dashed-linked note boxes', status: 'supported' },
      { id: 'class.direction', label: 'direction TB/BT/LR/RL applied to the class diagram layout (defaults to LR)', status: 'supported' },
    ],
    unsupportedSyntax: [
      { id: 'class.advanced', label: 'click callbacks, and cssClass directives without visual effect', status: 'unsupported' },

    ],
  };
}

function partialState(): DiagramSupportEntry {
  return { diagramType: 'state', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
    { id: 'state.transition', label: 'named states, directed transitions, and labeled transitions', status: 'supported' },
    { id: 'state.direction', label: 'layout direction directive (TD, TB, BT, LR, RL)', status: 'supported' },
    { id: 'state.pseudostates', label: 'start ([*]) and end ([*]) pseudostates', status: 'supported' },
    { id: 'state.composites', label: 'composite state blocks with flattened inner transitions and state aliases', status: 'supported' },
    { id: 'state.pseudostate-glyphs', label: 'choice diamonds and fork/join bars', status: 'supported' },
    { id: 'state.notes', label: 'left/right notes rendered as attached note boxes', status: 'supported' },
  ], unsupportedSyntax: [
    { id: 'state.advanced', label: 'concurrent regions render flattened into one graph (warned) and custom state styling', status: 'unsupported' },
  ] };
}

function partialEr(): DiagramSupportEntry {
  return { diagramType: 'er', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
    { id: 'er.relationship', label: 'full crow’s-foot cardinality grammar (|o, ||, }o, }| -- .. o|, ||, o{, |{) with labels', status: 'supported' },
    { id: 'er.direction', label: 'top-level direction TB, BT, LR or RL', status: 'supported' },
    { id: 'er.standalone-entities', label: 'standalone identifiers and plain double-quoted Unicode names (also used in attributes and symbol-based relationships)', status: 'supported' },
    { id: 'er.entity-aliases', label: 'entity declaration aliases with stable relationship IDs', status: 'supported' },
    { id: 'er.cardinality-aliases', label: 'documented cardinality words with to or optionally to for unquoted IDs', status: 'supported' },
    { id: 'er.attributes', label: 'entity attribute blocks with plain or quoted names, key markers and comments rendered inside entity boxes', status: 'supported' },
  ], unsupportedSyntax: [
    { id: 'er.advanced', label: 'Markdown entity formatting, compound ER groups, custom entity styling and relationship color directives', status: 'unsupported' },
  ] };
}

function partialTimeline(): DiagramSupportEntry {
  return { diagramType: 'timeline', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, 
    { id: 'timeline.period-event', label: 'ordered period and event entries', status: 'supported' },
    { id: 'timeline.sections', label: 'section groupings rendered as period prefixes', status: 'supported' },
    { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' },
  ], unsupportedSyntax: [
    { id: 'timeline.advanced', label: 'advanced styling and event metadata', status: 'unsupported' },
  ] };
}

function partialMindmap(): DiagramSupportEntry { return { diagramType: 'mindmap', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'mindmap.indent', label: 'space-indented hierarchy', status: 'supported' }, { id: 'mindmap.shapes', label: 'square, rounded, circle, stadium, cylinder, hexagon, and asymmetric node shapes', status: 'supported' }, { id: 'mindmap.icons', label: 'FontAwesome 4 icons rendered from ::icon() declarations; unknown icons degrade to plain text', status: 'supported' }], unsupportedSyntax: [{ id: 'mindmap.advanced', label: 'markdown strings and icon packs outside FontAwesome 4 (warned, rendered as text)', status: 'unsupported' }] }; }
function detectUnsupportedUsecaseFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let frontmatter = false;
  for (const line of linesWithRanges(source)) {
    const value = line.text.trim();
    if (!value || value.startsWith('%%')) continue;
    if (!frontmatter && value === '---') { frontmatter = true; continue; }
    if (!frontmatter || value === '---') break;
    if (/^usecase\s*:/.test(value) || /^theme:\s*(redux|neo)/i.test(value)) {
      features.push(unsupportedSyntax('usecase.config', line, 'These values are not supported by the native use case renderer.', 'error'));
    } else if (/^(?:look|layout)\s*:/.test(value)) {
      features.push(unsupportedSyntax('usecase.engine-native', line, 'Uses xmermaid native layout and draw style, not the requested Mermaid engine/look.', 'warning'));
    }
  }
  return features;
}

function partialUsecase(): DiagramSupportEntry {
  return {
    diagramType: 'usecase', status: 'partial',
    supportedSyntax: [
      { ...HTML_LABEL_LINE_BREAKS },
      { id: 'usecase.actors-and-cases', label: 'actors and elliptical/rectangular use cases with named or quoted labels', status: 'supported' },
      { id: 'usecase.business-stereotypes', label: 'normal and hollow actors, business actors and ellipses, and one plain visible stereotype per actor or case', status: 'supported' },
      { id: 'usecase.boundaries', label: 'flat named system boundaries owning only their enclosed actors and cases', status: 'supported' },
      { id: 'usecase.associations', label: 'directed, undirected and labelled associations; circle and cross endpoint markers', status: 'supported' },
      { id: 'usecase.dependencies', label: 'explicit include, extend and generalization with validated endpoint types', status: 'supported' },
      { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' },
    ],
    unsupportedSyntax: [
      { id: 'usecase.config', label: 'icon metadata, custom styles, rich labels, notes, JSON, package/nested boundaries, or Mermaid theme/layout options', status: 'unsupported' },
    ],
  };
}

function partialRequirement(): DiagramSupportEntry { return { diagramType: 'requirement', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'requirement.block', label: 'typed requirement blocks with id, text, risk, and verification method', status: 'supported' }, { id: 'requirement.relationship', label: 'seven relationship types with forward and reversed syntax', status: 'supported' }, { id: 'requirement.element', label: 'named elements with type and plain-text document references', status: 'supported' }, { id: 'requirement.direction', label: 'TB, BT, LR and RL layout direction', status: 'supported' }, { id: 'requirement.style', label: 'safe requirement and element style/classDef/class, shorthand and default classes', status: 'supported' }], unsupportedSyntax: [{ id: 'requirement.advanced', label: 'arbitrary CSS, rich Markdown text, Mermaid-specific looks and layout engines', status: 'unsupported' }] }; }
function partialGitGraph(): DiagramSupportEntry { return { diagramType: 'gitgraph', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'gitgraph.chronology', label: 'chronological branch lanes and distinct fork exits, in LR, TB or BT orientation', status: 'supported' }, { id: 'gitgraph.commit', label: 'commits with ids, tags, HIGHLIGHT coloring, and crossed REVERSE markers', status: 'supported' }, { id: 'gitgraph.named-main', label: 'leading config.gitGraph.mainBranchName, isolated to the initial branch', status: 'supported' }, { id: 'gitgraph.same-name-lanes', label: 'explicit repeated display names on different branches; ambiguous bare cherry-pick targets are rejected', status: 'supported' }, { id: 'gitgraph.branch-merge', label: 'branch creation makes that branch current; explicit checkout and two-parent merge history', status: 'supported' }, { id: 'gitgraph.cherry-pick', label: 'cherry-pick across branches; merge picks require an immediate parent, distinct from copied provenance', status: 'supported' }], unsupportedSyntax: [{ id: 'gitgraph.advanced', label: 'custom branch order, hidden branch or commit captions, parallel commits, and arbitrary diagram theme options', status: 'unsupported' }] }; }
function partialC4(): DiagramSupportEntry { return { diagramType: 'c4', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'c4.element', label: 'people, systems, containers, components, and external elements', status: 'supported' }, { id: 'c4.relationship', label: 'labeled directional relationships', status: 'supported' }, { id: 'c4.relationship-directions', label: 'Rel_Left/Right/Up/Down/Neighbor and BiRel', status: 'supported' }, { id: 'c4.boundaries', label: 'system, container, and enterprise boundaries plus deployment nodes rendered as containers', status: 'supported' }], unsupportedSyntax: [{ id: 'c4.advanced', label: 'custom element styling and relationship index macros', status: 'unsupported' }] }; }
function partialZenUml(): DiagramSupportEntry { return { diagramType: 'zenuml', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'zenuml.call', label: 'labeled direct calls', status: 'supported' }, { id: 'zenuml.return', label: 'labeled returns', status: 'supported' }, { id: 'zenuml.declarations', label: 'participant and actor declarations', status: 'supported' }, { id: 'zenuml.blocks', label: 'if / else / loop / for / while control blocks with one-line closers, rendered as sequence-style frames', status: 'supported' }, { id: 'zenuml.lifecycle', label: 'create/destroy participant lifecycle with lifeline termination', status: 'supported' }], unsupportedSyntax: [{ id: 'zenuml.advanced', label: 'sequence-style block keywords (alt/opt/par/critical/break/end) and bare return statements', status: 'unsupported' }] }; }
function partialSankey(): DiagramSupportEntry { return { diagramType: 'sankey', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'sankey.csv', label: 'three-column weighted CSV records', status: 'supported' }, { id: 'sankey.dag', label: 'acyclic weighted flows', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'sankey.invalidCsv', label: 'malformed CSV and non-three-column records', status: 'unsupported' }, { id: 'sankey.invalidValue', label: 'zero, negative, and non-finite weights', status: 'unsupported' }, { id: 'sankey.cycle', label: 'cyclic flow graphs', status: 'unsupported' }, { id: 'sankey.config', label: 'config:/YAML blocks with showValues drawing link values (unknown keys ignored with a warning)', status: 'supported' }, { id: 'sankey.advanced', label: 'custom node styling', status: 'unsupported' }] }; }
function partialQuadrant(): DiagramSupportEntry { return { diagramType: 'quadrant', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'quadrant.axes', label: 'title, axis labels, and quadrant captions', status: 'supported' }, { id: 'quadrant.points', label: 'normalized [0, 1] coordinate points', status: 'supported' }, { id: 'quadrant.point-styling', label: 'direct radius, color, stroke-color, and stroke-width point styles', status: 'supported' }, { id: 'quadrant.point-links', label: 'point-to-point connectors (A --> B) accepted; endpoints render, connector line not drawn', status: 'supported' }, { id: 'quadrant.classes', label: 'classDef definitions (color or fill) and leading or trailing :::class point references', status: 'supported' }, { id: 'quadrant.config', label: 'leading frontmatter for chartWidth and chartHeight (256–2048) and opaque quadrant text fills', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'quadrant.advanced', label: 'other front-matter options and theme variables', status: 'unsupported' }] }; }
function partialXyChart(): DiagramSupportEntry { return { diagramType: 'xychart', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'xychart.categorical-axis', label: 'categorical x-axis labels (with optional titles) and numeric y-axis ranges', status: 'supported' }, { id: 'xychart.numeric-axis', label: 'numeric x-axis ranges and auto y-axis ranges from data', status: 'supported' }, { id: 'xychart.horizontal', label: 'horizontal XY chart orientation', status: 'supported' }, { id: 'xychart.axis-titles', label: 'quoted or unquoted x/y-axis titles', status: 'supported' }, { id: 'xychart.bar-line-series', label: 'ordered bar/line series, named legends, and quoted line-point annotations', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'xychart.advanced', label: 'front-matter configuration, per-bar annotations, and theme variables', status: 'unsupported' }] }; }
function partialArchitecture(): DiagramSupportEntry { return { diagramType: 'architecture', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'architecture.service', label: 'services with an optional icon (`cloud`, `database`, `disk`, `internet`, `server` glyphs; other names show `?`), optional icon text, optional title, and `in <group>` membership', status: 'supported' }, { id: 'architecture.relationship', label: 'relationships between services and groups: `--`, `-->`, `<--`, `<-->`, an optional `-[title]` label, and `{group}` ends that attach to the enclosing group border', status: 'supported' }, { id: 'architecture.groups', label: 'group containers rendered as labeled boxes with an optional title icon, nested through `in <parent>`; an empty group is a dashed box', status: 'supported' }, { id: 'architecture.junctions', label: 'junction nodes, including `in <group>` membership', status: 'supported' }, { id: 'architecture.align', label: 'align row/column hints parsed and recorded; the delegated layout does not enforce them (non-blocking warning)', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description; the `title` directive is kept as metadata and not drawn', status: 'supported' }], unsupportedSyntax: [{ id: 'architecture.advanced', label: 'configuration, icon packs beyond the five built-in glyphs, and enforced port sides (lines attach where the layout routes them)', status: 'unsupported' }] }; }
function partialBlock(): DiagramSupportEntry { return { diagramType: 'block', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'block.grid', label: '`block` flows cells and spaces across lines and wraps at `columns N`; `block-beta` keeps one row per source line', status: 'supported' }, { id: 'block.leafShape', label: 'quoted rounded, stadium, subroutine, cylinder, circle, double circle, diamond and hexagon cells in canonical block grids', status: 'supported' }, { id: 'block.nested', label: 'named and anonymous composite blocks (`block:id["Label"][:span] ... end`), written across lines or inline on one (`block:g A B end`), that own their nested columns, rows, and spans', status: 'supported' }, { id: 'block.relationship', label: 'direct -- and --> relationships between declared blocks at any nesting depth, on their own line or after the cells they name', status: 'supported' }, { id: 'block.edgeCaption', label: 'canonical block quoted captions on --> links (legacy block-beta unchanged)', status: 'supported' }], unsupportedSyntax: [{ id: 'block.advanced', label: 'other arrows, unquoted/legacy edge labels, other shapes, classes, styles, and configuration', status: 'unsupported' }] }; }
function partialKanban(): DiagramSupportEntry { return { diagramType: 'kanban', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'kanban.columns', label: 'ordered columns with bracketed or bare labels (ASCII or non-ASCII identifiers)', status: 'supported' }, { id: 'kanban.tasks', label: 'space-indented tasks within columns', status: 'supported' }, { id: 'kanban.metadata', label: 'task `@{ }` metadata: ticket on the card label, assigned/priority as a subtitle line (unknown keys ignored with a warning)', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'kanban.advanced', label: 'YAML configuration, ticketBaseUrl, custom styles, and metadata keys beyond `ticket`', status: 'unsupported' }] }; }
function partialTreemap(): DiagramSupportEntry { return { diagramType: 'treemap', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'treemap.hierarchy', label: 'quoted category hierarchy indented by a consistent space step (depth is relative)', status: 'supported' }, { id: 'treemap.leaf-value', label: 'positive numeric leaf values', status: 'supported' }, { id: 'treemap.style', label: 'per-node :::class and classDef fill, color, stroke, and stroke-width', status: 'supported' }, { id: 'treemap.config', label: 'leading frontmatter with forest palette, constrained outer padding, and selected fixed/currency/percentage value formats', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'treemap.advanced', label: 'other YAML options and unsupported styling directives', status: 'unsupported' }] }; }
function partialRadar(): DiagramSupportEntry { return { diagramType: 'radar', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'radar.axes', label: 'three or more named axes', status: 'supported' }, { id: 'radar.curves', label: 'finite numeric curves with matching axis values', status: 'supported' }, { id: 'radar.range', label: 'title and min/max numeric range', status: 'supported' }, { id: 'radar.title-header', label: 'leading scalar title frontmatter', status: 'supported' }, { id: 'radar.legend', label: 'visible native series legend with showLegend true/false', status: 'supported' }, { id: 'radar.graticule', label: 'graticule circle or polygon ring shape with ticks count', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'radar.advanced', label: 'advanced YAML settings, classes and custom styles', status: 'unsupported' }] }; }
function partialPacket(): DiagramSupportEntry { return { diagramType: 'packet', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'packet.bit-range', label: 'single bit or ordered absolute start-end bit ranges', status: 'supported' }, { id: 'packet.sequential-width', label: 'ordered +width bit fields', status: 'supported' }, { id: 'packet.title', label: 'optional packet title in the header or body', status: 'supported' }, { id: 'packet.bit-layout', label: 'bit order, numbers, and integer bits per row (1–128) in config.packet', status: 'supported' }, { id: 'packet.start-color', label: 'one opaque theme color for each segment’s visually leading bit number', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'packet.advanced', label: 'other YAML configuration, classes, and styles', status: 'unsupported' }] }; }
function partialVenn(): DiagramSupportEntry { return { diagramType: 'venn', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'venn.set', label: 'two or more named sets with optional display labels', status: 'supported' }, { id: 'venn.union', label: 'labeled unions of declared sets', status: 'supported' }, { id: 'venn.weighted-pair', label: 'two explicit positive set sizes and an optional numeric overlap, encoded in relative area', status: 'supported' }, { id: 'venn.region-notes', label: 'indented text notes attached to their set or intersection, with a keyed legend fallback', status: 'supported' }, { id: 'venn.title', label: 'optional title', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'venn.advanced', label: 'weighted layouts for three or more sets, custom styles and configuration', status: 'unsupported' }] }; }
function partialSwimlanes(): DiagramSupportEntry { return { diagramType: 'swimlanes', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'swimlanes.basic-lanes', label: 'top-level subgraph lanes with optional labels', status: 'supported' }, { id: 'swimlanes.nodes', label: 'square-bracket lane nodes', status: 'supported' }, { id: 'swimlanes.edges', label: 'directed edges with optional pipe labels', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'swimlanes.advanced', label: 'configuration, nested lanes, classes, styles, and advanced shapes', status: 'unsupported' }] }; }
function partialTreeview(): DiagramSupportEntry { return { diagramType: 'treeview', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'treeview.indent', label: 'space-indented hierarchy beneath tree', status: 'supported' }, { id: 'treeview.directory', label: 'official treeView-beta with indentation or box drawing, filenames, descriptions and built-in highlight', status: 'supported' }, { id: 'treeview.icons', label: 'boolean treeView.showIcons and explicit built-in file/folder/none icons', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'treeview.advanced', label: 'other configuration, custom styles/shapes and external icon packs', status: 'unsupported' }] }; }
function partialIshikawa(): DiagramSupportEntry { return { diagramType: 'ishikawa', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'ishikawa.indent', label: 'indented effect, categories, and nested causes', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'ishikawa.advanced', label: 'custom styling', status: 'unsupported' }] }; }
function partialEventModeling(): DiagramSupportEntry { return { diagramType: 'event-modeling', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'event-modeling.timeframe', label: 'ordered tf/timeframe and rf/resetframe entity frames', status: 'supported' }, { id: 'event-modeling.entities', label: 'ui, processor, command, readmodel, and event entity types', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'event-modeling.advanced', label: 'data-block rendering, configuration, classes, and styles', status: 'unsupported' }] }; }
function partialRailroad(): DiagramSupportEntry {
  return { diagramType: 'railroad', status: 'partial',
    supportedSyntax: [
      { id: 'railroad.ebnf', label: 'EBNF terminals, rule references, ordered sequences and alternatives', status: 'supported' },
      { id: 'railroad.quantifier', label: 'postfix ?, + and * on single terminals, references or groups with bypass and return tracks', status: 'supported' },
      { id: 'railroad.groups', label: 'parenthesized choice, ordered composition and nested groups', status: 'supported' },
      { id: 'railroad.iso-groups', label: 'ISO square bracket optionals and brace repetitions, including mixed nesting with parenthesized EBNF', status: 'supported' },
      { id: 'railroad.title', label: 'quoted standalone title', status: 'supported' },
      { id: 'acc.accessibility', label: 'accessible name and description via accTitle and accDescr', status: 'supported' },
    ],
    unsupportedSyntax: [
      { id: 'railroad.dialect', label: 'ABNF, PEG, constructor notation and advanced EBNF operators', status: 'unsupported' },
      { id: 'railroad.configuration', label: 'diagram-specific settings and custom styling', status: 'unsupported' },
    ],
  };
}

function detectUnsupportedRailroadFeatures(source: string): UnsupportedFeature[] {
  const lines = linesWithRanges(source);
  let frontMatter = false;
  for (const line of lines) {
    const text = line.text.trim();
    if (text === '---') {
      frontMatter = !frontMatter;
      continue;
    }
    if (frontMatter) {
      if (/^config\s*:/.test(text)) return [unsupportedSyntax('railroad.configuration', line, 'Railroad configuration is not supported yet.', 'error')];
      continue;
    }
    if (/^railroad(?:-(?:ebnf|abnf|peg))?-beta$/.test(text)) {
      return text === 'railroad-ebnf-beta' ? [] : [
        unsupportedSyntax('railroad.dialect', line, 'Only Railroad EBNF is supported; ABNF, PEG and constructor notation are not supported yet.', 'error'),
      ];
    }
  }
  return [];
}

function partialWardley(): DiagramSupportEntry { return { diagramType: 'wardley', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'wardley.components', label: 'coordinate-based anchor and component declarations', status: 'supported' }, { id: 'wardley.dependencies', label: 'direct dependencies between declared components', status: 'supported' }, { id: 'wardley.flow-links', label: 'wardley-beta flow direction, dashed dependencies, and plain-text link captions', status: 'supported' }, { id: 'wardley.label-offset', label: 'wardley-beta signed component or anchor caption offsets in drawing units, independent of the authored location', status: 'supported' }, { id: 'wardley.notes', label: 'wardley-beta quoted contextual notes at authored visibility and evolution coordinates', status: 'supported' }, { id: 'wardley.title', label: 'optional map title', status: 'supported' }, { id: 'wardley.evolution', label: 'evolve Component target [Label] drawn as a dashed arrow along the evolution axis', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'wardley.advanced', label: 'pipelines, numbered annotations, strategies, decorators, custom stages, configuration, classes, and styles', status: 'unsupported' }] }; }
function partialCynefin(): DiagramSupportEntry { return { diagramType: 'cynefin', status: 'partial', supportedSyntax: [{ ...HTML_LABEL_LINE_BREAKS }, { id: 'cynefin.domains', label: 'the five fixed domains with quoted items', status: 'supported' }, { id: 'cynefin.transitions', label: 'directed transitions with optional quoted labels', status: 'supported' }, { id: 'cynefin.title', label: 'optional framework title', status: 'supported' }, { id: 'acc.accessibility', label: 'accTitle and accDescr directives surfaced as the SVG accessible name and description', status: 'supported' }], unsupportedSyntax: [{ id: 'cynefin.advanced', label: 'custom appearance, classes, and styles', status: 'unsupported' }] }; }

function detectUnsupportedSwimlaneFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  for (const line of linesWithRanges(source)) {
    if (/^\s*(?:%%\{init|classDef|class|style|linkStyle|click|---|config:)\b/i.test(line.text) || /@\{\s*shape\s*:|:::/i.test(line.text)) {
      features.push(unsupportedSyntax('swimlanes.advanced', line, 'Swimlane configuration, styles, classes, nested lanes, and advanced shapes are not supported yet.', 'error'));
    }
  }
  return features;
}

function detectUnsupportedWardleyFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  const beta = /^\s*wardley-beta\s*$/m.test(source);
  for (const line of linesWithRanges(source)) {
    // Note text is quoted and strictly parsed, not interpreted as diagram directives.
    if (beta && /^\s*note(?:\s|$)/.test(line.text)) continue;
    // `evolve Component 0.85 [Label]` is supported (dashed arrow along the
    // evolution axis); pipelines, annotations, strategies, and styling stay
    // unsupported.
    if (/^\s*(?:pipeline|note|annotation|strategy|classDef|class|style|---|config:)\b/i.test(line.text) || /@\{|:::/i.test(line.text)) {
      features.push(unsupportedSyntax('wardley.advanced', line, 'Wardley pipelines, annotations, strategies, styles, and configuration are not supported yet.', 'error'));
    }
  }
  return features;
}

function detectUnsupportedCynefinFeatures(source: string): UnsupportedFeature[] {
  const features: UnsupportedFeature[] = [];
  let configurationBlock = false;
  for (const line of linesWithRanges(source)) {
    if (/^\s*---(?:\s|$)/.test(line.text)) configurationBlock = true;
    if (configurationBlock || /^\s*(?:config:|classDef\b|class\b|style\b)/i.test(line.text) || /(?:@\{|:::)/i.test(line.text)) {
      features.push(unsupportedSyntax('cynefin.advanced', line, 'Cynefin configuration, classes, styles, and custom appearance are not supported yet.', 'error'));
    }
  }
  return features;
}

/**
 * Every diagram family passes its labels through the same parser sanitizer:
 * `<br>` variants become real line breaks, other markup is stripped to plain
 * text, and labels are never rendered as trusted HTML. Advertised once as a
 * shared capability on every implemented entry so the matrix states the
 * cross-family contract instead of only the flowchart-specific alias
 * (`flowchart.htmlLabel`) that predates it.
 */
function cloneEntry(entry: DiagramSupportEntry): DiagramSupportEntry {
  return {
    diagramType: entry.diagramType,
    status: entry.status,
    supportedSyntax: entry.supportedSyntax.map(item => ({ ...item })),
    unsupportedSyntax: entry.unsupportedSyntax.map(item => ({ ...item })),
  };
}

interface SourceLine {
  text: string;
  startOffset: number;
  endOffset: number;
  lineNumber: number;
}

function unsupportedDiagramFeature(source: string, diagramType: DetectedDiagramType): UnsupportedFeature {
  return {
    id: `diagram.${diagramType}` as UnsupportedFeatureId,
    range: firstLineRange(source),
    severity: 'error',
    message: unsupportedDiagramMessage(diagramType),
  };
}

function unsupportedDiagramMessage(diagramType: DetectedDiagramType): string {
  return diagramType === 'unknown'
    ? 'Unknown diagram type is not supported yet.'
    : `${diagramType} diagrams are not supported yet.`;
}

function unsupportedSyntax(
  id: UnsupportedFeatureId,
  line: SourceLine,
  message: string,
  severity: UnsupportedFeature['severity'] = 'warning',
): UnsupportedFeature {
  return {
    id,
    range: lineContentRange(line),
    severity,
    message,
  };
}

function firstLineRange(source: string): SupportSourceRange | null {
  const first = linesWithRanges(source)[0];
  return first ? lineContentRange(first) : null;
}

function lineContentRange(line: SourceLine): SupportSourceRange {
  const leadingWhitespace = line.text.length - line.text.trimStart().length;
  const trailingWhitespace = line.text.length - line.text.trimEnd().length;
  const startColumn = leadingWhitespace + 1;
  const endColumn = line.text.length - trailingWhitespace + 1;
  const startOffset = line.startOffset + leadingWhitespace;
  const endOffset = line.endOffset - trailingWhitespace;

  return {
    startOffset,
    endOffset,
    startLine: line.lineNumber,
    startColumn,
    endLine: line.lineNumber,
    endColumn,
  };
}

function linesWithRanges(source: string): SourceLine[] {
  const lines: SourceLine[] = [];
  const pattern = /.*(?:\r\n|\n|\r|$)/g;
  let match: RegExpExecArray | null;
  let lineNumber = 1;

  while ((match = pattern.exec(source)) !== null) {
    const raw = match[0];
    if (raw === '') break;
    const text = raw.replace(/\r?\n|\r$/, '');
    lines.push({
      text,
      startOffset: match.index,
      endOffset: match.index + text.length,
      lineNumber,
    });
    lineNumber += 1;
    if (pattern.lastIndex >= source.length) break;
  }

  if (source === '') {
    lines.push({ text: '', startOffset: 0, endOffset: 0, lineNumber: 1 });
  }

  return lines;
}
