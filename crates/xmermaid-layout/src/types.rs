use serde::{Deserialize, Serialize};
use xmermaid_parser::Label;
use xmermaid_parser::ast::{NodeStyle, SubgraphDirection, WardleyLabelOffset, WardleyLinkKind};

/// Direction of flowchart layout
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlowDirection {
    TB,
    BT,
    LR,
    RL,
}

/// Configuration for layout computation, replacing hardcoded constants
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub node_width: f64,
    pub node_height: f64,
    pub h_spacing: f64,
    pub v_spacing: f64,
    pub padding: f64,
    pub direction: FlowDirection,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            node_width: 120.0,
            node_height: 40.0,
            v_spacing: 60.0,
            h_spacing: 60.0,
            padding: 40.0,
            direction: FlowDirection::TB,
        }
    }
}

/// A 2D point
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Axis-aligned bounding box
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Bounds {
    pub fn from_center(center: Point, width: f64, height: f64) -> Self {
        Self {
            x: center.x - width / 2.0,
            y: center.y - height / 2.0,
            width,
            height,
        }
    }

    pub fn center(&self) -> Point {
        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    pub fn left(&self) -> f64 {
        self.x
    }
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
    pub fn top(&self) -> f64 {
        self.y
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

/// Shape of a node, forwarded from AST
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeShape {
    Rectangle,
    RoundedRect,
    Stadium,
    Diamond,
    Circle,
    DoubleCircle,
    Hexagon,
    Parallelogram,
    ParallelogramLeft,
    Trapezoid,
    TrapezoidTop,
    Asymmetric,
    LeftNotchedRectangle,
    DataStore,
    TextBlock,
    Card,
    LinedProcess,
    DividedProcess,
    WindowPane,
    TaggedProcess,
    Document,
    LinedDocument,
    StackedDocument,
    TaggedDocument,
    FlippedTriangle,
    SlopedRectangle,
    StackedProcess,
    PaperTape,
    SmallStart,
    FramedStop,
    FilledJunction,
    CrossedSummary,
    FlowForkJoin,
    DelayCap,
    DirectStorage,
    LinedDisk,
    CurvedDisplay,
    CollateHourglass,
    BraceLeft,
    BraceRight,
    BracePair,
    LightningBolt,
    ExtractTriangle,
    LoopLimit,
    StoredData,
    Subroutine,
    Cylinder,
    HorizontalCylinder,
    UsecaseActor,
    UsecaseEllipse,
    /// Fork/join synchronization bar.
    Bar,
}

/// An icon tile positioned by the layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LayoutIcon {
    /// A named glyph; the renderer resolves the name against its icon table
    /// and draws a placeholder for names it does not know.
    Glyph { name: String, bounds: Bounds },
    /// Short text painted inside a blank tile. The layout has already
    /// shortened it to what fits the tile.
    Text { text: Label, bounds: Bounds },
}

/// A positioned node in the layout result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutNode {
    pub id: String,
    pub center: Point,
    pub bounds: Bounds,
    pub shape: NodeShape,
    pub label: Label,
    #[serde(default)]
    pub label_lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<NodeStyle>,
    /// Hidden nodes participate in edge geometry but are never drawn; used
    /// for subgraph container endpoints.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Icon tile drawn inside the node above its label. The layout owns the
    /// tile rect and reserves room for it in the node size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<LayoutIcon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usecase: Option<LayoutUsecaseAdornment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutUsecaseAdornment {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hollow: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub business: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stereotype: Option<Label>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotype_lines: Vec<String>,
}

/// A rendered subgraph container box.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutSubgraphBox {
    pub id: String,
    pub label: Label,
    pub bounds: Bounds,
    /// Author-declared descendant node IDs; visual containment isn't membership.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub member_ids: Vec<String>,
    /// A retained source direction that this layout did not apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unapplied_direction: Option<SubgraphDirection>,
    /// An outside edge connects directly to a member, so the outer axis wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_direction_inherited: Option<SubgraphDirection>,
    /// Icon tile drawn in the title strip, before the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<LayoutIcon>,
}

/// Style of an edge, forwarded from AST
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", into = "String", try_from = "String")]
pub enum EdgeStyle {
    Arrow,
    Line,
    Dotted,
    Thick,
    Invisible,
}

impl From<EdgeStyle> for String {
    fn from(style: EdgeStyle) -> Self {
        match style {
            EdgeStyle::Arrow => "arrow".to_string(),
            EdgeStyle::Line => "line".to_string(),
            EdgeStyle::Dotted => "dotted".to_string(),
            EdgeStyle::Thick => "thick".to_string(),
            EdgeStyle::Invisible => "invisible".to_string(),
        }
    }
}

impl TryFrom<String> for EdgeStyle {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "arrow" => Ok(EdgeStyle::Arrow),
            "line" => Ok(EdgeStyle::Line),
            "dotted" => Ok(EdgeStyle::Dotted),
            "thick" => Ok(EdgeStyle::Thick),
            "invisible" => Ok(EdgeStyle::Invisible),
            _ => Err(format!("Unknown EdgeStyle: {}", s)),
        }
    }
}

/// A positioned edge in the layout result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutEdge {
    pub from: String,
    pub to: String,
    pub waypoints: Vec<Point>,
    pub label: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_lines: Option<Vec<String>>,
    pub label_position: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c4_label_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c4_label_offset: Option<Point>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub c4_slide_label: bool,
    pub style: EdgeStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_dasharray: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_marker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_marker: Option<String>,
    pub source_boundary: Option<Point>,
    pub target_boundary: Option<Point>,
    pub path_end: Option<Point>,
    pub final_tangent_angle: Option<f64>,
    pub label_anchor: Option<Point>,
    /// Architecture `{group}` on the source end: the line starts at the
    /// border of the enclosing group instead of at the node.
    #[serde(default, skip_serializing_if = "is_false")]
    pub source_group: bool,
    /// Architecture `{group}` on the target end: the line and its arrowhead
    /// stop at the enclosing group's border instead of at the node.
    #[serde(default, skip_serializing_if = "is_false")]
    pub target_group: bool,
    #[serde(default = "default_geometry_version")]
    pub geometry_version: u8,
}

fn default_geometry_version() -> u8 {
    1
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// Overall dimensions of the layout
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dimensions {
    pub width: f64,
    pub height: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PieSlice {
    pub label: Label,
    pub value: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum XySeriesKind {
    Bar,
    Line,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XyChartSeries {
    pub kind: XySeriesKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Label>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point_labels: Vec<Option<Label>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<Bounds>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XyChartLayout {
    pub title: Label,
    pub plot: Bounds,
    pub x_labels: Vec<Label>,
    pub y_min: f64,
    pub y_max: f64,
    pub series: Vec<XyChartSeries>,
    /// Horizontal orientation swaps the category axis to the left edge and
    /// grows bars rightward from the value baseline.
    #[serde(default)]
    pub horizontal: bool,
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub x_title: Label,
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub y_title: Label,
    /// Tick labels for the value axis in horizontal orientation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub value_axis_labels: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyNode {
    pub id: String,
    pub bounds: Bounds,
    pub value: f64,
    pub column: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyLink {
    pub source: String,
    pub target: String,
    pub value: f64,
    pub source_y: f64,
    pub target_y: f64,
    pub thickness: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyLayout {
    pub nodes: Vec<SankeyNode>,
    pub links: Vec<SankeyLink>,
    /// Draw each link's value at its midpoint.
    #[serde(default)]
    pub show_values: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadrantPointLayout {
    pub label: Label,
    pub center: Point,
    /// Direct or class-based `radius:` style; renderer default applies when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadrantChartLayout {
    pub title: Label,
    pub plot: Bounds,
    pub x_axis: Option<(String, String)>,
    pub y_axis: Option<(String, String)>,
    pub quadrants: [String; 4],
    pub points: Vec<QuadrantPointLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quadrant_text_fills: Option<[Option<String>; 4]>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockLayout {
    pub id: String,
    /// Absent for legacy/plain cells and composites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<NodeShape>,
    pub label: Label,
    pub span: usize,
    pub bounds: Bounds,
    /// Column count of a composite's nested grid; 0 for leaf cells.
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub columns: usize,
    /// Nested cells of a composite block; empty for leaf cells.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<BlockLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockDiagramLayout {
    pub columns: usize,
    pub blocks: Vec<BlockLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanTaskLayout {
    pub id: String,
    pub label: Label,
    /// Combined `@assigned · !priority` line drawn under the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<Label>,
    pub bounds: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanColumnLayout {
    pub id: String,
    pub label: Label,
    pub header: Bounds,
    pub tasks: Vec<KanbanTaskLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanBoardLayout {
    pub columns: Vec<KanbanColumnLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapNodeLayout {
    pub label: Label,
    pub value: f64,
    pub bounds: Bounds,
    pub depth: usize,
    pub is_leaf: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<xmermaid_parser::ast::NodeStyle>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapLayout {
    pub nodes: Vec<TreemapNodeLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<xmermaid_parser::ast::TreemapOptions>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarAxisLayout {
    pub label: Label,
    pub end: Point,
    pub label_position: Point,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarCurveLayout {
    pub label: Label,
    pub points: Vec<Point>,
}
/// Graticule ring shape mirrored from the parsed radar AST.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarGraticuleShape {
    #[default]
    Circle,
    Polygon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarLayout {
    pub title: Label,
    pub center: Point,
    pub radius: f64,
    pub axes: Vec<RadarAxisLayout>,
    pub curves: Vec<RadarCurveLayout>,
    pub min: f64,
    pub max: f64,
    #[serde(default)]
    pub graticule: RadarGraticuleShape,
    #[serde(default = "default_radar_layout_ticks")]
    pub ticks: u32,
    #[serde(default = "default_radar_layout_legend")]
    pub show_legend: bool,
}

fn default_radar_layout_legend() -> bool { true }

fn default_radar_layout_ticks() -> u32 {
    5
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketFieldLayout {
    pub start: u32,
    pub end: u32,
    pub label: Label,
    pub segments: Vec<Bounds>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketLayout {
    pub title: Label,
    pub fields: Vec<PacketFieldLayout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bit_labels: Vec<PacketBitLabel>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat_segment_keys: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leading_bit_color: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketBitLabel {
    pub bit: u32,
    pub center: Point,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub leading: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennSetLayout {
    pub id: String,
    pub label: Label,
    pub center: Point,
    pub radius: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<xmermaid_parser::ast::VennAnnotation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennUnionLayout {
    #[serde(default)]
    pub member_ids: Vec<String>,
    pub label: Label,
    pub position: Point,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<xmermaid_parser::ast::VennAnnotation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennLayout {
    pub title: Label,
    pub sets: Vec<VennSetLayout>,
    pub unions: Vec<VennUnionLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwimlaneLaneLayout {
    pub id: String,
    pub label: Label,
    pub bounds: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwimlaneLayout {
    pub direction: FlowDirection,
    pub lanes: Vec<SwimlaneLaneLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceParticipantLayout {
    pub id: String,
    pub label: Label,
    pub kind: String,
    pub header: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceLifelineLayout {
    pub participant: String,
    pub start: Point,
    pub end: Point,
    /// Terminal ✕ position when the participant is destroyed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destroy_y: Option<f64>,
}

/// A `box ... end` participant group frame.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceBoxLayout {
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub bounds: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceMessageLayout {
    pub from: String,
    pub to: String,
    pub from_x: f64,
    pub to_x: f64,
    pub y: f64,
    pub label: Label,
    pub label_position: Point,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub self_width: Option<f64>,
    pub dashed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    #[serde(default)]
    pub end_marker: String,
    #[serde(default)]
    pub bidirectional: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceNotePlacementLayout {
    LeftOf,
    RightOf,
    Over,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceNoteLayout {
    pub placement: SequenceNotePlacementLayout,
    pub participants: Vec<String>,
    pub bounds: Bounds,
    pub text: Label,
    #[serde(default)]
    pub lines: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceActivationLayout {
    pub participant: String,
    pub bounds: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceBlockDividerLayout {
    pub label: Label,
    pub y: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceBlockLayout {
    pub kind: String,
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub bounds: Bounds,
    pub dividers: Vec<SequenceBlockDividerLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceLayout {
    pub participants: Vec<SequenceParticipantLayout>,
    pub lifelines: Vec<SequenceLifelineLayout>,
    pub messages: Vec<SequenceMessageLayout>,
    pub activations: Vec<SequenceActivationLayout>,
    pub notes: Vec<SequenceNoteLayout>,
    pub blocks: Vec<SequenceBlockLayout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<SequenceBoxLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IshikawaCauseLayout {
    pub label: Label,
    pub parent: Option<String>,
    pub depth: usize,
    pub branch_anchor: Point,
    pub position: Point,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IshikawaLayout {
    pub effect: Label,
    pub effect_bounds: Bounds,
    pub spine_start: Point,
    pub spine_end: Point,
    pub causes: Vec<IshikawaCauseLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyComponentLayout {
    pub id: String,
    pub label: Label,
    pub center: Point,
    pub anchor: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_offset: Option<WardleyLabelOffset>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyDependencyLayout {
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<WardleyLinkKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyLayout {
    pub title: Label,
    pub plot: Bounds,
    pub components: Vec<WardleyComponentLayout>,
    pub dependencies: Vec<WardleyDependencyLayout>,
    /// Dashed evolve arrows from the component's current position to the
    /// target evolution coordinate at the component's visibility.
    pub evolutions: Vec<WardleyEvolutionLayout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<WardleyNoteLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyNoteLayout {
    pub position: Point,
    pub text: Label,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyEvolutionLayout {
    /// The declared source; positions alone cannot distinguish coincident components.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    pub from: Point,
    pub to: Point,
    /// Sanitized `Evolved Label` text, drawn above the arrow midpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinItemLayout {
    pub label: Label,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinDomainLayout {
    pub id: String,
    pub label: Label,
    pub bounds: Bounds,
    pub items: Vec<CynefinItemLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinTransitionLayout {
    pub from: String,
    pub to: String,
    pub label: Label,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinLayout {
    pub title: Label,
    pub domains: Vec<CynefinDomainLayout>,
    pub transitions: Vec<CynefinTransitionLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttDateTick {
    pub x: f64,
    pub day: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttVerticalMarker {
    pub id: String,
    pub label: Label,
    pub label_lines: Vec<String>,
    pub x: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub moment_ms: i64,
    pub clock: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttTimelineLayout {
    pub plot: Bounds,
    pub label_x: f64,
    pub axis_format: String,
    pub ticks: Vec<GanttDateTick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vertical_markers: Vec<GanttVerticalMarker>,
}

/// The editor consumes Git semantics directly rather than reverse-engineering generic node labels.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitGraphLayout {
    pub orientation: xmermaid_parser::ast::GitGraphOrientation,
    pub branches: Vec<Label>,
    pub commits: Vec<GitCommitLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCommitLayout {
    pub id: String,
    pub name: Label,
    pub branch: usize,
    pub tag: Option<Label>,
    pub kind: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reverse: bool,
    pub copied: Option<Label>,
    pub mainline: Option<Label>,
}

/// Complete layout result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gantt_timeline: Option<GanttTimelineLayout>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subgraph_boxes: Vec<LayoutSubgraphBox>,
    pub nodes: Vec<LayoutNode>,
    pub edges: Vec<LayoutEdge>,
    pub dimensions: Dimensions,
    #[serde(default)]
    pub pie_slices: Vec<PieSlice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pie_title: Option<Label>,
    /// Render the slice value table next to the pie.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pie_show_data: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xy_chart: Option<XyChartLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sankey: Option<SankeyLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quadrant_chart: Option<QuadrantChartLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_diagram: Option<BlockDiagramLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kanban_board: Option<KanbanBoardLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub treemap: Option<TreemapLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar: Option<RadarLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet: Option<PacketLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venn: Option<VennLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swimlanes: Option<SwimlaneLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<SequenceLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ishikawa: Option<IshikawaLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wardley: Option<WardleyLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cynefin: Option<CynefinLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory_tree: Option<xmermaid_parser::ast::DirectoryTreeAst>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub railroad: Option<crate::railroad::RailroadLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_graph: Option<GitGraphLayout>,
}

fn is_zero_usize(value: &usize) -> bool {
    *value == 0
}
