export interface Point {
  x: number;
  y: number;
}

export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export type FlowDirection = 'TB' | 'BT' | 'LR' | 'RL';

export type NodeShape =
  | 'Rectangle'
  | 'RoundedRect'
  | 'Stadium'
  | 'Diamond'
  | 'Circle'
  | 'DoubleCircle'
  | 'Hexagon'
  | 'Parallelogram'
  | 'ParallelogramLeft'
  | 'Trapezoid'
  | 'TrapezoidTop'
  | 'Asymmetric'
  | 'LeftNotchedRectangle'
  | 'DataStore'
  | 'TextBlock'
  | 'Card'
  | 'LinedProcess'
  | 'DividedProcess'
  | 'WindowPane'
  | 'TaggedProcess'
  | 'Document'
  | 'LinedDocument'
  | 'StackedDocument'
  | 'TaggedDocument'
  | 'FlippedTriangle'
  | 'SlopedRectangle'
  | 'StackedProcess'
  | 'PaperTape'
  | 'SmallStart'
  | 'FramedStop'
  | 'FilledJunction'
  | 'CrossedSummary'
  | 'FlowForkJoin'
  | 'DelayCap'
  | 'DirectStorage'
  | 'LinedDisk'
  | 'CurvedDisplay'
  | 'CollateHourglass'
  | 'BraceLeft'
  | 'BraceRight'
  | 'BracePair'
  | 'LightningBolt'
  | 'ExtractTriangle'
  | 'LoopLimit'
  | 'StoredData'
  | 'Subroutine'
  | 'Cylinder'
  | 'HorizontalCylinder'
  | 'Bar'
  | 'UsecaseActor'
  | 'UsecaseEllipse';

export interface LayoutConfig {
  node_width: number;
  node_height: number;
  h_spacing: number;
  v_spacing: number;
  padding: number;
  direction: FlowDirection;
}

/**
 * An icon tile positioned by the layout.
 *
 * - `glyph`: a named icon; the renderer resolves the name against its icon
 *   table and draws a placeholder for names it does not know.
 * - `text`: the text painted inside a blank tile. The layout already
 *   shortened it (with an ellipsis) to what fits `bounds`.
 */
export type LayoutIcon =
  | { kind: 'glyph'; name: string; bounds: Bounds }
  | { kind: 'text'; text: string; bounds: Bounds };

export interface LayoutNode {
  id: string;
  center: Point;
  bounds: Bounds;
  shape: NodeShape;
  label: string;
  /** Pre-wrapped display lines emitted by layout; absent in legacy payloads. */
  label_lines?: string[];
  /** Safe Flowchart class colors emitted by the Rust parser and layout pipeline. */
  style?: NodeStyle;
  /** Hidden nodes resolve edge geometry but are never drawn. */
  hidden?: boolean;
  /**
   * Icon tile drawn inside the node above its caption. The layout owns the
   * tile rect and reserves room for it in the node size.
   */
  icon?: LayoutIcon;
  usecase?: {
    hollow?: boolean;
    business?: boolean;
    stereotype?: string;
    stereotype_lines?: string[];
  };
}

export interface NodeStyle {
  fill?: string;
  stroke?: string;
  color?: string;
  stroke_width?: string;
  stroke_dasharray?: string;
  font_weight?: 'normal' | 'bold';
}

export interface LayoutSubgraphBox {
  id: string;
  label: string;
  bounds: Bounds;
  /** Author-declared descendant node IDs, independent of visual containment. */
  member_ids?: string[];
  /** Authored direction retained in the source but not applied to this layout. */
  unapplied_direction?: import('./ast').FlowDirection;
  member_direction_inherited?: import('./ast').FlowDirection;
  /** Icon tile drawn at the start of the title strip, before the label. */
  icon?: LayoutIcon;
}

export type EdgeStyle = 'arrow' | 'line' | 'dotted' | 'thick' | 'invisible';

export interface LayoutEdge {
  from: string;
  to: string;
  waypoints: Point[];
  label?: string;
  /** Pre-wrapped display lines emitted by layout; absent in legacy payloads. */
  label_lines?: string[];
  label_position?: Point;
  c4_label_color?: string;
  c4_label_offset?: Point;
  c4_slide_label?: boolean;
  style: EdgeStyle;
  /** Safe linkStyle stroke color overrides. */
  stroke_color?: string;
  stroke_width?: string;
  stroke_dasharray?: string;
  /** Endpoint decorations such as arrow, triangle, circle, cross, or diamond. */
  start_marker?: string;
  end_marker?: string;
  source_boundary?: Point;
  target_boundary?: Point;
  path_end?: Point;
  final_tangent_angle?: number;
  label_anchor?: Point;
  /** Architecture `{group}` on the source end: the line starts at the enclosing group's border. */
  source_group?: boolean;
  /** Architecture `{group}` on the target end: the line and its arrowhead stop at the enclosing group's border. */
  target_group?: boolean;
  /** 1: explicit route; 2: flowchart ports; 3: checked GitGraph fork corners. */
  geometry_version?: 1 | 2 | 3;
}

export interface Dimensions {
  width: number;
  height: number;
}
export interface PieSlice { label: string; value: number; start_angle: number; end_angle: number; }

export type XyChartSeriesKind = 'bar' | 'line';

export interface XyChartSeries {
  kind: XyChartSeriesKind;
  name?: string;
  point_labels?: (string | null)[];
  bars: Bounds[];
  points: Point[];
}

export interface XyChartLayout {
  title: string;
  plot: Bounds;
  x_labels: string[];
  y_min: number;
  y_max: number;
  series: XyChartSeries[];
  /** Horizontal orientation swaps the category axis to the left edge. */
  horizontal?: boolean;
  x_title?: string;
  y_title?: string;
  /** Tick labels for the value axis in horizontal orientation. */
  value_axis_labels?: string[];
}

export interface SankeyNode {
  id: string;
  bounds: Bounds;
  value: number;
  column: number;
}

export interface SankeyLink {
  source: string;
  target: string;
  value: number;
  source_y: number;
  target_y: number;
  thickness: number;
}

export interface SankeyLayout {
  nodes: SankeyNode[];
  links: SankeyLink[];
  /** `config:` showValues — draw each link's value at its midpoint. */
  show_values?: boolean;
}

export interface QuadrantPointLayout {
  label: string;
  center: Point;
  radius?: number;
  fill_color?: string;
  stroke_color?: string;
  stroke_width?: number;
}

export interface QuadrantChartLayout {
  title: string;
  plot: Bounds;
  x_axis: [string, string] | null;
  y_axis: [string, string] | null;
  quadrants: [string, string, string, string];
  points: QuadrantPointLayout[];
  quadrant_text_fills?: [string | null, string | null, string | null, string | null];
}

export interface BlockLayout {
  id: string;
  shape?: NodeShape;
  label: string;
  span: number;
  bounds: Bounds;
  /** Column count of a composite block's nested grid; absent on leaves. */
  columns?: number;
  /** Nested cells of a composite block; absent on leaves. */
  children?: BlockLayout[];
}

export interface BlockDiagramLayout {
  columns: number;
  blocks: BlockLayout[];
}

export interface KanbanTaskLayout {
  id: string;
  label: string;
  /** `@assigned · !priority` line drawn under the label. */
  subtitle?: string;
  bounds: Bounds;
}

export interface KanbanColumnLayout {
  id: string;
  label: string;
  header: Bounds;
  tasks: KanbanTaskLayout[];
}

export interface KanbanBoardLayout {
  columns: KanbanColumnLayout[];
}

export interface TreemapNodeLayout {
  label: string;
  value: number;
  bounds: Bounds;
  depth: number;
  is_leaf: boolean;
  style?: NodeStyle;
}

export interface TreemapLayout {
  nodes: TreemapNodeLayout[];
  options?: { diagram_padding?: number; value_format?: string; forest?: boolean };
}

export interface RadarAxisLayout {
  label: string;
  end: Point;
  label_position: Point;
}

export interface RadarCurveLayout {
  label: string;
  points: Point[];
}

export type RadarGraticuleShape = 'circle' | 'polygon';

export interface RadarLayout {
  title: string;
  center: Point;
  radius: number;
  axes: RadarAxisLayout[];
  curves: RadarCurveLayout[];
  min: number;
  max: number;
  graticule?: RadarGraticuleShape;
  ticks?: number;
  show_legend?: boolean;
}

export interface PacketFieldLayout {
  start: number;
  end: number;
  label: string;
  segments: Bounds[];
}

export interface PacketLayout {
  title: string;
  fields: PacketFieldLayout[];
  bit_labels?: { bit: number; center: Point; leading?: boolean }[];
  repeat_segment_keys?: boolean;
  leading_bit_color?: string;
}
export interface VennAnnotation { id: string; label: string; }
export interface VennSetLayout {
  id: string; label: string; center: Point; radius: number; size?: number; notes?: VennAnnotation[];
}
export interface VennUnionLayout {
  label: string; position: Point; member_ids?: string[]; size?: number; notes?: VennAnnotation[];
}
export interface VennLayout { title: string; sets: VennSetLayout[]; unions: VennUnionLayout[]; }
export interface SwimlaneLaneLayout { id: string; label: string; bounds: Bounds; }
export interface SwimlaneLayout { direction: FlowDirection; lanes: SwimlaneLaneLayout[]; }
export interface SequenceParticipantLayout { id: string; label: string; kind: 'participant' | 'actor'; header: Bounds; }
export interface SequenceLifelineLayout { participant: string; start: Point; end: Point; destroy_y?: number; }

export interface SequenceBoxLayout {
  label?: string;
  color?: string;
  bounds: Bounds;
}
export interface SequenceMessageLayout { from: string; to: string; from_x: number; to_x: number; y: number; label: string; label_position: Point; self_width?: number; dashed: boolean; number?: number; end_marker?: 'arrow' | 'cross' | 'open' | 'none';  bidirectional?: boolean;
}
export type SequenceNotePlacementLayout = 'left_of' | 'right_of' | 'over';
export interface SequenceNoteLayout { placement: SequenceNotePlacementLayout; participants: string[]; bounds: Bounds; text: string; lines?: string[]; }
export interface SequenceActivationLayout { participant: string; bounds: Bounds; }
export interface SequenceBlockDividerLayout { label: string; y: number; }
export interface SequenceBlockLayout { kind: string; label: string; color?: string; bounds: Bounds; dividers: SequenceBlockDividerLayout[]; }
export interface SequenceLayout { participants: SequenceParticipantLayout[]; lifelines: SequenceLifelineLayout[]; messages: SequenceMessageLayout[]; activations: SequenceActivationLayout[]; notes: SequenceNoteLayout[]; blocks: SequenceBlockLayout[];  boxes?: SequenceBoxLayout[];
}
export interface IshikawaCauseLayout { label: string; parent: string | null; depth: number; branch_anchor: Point; position: Point; }
export interface IshikawaLayout { effect: string; effect_bounds: Bounds; spine_start: Point; spine_end: Point; causes: IshikawaCauseLayout[]; }
export interface WardleyComponentLayout { id: string; label: string; center: Point; anchor: boolean; label_offset?: Point; }
export interface WardleyDependencyLayout {
  from: string;
  to: string;
  kind?: 'dependency' | 'dashed' | 'flow' | 'reverse_flow' | 'bidirectional_flow';
  label?: string;
}
export interface WardleyEvolutionLayout { component?: string; from: Point; to: Point; label?: string; }
export interface WardleyNoteLayout { position: Point; text: string; }
export interface WardleyLayout { title: string; plot: Bounds; components: WardleyComponentLayout[]; dependencies: WardleyDependencyLayout[]; evolutions: WardleyEvolutionLayout[]; notes?: WardleyNoteLayout[]; }
export interface CynefinItemLayout { label: string; }
export interface CynefinDomainLayout { id: string; label: string; bounds: Bounds; items: CynefinItemLayout[]; }
export interface CynefinTransitionLayout { from: string; to: string; label: string; }
export interface CynefinLayout { title: string; domains: CynefinDomainLayout[]; transitions: CynefinTransitionLayout[]; }

export interface GanttVerticalMarker {
  id: string;
  label: string;
  label_lines: string[];
  x: number;
  label_x: number;
  label_y: number;
  moment_ms: number;
  clock: boolean;
  color?: string;
}

export interface GanttTimelineLayout {
  plot: Bounds;
  label_x: number;
  axis_format: string;
  ticks: { x: number; day: number; unix_ms?: number; clock_ms?: number }[];
  vertical_markers?: GanttVerticalMarker[];
}

export interface DirectoryTreeLayout {
  title: string | null;
  rows: {
    label: string;
    parent: number | null;
    directory: boolean;
    description: string | null;
    highlight: boolean;
    icon: 'file' | 'folder' | null;
  }[];
}

export interface GitGraphLayout {
  orientation: 'LR' | 'TB' | 'BT';
  branches: string[];
  commits: { id: string; name: string; branch: number; tag: string | null;
    kind: 'commit' | 'merge' | 'cherry' | 'highlight'; reverse?: boolean; copied: string | null; mainline: string | null }[];
}

export interface RailroadTokenLayout {
  kind: 'terminal' | 'reference' | 'group';
  value: string;
  caption: string;
  bounds: Bounds;
  quantifier?: 'optional' | 'one_or_more' | 'zero_or_more';
  routes?: RailroadRouteLayout[];
  group?: RailroadGroupLayout;
}
export interface RailroadRouteLayout {
  kind: 'bypass' | 'repeat';
  start: Point;
  finish: Point;
  rail_y: number;
}
export interface RailroadTrackLayout {
  y: number;
  tokens: RailroadTokenLayout[];
  rails: [Point, Point][];
}
export interface RailroadGroupLayout {
  entry: Point;
  exit: Point;
  split_x: number;
  join_x: number;
  alternatives: RailroadTrackLayout[];
}
export interface RailroadRuleLayout {
  name: string;
  heading: Point;
  start: Point;
  finish: Point;
  split_x: number;
  join_x: number;
  alternatives: RailroadTrackLayout[];
}
export interface RailroadLayout {
  title: string;
  title_at: Point;
  rules: RailroadRuleLayout[];
}

export interface LayoutResult {
  railroad?: RailroadLayout;
  git_graph?: GitGraphLayout;
  directory_tree?: DirectoryTreeLayout;
  gantt_timeline?: GanttTimelineLayout;
  nodes: LayoutNode[];
  edges: LayoutEdge[];
  dimensions: Dimensions;
  pie_slices?: PieSlice[];
  pie_title?: string;
  /** Rendered subgraph container boxes. */
  subgraph_boxes?: LayoutSubgraphBox[];
  /** Render the pie slice value table. */
  pie_show_data?: boolean;
  /** Accessible name captured from accTitle / frontmatter title directives. */
  acc_title?: string;
  /** Accessible description captured from accDescr directives. */
  acc_descr?: string;
  xy_chart?: XyChartLayout;
  sankey?: SankeyLayout;
  quadrant_chart?: QuadrantChartLayout;
  block_diagram?: BlockDiagramLayout;
  kanban_board?: KanbanBoardLayout;
  treemap?: TreemapLayout;
  radar?: RadarLayout;
  packet?: PacketLayout;
  venn?: VennLayout;
  swimlanes?: SwimlaneLayout;
  sequence?: SequenceLayout;
  ishikawa?: IshikawaLayout;
  wardley?: WardleyLayout;
  cynefin?: CynefinLayout;
}
