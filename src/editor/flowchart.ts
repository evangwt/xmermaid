import { getWasm, initWasm } from '../wasm';
import { detectDiagramType } from '../diagram-catalog';
import {
  detectUnsupportedFeatures as defaultDetectUnsupportedFeatures,
  topLevelFlowchartClassStyleRange,
  type UnsupportedFeature,
} from '../support';
import type { SourceRange } from '../types/diagnostics';
import type { DiagramAst, EdgeMarker, EdgeStyle, FlowchartAst, NodeShape, Subgraph } from '../types/ast';

export type FlowchartGraphDirection = 'TD' | 'TB' | 'BT' | 'LR' | 'RL';

export interface FlowchartGraphNode {
  id: string;
  label: string;
  shape: NodeShape;
}

export interface FlowchartGraphEdge {
  id: string;
  from: string;
  to: string;
  label?: string;
  style: EdgeStyle;
  min_length: number;
  start_marker?: EdgeMarker;
  /** null denotes a plain dotted/thick shaft; omitted keeps the legacy arrow default. */
  end_marker?: EdgeMarker | null;
  /** Authored group path by sibling index; [] represents the document root. */
  scope?: number[];
}

export interface FlowchartGraphModel {
  direction: FlowchartGraphDirection;
  nodes: FlowchartGraphNode[];
  edges: FlowchartGraphEdge[];
  subgraphs: Subgraph[];
}

export type VisualSourceCapability = 'editable' | 'read-only' | 'unsupported';

export interface VisualEditDiagnostic {
  code:
    | 'visual_unsupported_syntax'
    | 'visual_roundtrip_failed'
    | 'visual_parse_failed'
    | 'visual_render_failed';
  message: string;
  severity: 'warning' | 'error';
  range: SourceRange | null;
}

export interface VisualSourceAnalysis {
  capability: VisualSourceCapability;
  model: FlowchartGraphModel | null;
  diagnostics: VisualEditDiagnostic[];
}

export interface VisualEditApplyResult {
  status: 'applied' | 'blocked';
  source: string;
  model: FlowchartGraphModel | null;
  diagnostics: VisualEditDiagnostic[];
}

export type FlowchartDslParser = (source: string) => string | Promise<string>;
export type FlowchartDslRenderer = (source: string) => unknown | Promise<unknown>;
export type VisualUnsupportedFeatureDetector = (source: string) => UnsupportedFeature[];

export interface VisualFlowchartParseOptions {
  parseDsl?: FlowchartDslParser;
  renderDsl?: FlowchartDslRenderer;
  detectUnsupportedFeatures?: VisualUnsupportedFeatureDetector;
}

export type VisualEdit =
  | { type: 'rename-node'; nodeId: string; label: string }
  | { type: 'add-node'; nodeId: string; label: string }
  | { type: 'remove-node'; nodeId: string }
  | { type: 'add-edge'; from: string; to: string; label?: string }
  | { type: 'remove-edge'; edgeId: string }
  | { type: 'set-direction'; direction: FlowchartGraphModel['direction'] };

const HEADER_PATTERN = /^\s*(?:graph|flowchart)\s+(TD|TB|BT|LR|RL)\b/i;
const EDGE_PATTERN = /^\s*([A-Za-z0-9_-]+)(?:\[([^\]]*)\])?\s*--(?:\|([^|]*)\|)?[>-](?:\|([^|]*)\|)?\s*([A-Za-z0-9_-]+)(?:\[([^\]]*)\])?\s*$/;
const NODE_PATTERN = /^\s*([A-Za-z0-9_-]+)(?:\[([^\]]*)\])?\s*$/;

export function parseFlowchartToGraph(source: string): FlowchartGraphModel {
  const lines = source.split(/\r?\n/);
  const header = lines.find(line => HEADER_PATTERN.test(line));
  const direction = (header?.match(HEADER_PATTERN)?.[1]?.toUpperCase() ?? 'TD') as FlowchartGraphDirection;
  const nodes = new Map<string, FlowchartGraphNode>();
  const edges: FlowchartGraphEdge[] = [];

  for (const line of lines) {
    if (!line.trim() || HEADER_PATTERN.test(line)) continue;

    const edgeMatch = line.match(EDGE_PATTERN);
    if (edgeMatch) {
      const [, from, fromLabel, labelBeforeArrow, labelAfterArrow, to, toLabel] = edgeMatch;
      const label = labelBeforeArrow ?? labelAfterArrow;
      upsertNode(nodes, from, fromLabel);
      upsertNode(nodes, to, toLabel);
      edges.push({
        id: edgeId(from, to, edges.length),
        from,
        to,
        ...(label ? { label } : {}),
        style: 'arrow',
        min_length: 1,
      });
      continue;
    }

    const nodeMatch = line.match(NODE_PATTERN);
    if (nodeMatch) {
      upsertNode(nodes, nodeMatch[1], nodeMatch[2]);
    }
  }

  return {
    direction,
    nodes: Array.from(nodes.values()),
    edges,
    subgraphs: [],
  };
}

export function flowchartAstToGraph(ast: FlowchartAst): FlowchartGraphModel {
  const scopes = new Map<number, number[]>();
  const scoped = visitGroupWrites(ast.subgraphs, [], (group, path) => {
    for (const index of group.write_scope?.direct ?? []) scopes.set(index, path);
  });
  return {
    direction: ast.direction as FlowchartGraphDirection,
    nodes: ast.nodes.map(node => ({
      id: node.id,
      label: node.label ?? node.id,
      shape: node.shape,
    })),
    edges: ast.edges.map((edge, index) => ({
      id: edgeId(edge.from, edge.to, index),
      from: edge.from,
      to: edge.to,
      ...(edge.label ? { label: edge.label } : {}),
      style: edge.style,
      min_length: edge.min_length,
      ...(edge.start_marker ? { start_marker: edge.start_marker } : {}),
      ...(edge.end_marker || edge.style === 'dotted' || edge.style === 'thick'
        ? { end_marker: edge.end_marker ?? null } : {}),
      ...(scoped ? { scope: scopes.get(index) ?? [] } : {}),
    })),
    subgraphs: cloneSubgraphs(ast.subgraphs),
  };
}

export async function analyzeFlowchartForVisualEdit(
  source: string,
  options: VisualFlowchartParseOptions = {},
): Promise<VisualSourceAnalysis> {
  const unsupportedDiagnostics = visualUnsupportedDiagnostics(source, options);
  if (unsupportedDiagnostics.length > 0) {
    return {
      capability: 'read-only',
      model: null,
      diagnostics: unsupportedDiagnostics,
    };
  }

  try {
    const ast = await parseDiagramAst(source, options);
    if (ast.type !== 'flowchart') {
      return {
        capability: 'unsupported',
        model: null,
        diagnostics: [visualDiagnostic(
          'visual_unsupported_syntax',
          `Visual editing only supports flowchart sources, received ${ast.type}.`,
        )],
      };
    }
    if (flowchartHasClassStyles(ast)) {
      return {
        capability: 'read-only',
        model: null,
        diagnostics: [visualClassStyleDiagnostic(source)],
      };
    }

    return {
      capability: 'editable',
      model: flowchartAstToGraph(ast),
      diagnostics: [],
    };
  } catch (error) {
    return {
      capability: 'read-only',
      model: null,
      diagnostics: [visualDiagnostic('visual_parse_failed', errorMessage(error))],
    };
  }
}

export async function validateVisualEditResult(
  nextSource: string,
  options: VisualFlowchartParseOptions = {},
  expectedModel?: FlowchartGraphModel,
): Promise<VisualEditApplyResult> {
  const unsupportedDiagnostics = visualUnsupportedDiagnostics(nextSource, options);
  if (unsupportedDiagnostics.length > 0) {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: unsupportedDiagnostics,
    };
  }

  let ast: DiagramAst;
  try {
    ast = await parseDiagramAst(nextSource, options);
  } catch (error) {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: [visualDiagnostic('visual_roundtrip_failed', errorMessage(error))],
    };
  }

  if (ast.type !== 'flowchart') {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: [visualDiagnostic(
        'visual_unsupported_syntax',
        `Visual edit produced a non-flowchart source: ${ast.type}.`,
      )],
    };
  }
  if (flowchartHasClassStyles(ast)) {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: [visualClassStyleDiagnostic(nextSource)],
    };
  }

  const model = flowchartAstToGraph(ast);
  if (expectedModel && !flowchartModelsEqual(model, expectedModel)) {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: [visualDiagnostic(
        'visual_roundtrip_failed',
        'Visual edit roundtrip changed parsed diagram semantics; source was not applied.',
      )],
    };
  }

  try {
    await renderDiagramLayout(nextSource, options);
  } catch (error) {
    return {
      status: 'blocked',
      source: nextSource,
      model: null,
      diagnostics: [visualDiagnostic('visual_render_failed', errorMessage(error))],
    };
  }

  return {
    status: 'applied',
    source: nextSource,
    model,
    diagnostics: [],
  };
}

export function applyVisualEdit(model: FlowchartGraphModel, edit: VisualEdit): FlowchartGraphModel {
  switch (edit.type) {
    case 'rename-node':
      return {
        ...model,
        nodes: model.nodes.map(node => node.id === edit.nodeId ? { ...node, label: edit.label } : node),
      };
    case 'add-node':
      if (model.nodes.some(node => node.id === edit.nodeId)) return cloneModel(model);
      return {
        ...model,
        nodes: [...model.nodes, { id: edit.nodeId, label: edit.label, shape: 'rect' }],
      };
    case 'remove-node':
      return {
        ...model,
        nodes: model.nodes.filter(node => node.id !== edit.nodeId),
        edges: model.edges.filter(edge => edge.from !== edit.nodeId && edge.to !== edit.nodeId),
        subgraphs: removeNodeFromSubgraphs(model.subgraphs, edit.nodeId),
      };
    case 'add-edge':
      return {
        ...model,
        edges: [...model.edges, {
          id: edgeId(edit.from, edit.to, model.edges.length),
          from: edit.from,
          to: edit.to,
          ...(edit.label ? { label: edit.label } : {}),
          style: 'arrow',
          min_length: 1,
          ...(model.subgraphs.some(group => group.write_scope) ? { scope: [] } : {}),
        }],
      };
    case 'remove-edge':
      return {
        ...model,
        edges: model.edges.filter(edge => edge.id !== edit.edgeId),
      };
    case 'set-direction':
      return {
        ...model,
        direction: edit.direction,
      };
  }
}

export function serializeFlowchart(model: FlowchartGraphModel): string {
  const declared = new Set<string>();
  const connected = new Set<string>();
  const lines = [`flowchart ${model.direction}`];
  const routes = resolveWriteScopes(model);

  const write = (scope: number[], children: Subgraph[], indent: string, current?: Subgraph) => {
    // Keep the authored member order. Where the local edges already state
    // its final portion, don't repeat those declarations unnecessarily.
    const members = current?.nodes ?? [];
    const owned = routes.filter(route => sameScope(scope, route.scope));
    const recalled = [...new Set(owned.flatMap(({ edge }) => [edge.from, edge.to]))];
    const prefix = members.length - recalled.length;
    const explicitMembers = prefix >= 0 && recalled.every((id, index) => id === members[prefix + index])
      ? members.slice(0, prefix) : members;
    for (const id of explicitMembers) {
      lines.push(`${indent}${formatNodeRef(model, id, declared)}`);
    }
    const events: Array<{ order: number; edge?: FlowchartGraphEdge; child?: Subgraph; scope?: number[] }> = [];
    for (const [order, route] of routes.entries()) {
      if (sameScope(scope, route.scope)) events.push({ order, edge: route.edge });
    }
    for (const [index, child] of children.entries()) {
      const path = [...scope, index];
      const first = routes.findIndex(r => scopeContains(path, r.scope));
      const order = first < 0 ? child.write_scope?.start ?? routes.length : first;
      events.push({ order, child, scope: path });
    }
    // At equal edge ordinals, empty groups open before the next edge.
    events.sort((a, b) => a.order - b.order || Number(!!b.child) - Number(!!a.child));
    for (const event of events) {
      if (event.child) {
        lines.push(`${indent}${formatGroupHeader(event.child)}`);
        const local = event.child.direction;
        if (local && /^(TD|TB|BT|LR|RL)$/.test(local)) lines.push(indent + '  direction ' + local);
        write(event.scope!, event.child.subgraphs, indent + '  ', event.child);
        lines.push(`${indent}end`);
      } else if (event.edge) {
        connected.add(event.edge.from);
        connected.add(event.edge.to);
        lines.push(`${indent}${formatEdge(model, event.edge, declared)}`);
      }
    }
  };

  write([], model.subgraphs, '  ');
  const subgraphNodes = nodesInSubgraphs(model.subgraphs);
  for (const node of model.nodes) {
    if (!connected.has(node.id) && !subgraphNodes.has(node.id)) {
      lines.push(`  ${formatNodeRef(model, node.id, declared)}`);
    }
  }
  return lines.join('\n');
}

function formatGroupHeader(group: Subgraph): string {
  if (group.id && group.id === group.title) return `subgraph ${group.id}`;
  const title = group.title.replace(/[\[\]&#<>"\u0060\\\r\n]/gu, char =>
    char === '\n' ? '<br/>' : char === '\r' ? '' : `&#${char.codePointAt(0)};`);
  return `subgraph ${group.id ?? ''}[${title}]`;
}

function visitGroupWrites(groups: Subgraph[], scope: number[], visit: (group: Subgraph, path: number[]) => void): boolean {
  let found = false;
  for (const [index, group] of groups.entries()) {
    const path = [...scope, index];
    visit(group, path);
    const nested = visitGroupWrites(group.subgraphs, path, visit);
    found = found || !!group.write_scope || nested;
  }
  return found;
}

function scopeContains(parent: number[], child: number[]): boolean {
  return parent.length <= child.length && parent.every((part, index) => part === child[index]);
}

function sameScope(a: number[], b: number[]): boolean {
  return a.length === b.length && scopeContains(a, b);
}

function resolveWriteScopes(model: FlowchartGraphModel) {
  const groups: Array<{ scope: number[]; members: Set<string> }> = [];
  visitGroupWrites(model.subgraphs, [], (group, scope) => {
    groups.push({ scope, members: nodesInSubgraphs([group]) });
  });
  groups.sort((a, b) => b.scope.length - a.scope.length);
  return model.edges.map(edge => ({
    edge,
    scope: edge.scope ?? groups.find(group => group.members.has(edge.from) && group.members.has(edge.to))?.scope ?? [],
  }));
}

function upsertNode(nodes: Map<string, FlowchartGraphNode>, id: string, label?: string): void {
  const existing = nodes.get(id);
  if (existing) {
    if (label) existing.label = label;
    return;
  }
  nodes.set(id, { id, label: label ?? id, shape: 'rect' });
}

function formatNodeRef(model: FlowchartGraphModel, nodeId: string, declared: Set<string>): string {
  const node = model.nodes.find(item => item.id === nodeId);
  if (!node || declared.has(nodeId) || (node.label === node.id && node.shape === 'rect')) return nodeId;
  declared.add(nodeId);
  return formatNodeDeclaration(node);
}

function formatNodeDeclaration(node: FlowchartGraphNode): string {
  const label = escapeNodeLabel(node.label);
  if (node.shape === 'rect' && node.label === node.id) return node.id;

  switch (node.shape) {
    case 'rounded':
      return `${node.id}(${label})`;
    case 'circle':
      return `${node.id}((${label}))`;
    case 'double_circle':
      return `${node.id}(((${label})))`;
    case 'diamond':
      return `${node.id}{${label}}`;
    case 'hexagon':
      return `${node.id}{{${label}}}`;
    case 'stadium':
      return `${node.id}([${label}])`;
    case 'subroutine':
      return `${node.id}[[${label}]]`;
    case 'parallelogram':
      return `${node.id}[/${label}/]`;
    case 'trapezoid':
      return `${node.id}[\\${label}\\]`;
    case 'parallelogram_left':
    case 'trapezoid_top':
    case 'left_notched_rectangle':
    case 'data_store':
    case 'text_block':
    case 'card':
    case 'lined_process':
    case 'divided_process':
    case 'window_pane':
    case 'tagged_process':
    case 'document':
    case 'lined_document':
    case 'stacked_document':
    case 'tagged_document':
    case 'flipped_triangle':
    case 'sloped_rectangle':
    case 'stacked_process':
    case 'paper_tape':
    case 'small_start':
    case 'framed_stop':
    case 'filled_junction':
    case 'crossed_summary':
    case 'flow_fork_join':
    case 'delay_cap':
    case 'direct_storage':
    case 'lined_disk':
    case 'curved_display':
    case 'collate_hourglass':
    case 'brace_left':
    case 'brace_right':
    case 'brace_pair':
    case 'lightning_bolt':
    case 'extract_triangle':
    case 'loop_limit':
    case 'stored_data': {
      const name = {
        parallelogram_left: 'lean-l',
        trapezoid_top: 'trap-t',
        left_notched_rectangle: 'odd',
        data_store: 'datastore',
        text_block: 'text',
        card: 'notch-rect',
        lined_process: 'lin-rect',
        divided_process: 'div-rect',
        window_pane: 'win-pane',
        tagged_process: 'tag-rect',
        document: 'doc',
        lined_document: 'lin-doc',
        stacked_document: 'docs',
        tagged_document: 'tag-doc',
        flipped_triangle: 'flip-tri',
        sloped_rectangle: 'sl-rect',
        stacked_process: 'st-rect',
        paper_tape: 'flag',
        small_start: 'sm-circ',
        framed_stop: 'fr-circ',
        filled_junction: 'f-circ',
        crossed_summary: 'cross-circ',
        flow_fork_join: 'fork',
        delay_cap: 'delay',
        direct_storage: 'h-cyl',
        lined_disk: 'lin-cyl',
        curved_display: 'curv-trap',
        collate_hourglass: 'hourglass',
        brace_left: 'brace',
        brace_right: 'brace-r',
        brace_pair: 'braces',
        lightning_bolt: 'bolt',
        extract_triangle: 'tri',
        loop_limit: 'notch-pent',
        stored_data: 'bow-rect',
      }[node.shape];
      const encoded = node.label.replace(/[&#"{} ,\\\r\n]/gu, char => {
        if (char === ' ') return ' ';
        if (char === '\n') return '<br/>';
        if (char === '\r') return '';
        return `&#${char.codePointAt(0)};`;
      });
      return `${node.id}@{ shape: ${name}, label: "${encoded}" }`;
    }
    case 'asymmetric':
      return `${node.id}>${label}]`;
    case 'cylinder':
      return `${node.id}[(${label})]`;
    case 'rect':
    default:
      return `${node.id}[${label.replace(/\]/g, '\\]')}]`;
  }
}

function formatEdge(model: FlowchartGraphModel, edge: FlowchartGraphEdge, declared: Set<string>): string {
  return `${formatNodeRef(model, edge.from, declared)} ${formatEdgeOperator(edge)} ${formatNodeRef(model, edge.to, declared)}`;
}

function formatEdgeOperator(edge: FlowchartGraphEdge): string {
  const operator = edgeOperator(edge);
  if (!edge.label) return operator;
  return `${operator}|${edge.label.replace(/\|/g, '\\|')}|`;
}

function endMarker(edge: FlowchartGraphEdge): EdgeMarker | null {
  if (edge.end_marker !== undefined) return edge.end_marker;
  return edge.style === 'dotted' || edge.style === 'thick' ? 'arrow' : null;
}

function circleOrCross(marker?: EdgeMarker | null): string {
  return marker === 'circle' ? 'o' : marker === 'cross' ? 'x' : '';
}

function edgeOperator(edge: FlowchartGraphEdge): string {
  const { style, min_length: min, start_marker: start } = edge;
  const end = endMarker(edge);
  // Bound caller-provided models. A different length still fails the roundtrip gate.
  const length = Number.isSafeInteger(min) && min >= 1 && min <= 4096 ? min : 1;
  const prefix = start === 'arrow' ? '<' : circleOrCross(start);
  const shaft = style === 'invisible' ? '~~~'
    : style === 'dotted' ? '-.' + '-'.repeat(length)
    : (style === 'thick' ? '=' : '-').repeat(length + 1);
  const arrow = style === 'arrow' || (end === 'arrow' && (style === 'thick' || style === 'dotted')) ? '>' : '';
  const tail = circleOrCross(end);
  // Only solid/thick, non-arrow endings can absorb o/x into the shaft token.
  const separate = arrow || style === 'dotted' || style === 'invisible';
  return prefix + shaft + arrow + (tail && separate ? ' ' : '') + tail;
}

function nodesInSubgraphs(subgraphs: Subgraph[]): Set<string> {
  const nodes = new Set<string>();
  for (const subgraph of subgraphs) {
    for (const node of subgraph.nodes) {
      nodes.add(node);
    }
    for (const nested of nodesInSubgraphs(subgraph.subgraphs)) {
      nodes.add(nested);
    }
  }
  return nodes;
}

function escapeNodeLabel(label: string): string {
  return label.replace(/\\/g, '\\\\');
}

function edgeId(from: string, to: string, index: number): string {
  return `${from}-${to}-${index + 1}`;
}

function cloneModel(model: FlowchartGraphModel): FlowchartGraphModel {
  return {
    direction: model.direction,
    nodes: model.nodes.map(node => ({ ...node })),
    edges: model.edges.map(edge => ({ ...edge })),
    subgraphs: cloneSubgraphs(model.subgraphs),
  };
}

function cloneSubgraphs(subgraphs: Subgraph[]): Subgraph[] {
  return subgraphs.map(subgraph => ({
    title: subgraph.title,
    ...(subgraph.id ? { id: subgraph.id } : {}),
    ...(subgraph.direction ? { direction: subgraph.direction } : {}),
    ...(subgraph.write_scope ? { write_scope: {
      start: subgraph.write_scope.start, direct: [...subgraph.write_scope.direct],
    } } : {}),
    nodes: [...subgraph.nodes],
    subgraphs: cloneSubgraphs(subgraph.subgraphs),
  }));
}

function removeNodeFromSubgraphs(subgraphs: Subgraph[], nodeId: string): Subgraph[] {
  return subgraphs.map(subgraph => ({
    ...subgraph,
    nodes: subgraph.nodes.filter(node => node !== nodeId),
    subgraphs: removeNodeFromSubgraphs(subgraph.subgraphs, nodeId),
  }));
}

function flowchartModelsEqual(actual: FlowchartGraphModel, expected: FlowchartGraphModel): boolean {
  return JSON.stringify(normalizeModel(actual)) === JSON.stringify(normalizeModel(expected));
}

function normalizeModel(model: FlowchartGraphModel): FlowchartGraphModel {
  return {
    direction: model.direction,
    nodes: model.nodes
      .map(node => ({ id: node.id, label: node.label, shape: node.shape }))
      .sort((left, right) => left.id.localeCompare(right.id)),
    edges: model.edges.map(edge => ({
      id: '',
      from: edge.from,
      to: edge.to,
      ...(edge.label ? { label: edge.label } : {}),
      style: edge.style,
      min_length: edge.min_length,
      start_marker: edge.start_marker,
      end_marker: endMarker(edge),
      scope: edge.scope ?? [],
    })),
    subgraphs: normalizeSubgraphs(model.subgraphs),
  };
}

function normalizeSubgraphs(subgraphs: Subgraph[]): Subgraph[] {
  return subgraphs.map(subgraph => ({
    title: subgraph.title,
    ...(subgraph.id ? { id: subgraph.id } : {}),
    ...(subgraph.direction ? { direction: subgraph.direction } : {}),
    nodes: [...subgraph.nodes],
    subgraphs: normalizeSubgraphs(subgraph.subgraphs),
  }));
}

async function parseDiagramAst(
  source: string,
  options: VisualFlowchartParseOptions,
): Promise<DiagramAst> {
  const parseDsl = options.parseDsl ?? defaultParseDsl;
  const astJson = await parseDsl(source);
  return JSON.parse(astJson) as DiagramAst;
}

async function defaultParseDsl(source: string): Promise<string> {
  await initWasm();
  return getWasm().parse_dsl(source);
}

async function renderDiagramLayout(
  source: string,
  options: VisualFlowchartParseOptions,
): Promise<void> {
  const renderDsl = options.renderDsl ?? defaultRenderDsl;
  await renderDsl(source);
}

async function defaultRenderDsl(source: string): Promise<void> {
  await initWasm();
  getWasm().render_with_config(source, null);
}

function visualDiagnostic(code: VisualEditDiagnostic['code'], message: string): VisualEditDiagnostic {
  return {
    code,
    message,
    severity: 'error',
    range: null,
  };
}

function visualUnsupportedDiagnostics(
  source: string,
  options: VisualFlowchartParseOptions,
): VisualEditDiagnostic[] {
  const detectUnsupportedFeatures = options.detectUnsupportedFeatures ?? defaultDetectUnsupportedFeatures;
  const unsupportedFeatures = detectUnsupportedFeatures(source);
  const diagnostics: VisualEditDiagnostic[] = unsupportedFeatures.map(feature => ({
    code: 'visual_unsupported_syntax',
    message: feature.message,
    severity: feature.severity,
    range: feature.range,
  }));
  const hasSpecificClassError = unsupportedFeatures.some(feature => (
    (feature.id === 'flowchart.class' || feature.id === 'flowchart.classDef')
    && feature.severity === 'error'
  ));
  if (
    !hasSpecificClassError
    && detectDiagramType(source) === 'flowchart'
    && containsFlowchartClassStyles(source)
  ) {
    diagnostics.push(visualClassStyleDiagnostic(source));
  }
  return diagnostics;
}

function containsFlowchartClassStyles(source: string): boolean {
  return topLevelFlowchartClassStyleRange(source) !== null;
}

function flowchartHasClassStyles(ast: FlowchartAst): boolean {
  return ast.nodes.some(node => node.classes.length > 0 || node.styles.length > 0 || node.style !== undefined);
}

function visualClassStyleDiagnostic(source: string): VisualEditDiagnostic {
  const startOffset = topLevelFlowchartClassStyleRange(source);
  if (startOffset === null) return visualDiagnostic('visual_unsupported_syntax', 'Visual editing is read-only for flowcharts with classDef or class statements because source roundtrips do not preserve class styling.');
  const keyword = source.startsWith('classDef', startOffset) ? 'classDef' : 'class';
  const prefix = source.slice(0, startOffset);
  const startLine = prefix.split(/\r\n|\r|\n/).length;
  const startColumn = prefix.length - Math.max(prefix.lastIndexOf('\n'), prefix.lastIndexOf('\r'));
  return {
    code: 'visual_unsupported_syntax',
    message: 'Visual editing is read-only for flowcharts with classDef or class statements because source roundtrips do not preserve class styling.',
    severity: 'error',
    range: { startOffset, endOffset: startOffset + keyword.length, startLine, startColumn, endLine: startLine, endColumn: startColumn + keyword.length },
  };
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
