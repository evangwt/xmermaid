export type FlowDirection = 'TD' | 'TB' | 'BT' | 'LR' | 'RL';

export type NodeShape =
  | 'rect'
  | 'rounded'
  | 'circle'
  | 'double_circle'
  | 'diamond'
  | 'hexagon'
  | 'stadium'
  | 'subroutine'
  | 'parallelogram'
  | 'parallelogram_left'
  | 'trapezoid'
  | 'trapezoid_top'
  | 'asymmetric'
  | 'left_notched_rectangle'
  | 'data_store'
  | 'text_block'
  | 'card'
  | 'lined_process'
  | 'divided_process'
  | 'window_pane'
  | 'tagged_process'
  | 'document'
  | 'lined_document'
  | 'stacked_document'
  | 'tagged_document'
  | 'flipped_triangle'
  | 'sloped_rectangle'
  | 'stacked_process'
  | 'paper_tape'
  | 'small_start'
  | 'framed_stop'
  | 'filled_junction'
  | 'crossed_summary'
  | 'flow_fork_join'
  | 'delay_cap'
  | 'direct_storage'
  | 'lined_disk'
  | 'curved_display'
  | 'collate_hourglass'
  | 'brace_left'
  | 'brace_right'
  | 'brace_pair'
  | 'lightning_bolt'
  | 'extract_triangle'
  | 'loop_limit'
  | 'stored_data'
  | 'cylinder';

export type EdgeStyle = 'arrow' | 'line' | 'dotted' | 'thick' | 'invisible';

export type EdgeMarker = 'arrow' | 'triangle' | 'circle' | 'cross' | 'diamond';

export interface FlowchartNode {
  id: string;
  label: string | null;
  shape: NodeShape;
  classes: string[];
  styles: string[];
  style?: NodeStyle;
}

export interface NodeStyle {
  fill?: string;
  stroke?: string;
  color?: string;
  stroke_width?: string;
  stroke_dasharray?: string;
  font_weight?: 'normal' | 'bold';
}

export interface FlowchartEdge {
  from: string;
  to: string;
  style: EdgeStyle;
  label: string | null;
  min_length: number;
  start_marker?: EdgeMarker;
  end_marker?: EdgeMarker;
}

export interface Subgraph {
  title: string;
  id?: string;
  direction?: FlowDirection;
  nodes: string[];
  subgraphs: Subgraph[];
  /** Original edge ordinal at group open and edges authored directly in it. */
  write_scope?: { start: number; direct: number[] };
}

export interface FlowchartAst {
  type: 'flowchart';
  direction: FlowDirection;
  nodes: FlowchartNode[];
  edges: FlowchartEdge[];
  subgraphs: Subgraph[];
}

export interface SequenceAst {
  type: 'sequence';
  participants: SequenceParticipant[];
  messages: SequenceMessage[];
  events: SequenceEvent[];
  boxes?: SequenceBox[];
}

export type SequenceParticipantKind = 'participant' | 'actor';

export interface SequenceParticipant {
  id: string;
  label: string;
  kind: SequenceParticipantKind;
}

export interface SequenceMessage {
  from: string;
  to: string;
  label: string;
  line_style?: SequenceMessageLineStyle;
  end_marker?: SequenceMessageEnd;
  activate_target?: boolean;
  deactivate_source?: boolean;
  bidirectional?: boolean;
}

export interface SequenceBox {
  label?: string;
  color?: string;
  participants: string[];
}

export type SequenceMessageLineStyle = 'solid' | 'dashed';
export type SequenceMessageEnd = 'arrow' | 'cross' | 'open';
export type SequenceNotePlacement = 'left_of' | 'right_of' | 'over';
export type SequenceBlockKind = 'rect' | 'loop' | 'alt' | 'opt' | 'par' | 'critical' | 'break';
export type SequenceBlockDividerKind = 'else' | 'and' | 'option';
export type SequenceEvent =
  | { kind: 'autonumber'; start?: number; increment?: number }
  | { kind: 'create'; participant: string }
  | { kind: 'destroy'; participant: string }
  | { kind: 'message'; message_index: number }
  | { kind: 'activation'; participant: string; active: boolean }
  | { kind: 'note'; placement: SequenceNotePlacement; participants: string[]; text: string }
  | { kind: 'block_start'; block: SequenceBlockKind; label: string; color?: string }
  | { kind: 'block_divider'; divider: SequenceBlockDividerKind; label: string }
  | { kind: 'block_end' };

export interface ClassAst {
  type: 'class';
  classes: ClassDefinition[];
  relations: ClassRelation[];
  namespaces?: ClassNamespace[];
  styles?: ClassStyleAssignment[];
}

export interface ClassNamespace {
  id: string;
  classes: string[];
}

export interface ClassStyleAssignment {
  class: string;
  style: NodeStyle;
}

export interface ClassDefinition {
  id: string;
  label: string;
  members?: string[];
  annotation?: string;
  namespace?: string;
}

export type ClassRelationKind =
  | 'inheritance'
  | 'composition'
  | 'aggregation'
  | 'association'
  | 'link'
  | 'dependency'
  | 'realization';

export interface ClassRelation {
  from: string;
  to: string;
  kind: ClassRelationKind;
  label?: string;
  from_cardinality?: string;
  to_cardinality?: string;
}

export type StatePseudostate = 'start' | 'end' | 'choice' | 'fork' | 'join';

export interface StateNode {
  id: string;
  label?: string;
  pseudostate?: StatePseudostate;
  composite?: boolean;
  parent?: string;
}

export type StateNotePlacement = 'left' | 'right';

export interface StateNote {
  target: string;
  placement: StateNotePlacement;
  text: string;
}

export interface StateAst {
  type: 'state';
  states: StateNode[];
  transitions: StateTransition[];
  direction?: 'TD' | 'BT' | 'LR' | 'RL';
  notes?: StateNote[];
}

export interface StateTransition {
  from: string;
  to: string;
  label: string;
}

export type ErCardinality = 'zero_or_one' | 'exactly_one' | 'zero_or_more' | 'one_or_more';

export interface ErAttribute {
  kind: string;
  name: string;
  keys: string[];
  comment?: string;
}

export interface ErEntity {
  name: string;
  display_label?: string;
  attributes?: ErAttribute[];
}

export interface ErAst {
  type: 'er';
  direction?: FlowDirection;
  entities: ErEntity[];
  relationships: ErRelationship[];
}

export interface ErRelationship {
  from: string;
  to: string;
  label: string;
  from_cardinality: ErCardinality;
  to_cardinality: ErCardinality;
  non_identifying: boolean;
}

export type GanttTaskState = 'todo' | 'done' | 'active' | 'crit';

export type GanttStart =
  | { kind: 'date'; date: string }
  | { kind: 'clock'; millis: number }
  | { kind: 'after'; task_id: string }
  | { kind: 'previous' };

export interface GanttAst {
  type: 'gantt';
  civil_axis_format?: string;
  unix_axis_format?: string;
  clock_axis_format?: string;
  weekend_start?: 'friday' | 'saturday';
  title?: string;
  tasks: GanttTask[];
}

export interface GanttTask {
  section: string;
  label: string;
  id: string;
  state?: GanttTaskState;
  milestone?: boolean;
  vertical_marker?: boolean;
  start: GanttStart;
  duration_days: number;
  end_date?: string;
  until_task_ids?: string[];
  unix_start_ms?: number;
  unix_end_ms?: number;
  clock_end_ms?: number;
}

export interface UserJourneyAst {
  type: 'userjourney';
  title: string;
  tasks: UserJourneyTask[];
}

export interface UserJourneyTask {
  section: string;
  label: string;
  score: number;
  actors: string[];
}

export interface TimelineAst {
  type: 'timeline';
  title: string;
  entries: TimelineEntry[];
}

export interface TimelineEntry {
  period: string;
  events: string[];
  section?: string;
}

export interface UsecaseAst {
  type: 'usecase';
  direction: FlowDirection;
  nodes: UsecaseNode[];
  boundaries: UsecaseBoundary[];
  relationships: UsecaseRelation[];
}

export interface UsecaseNode {
  id: string;
  label: string;
  kind: 'actor' | 'ellipse' | 'rectangle';
  boundary: string | null;
  adornment?: { hollow?: boolean; business?: boolean; stereotype?: string };
}

export interface UsecaseBoundary { id: string; label: string }

export interface UsecaseRelation {
  from: string;
  to: string;
  kind: 'association' | 'include' | 'extend' | 'generalization';
  label: string | null;
  start_marker: EdgeMarker | null;
  end_marker: EdgeMarker | null;
  min_length: number;
}

export interface RequirementAst {
  type: 'requirement';
  direction?: 'TD' | 'BT' | 'LR' | 'RL';
  requirements: Requirement[];
  elements?: RequirementElement[];
  styles?: Record<string, NodeStyle>;
  relationships: RequirementRelationship[];
}

export interface RequirementElement {
  name: string;
  element_type: string | null;
  doc_ref: string | null;
}

export interface Requirement {
  kind: string;
  name: string;
  id: string | null;
  text: string | null;
  risk: string | null;
  verify_method: string | null;
}

export interface RequirementRelationship {
  from: string;
  to: string;
  label: string;
}

export interface GitGraphAst {
  type: 'gitgraph';
  orientation?: 'LR' | 'TB' | 'BT';
  branches?: string[];
  commits: GitCommit[];
}

export interface GitCommit {
  id: string;
  branch: string;
  tag: string | null;
  commit_type: string | null;
  parents: string[];
  is_merge?: boolean;
  cherry_pick?: { source: string; mainline?: string };
}

export interface C4Ast {
  type: 'c4';
  diagram_kind: string;
  title: string;
  elements: C4Element[];
  relationships: C4Relationship[];
  boundaries?: C4Boundary[];
  layout_rows?: { shapes: number; boundaries: number };
}

export interface C4Element {
  kind: string;
  id: string;
  label: string;
  description: string | null;
  technology?: string;
  tags?: string;
  style?: { fill?: string; stroke?: string; color?: string };
  container?: string;
}

export interface C4Relationship {
  from: string;
  to: string;
  label: string;
  bidirectional?: boolean;
}

export interface C4Boundary {
  kind: string;
  id: string;
  label: string;
  elements: string[];
  boundaries?: C4Boundary[];
}

export interface ZenUmlAst {
  type: 'zenuml';
  participants: string[];
  messages: ZenUmlMessage[];
}

export interface ZenUmlMessage {
  from: string;
  to: string;
  label: string;
  kind: 'call' | 'return';
}

export type XySeriesKind = 'bar' | 'line';

export interface XySeries {
  kind: XySeriesKind;
  values: number[];
  name?: string;
  point_labels?: (string | null)[];
}

export interface XyChartAst {
  type: 'xychart';
  title: string;
  x_labels: string[];
  /** Numeric x-axis range; present when x_labels is empty. */
  x_range?: [number, number];
  x_title?: string;
  y_min: number;
  y_max: number;
  series: XySeries[];
}

export interface SankeyAstLink {
  source: string;
  target: string;
  value: number;
}

export interface SankeyAst {
  type: 'sankey';
  nodes: string[];
  links: SankeyAstLink[];
}

export interface QuadrantPoint {
  label: string;
  x: number;
  y: number;
}

export interface QuadrantAst {
  type: 'quadrant';
  title: string;
  x_axis: [string, string] | null;
  y_axis: [string, string] | null;
  quadrants: [string, string, string, string];
  points: QuadrantPoint[];
  options?: { chart_width?: number; chart_height?: number; quadrant_text_fills: [string | null, string | null, string | null, string | null] };
}

export interface ArchitectureService {
  id: string;
  /** `id(<icon>)` glyph identifier; absent when the service uses icon text. */
  icon?: string;
  /** `id "<text>"[<title>]`: short text painted inside a blank icon tile. */
  icon_text?: string;
  /** `[<title>]` caption; empty for an untitled service. */
  label: string;
  /** Enclosing group id when declared with `in <group>`. */
  group?: string;
}

export interface ArchitectureGroup {
  id: string;
  /** `id(<icon>)` glyph identifier, when the group names one. */
  icon?: string;
  /** Group caption; empty for an untitled group. */
  label: string;
  /** Enclosing group id when declared with `in <parent>` (the parent is declared earlier). */
  group?: string;
}

export interface ArchitectureJunction {
  id: string;
  /** Enclosing group id when declared with `in <group>`. */
  group?: string;
}

export interface ArchitectureAlignment {
  direction: 'row' | 'column';
  members: string[];
}

export interface ArchitectureRelationship {
  from: string;
  to: string;
  arrow_at_target: boolean;
  arrow_at_source?: boolean;
  /** `-[<title>]->` text drawn on the line; absent for an untitled one. */
  title?: string;
  /** `from{group}:<port>`: the line starts at the enclosing group's border. */
  from_group?: boolean;
  /** `<port>:to{group}`: the line ends at the enclosing group's border. */
  to_group?: boolean;
}

export interface ArchitectureAst {
  type: 'architecture';
  services: ArchitectureService[];
  relationships: ArchitectureRelationship[];
  groups?: ArchitectureGroup[];
  junctions?: ArchitectureJunction[];
  /** `align row|column <ids...>` hints in declaration order. */
  alignments?: ArchitectureAlignment[];
  /** The `title <text>` directive (last declaration wins); metadata Mermaid does not draw. */
  title?: string;
}

export interface BlockAstBlock {
  id: string;
  label: string;
  span: number;
  row: number;
  column: number;
  /** Nested cells of a composite block (`block:id ... end`); absent on leaves. */
  children?: BlockAstBlock[];
  /** Column count of a composite block's nested grid; absent on leaves. */
  columns?: number;
}

export interface BlockAstRelationship {
  from: string;
  to: string;
  arrow_at_target: boolean;
  label?: string;
}

export interface BlockAst {
  type: 'block';
  columns: number;
  blocks: BlockAstBlock[];
  relationships: BlockAstRelationship[];
}

export interface KanbanTask {
  id: string;
  label: string;
  ticket?: string;
}

export interface KanbanColumn {
  id: string;
  label: string;
  tasks: KanbanTask[];
}

export interface KanbanAst {
  type: 'kanban';
  columns: KanbanColumn[];
}

export interface PacketField {
  start: number;
  end: number;
  label: string;
}

export interface PacketAst {
  type: 'packet';
  title: string;
  fields: PacketField[];
  options?: { bits_per_row: number; descending: boolean; show_bits: boolean; start_byte_color?: string };
}

export type DiagramAst = FlowchartAst | SequenceAst | ClassAst | StateAst | ErAst | GanttAst | UserJourneyAst | TimelineAst | RequirementAst | UsecaseAst | GitGraphAst | C4Ast | ZenUmlAst | SankeyAst | QuadrantAst | ArchitectureAst | BlockAst | KanbanAst | PacketAst | XyChartAst;
