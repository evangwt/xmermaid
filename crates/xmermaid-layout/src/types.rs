use serde::{Deserialize, Serialize};
use xmermaid_parser::ast::NodeStyle;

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
    Trapezoid,
    Asymmetric,
    Subroutine,
    Cylinder,
    /// Fork/join synchronization bar.
    Bar,
}

/// A positioned node in the layout result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutNode {
    pub id: String,
    pub center: Point,
    pub bounds: Bounds,
    pub shape: NodeShape,
    pub label: String,
    #[serde(default)]
    pub label_lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<NodeStyle>,
    /// Hidden nodes participate in edge geometry but are never drawn; used
    /// for subgraph container endpoints.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// A rendered subgraph container box.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutSubgraphBox {
    pub id: String,
    pub label: String,
    pub bounds: Bounds,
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
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_lines: Option<Vec<String>>,
    pub label_position: Option<Point>,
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
    #[serde(default = "default_geometry_version")]
    pub geometry_version: u8,
}

fn default_geometry_version() -> u8 {
    1
}

/// Overall dimensions of the layout
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dimensions {
    pub width: f64,
    pub height: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PieSlice {
    pub label: String,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<Bounds>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XyChartLayout {
    pub title: String,
    pub plot: Bounds,
    pub x_labels: Vec<String>,
    pub y_min: f64,
    pub y_max: f64,
    pub series: Vec<XyChartSeries>,
    /// Horizontal orientation swaps the category axis to the left edge and
    /// grows bars rightward from the value baseline.
    #[serde(default)]
    pub horizontal: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub x_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub y_title: String,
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
    pub label: String,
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
    pub title: String,
    pub plot: Bounds,
    pub x_axis: Option<(String, String)>,
    pub y_axis: Option<(String, String)>,
    pub quadrants: [String; 4],
    pub points: Vec<QuadrantPointLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockLayout {
    pub id: String,
    pub label: String,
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
    pub label: String,
    /// Combined `@assigned · !priority` line drawn under the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub bounds: Bounds,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanColumnLayout {
    pub id: String,
    pub label: String,
    pub header: Bounds,
    pub tasks: Vec<KanbanTaskLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanBoardLayout {
    pub columns: Vec<KanbanColumnLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapNodeLayout {
    pub label: String,
    pub value: f64,
    pub bounds: Bounds,
    pub depth: usize,
    pub is_leaf: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapLayout {
    pub nodes: Vec<TreemapNodeLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarAxisLayout {
    pub label: String,
    pub end: Point,
    pub label_position: Point,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarCurveLayout {
    pub label: String,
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
    pub title: String,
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
}

fn default_radar_layout_ticks() -> u32 {
    5
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketFieldLayout {
    pub start: u32,
    pub end: u32,
    pub label: String,
    pub segments: Vec<Bounds>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketLayout {
    pub title: String,
    pub fields: Vec<PacketFieldLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennSetLayout {
    pub id: String,
    pub label: String,
    pub center: Point,
    pub radius: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennUnionLayout {
    pub label: String,
    pub position: Point,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennLayout {
    pub title: String,
    pub sets: Vec<VennSetLayout>,
    pub unions: Vec<VennUnionLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwimlaneLaneLayout {
    pub id: String,
    pub label: String,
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
    pub label: String,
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
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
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
    pub label: String,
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
    pub text: String,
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
    pub label: String,
    pub y: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceBlockLayout {
    pub kind: String,
    pub label: String,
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
    pub label: String,
    pub parent: Option<String>,
    pub depth: usize,
    pub branch_anchor: Point,
    pub position: Point,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IshikawaLayout {
    pub effect: String,
    pub effect_bounds: Bounds,
    pub spine_start: Point,
    pub spine_end: Point,
    pub causes: Vec<IshikawaCauseLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyComponentLayout {
    pub id: String,
    pub label: String,
    pub center: Point,
    pub anchor: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyDependencyLayout {
    pub from: String,
    pub to: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyLayout {
    pub title: String,
    pub plot: Bounds,
    pub components: Vec<WardleyComponentLayout>,
    pub dependencies: Vec<WardleyDependencyLayout>,
    /// Dashed evolve arrows from the component's current position to the
    /// target evolution coordinate at the component's visibility.
    pub evolutions: Vec<WardleyEvolutionLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyEvolutionLayout {
    pub from: Point,
    pub to: Point,
    /// Sanitized `Evolved Label` text, drawn above the arrow midpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinItemLayout {
    pub label: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinDomainLayout {
    pub id: String,
    pub label: String,
    pub bounds: Bounds,
    pub items: Vec<CynefinItemLayout>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinTransitionLayout {
    pub from: String,
    pub to: String,
    pub label: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinLayout {
    pub title: String,
    pub domains: Vec<CynefinDomainLayout>,
    pub transitions: Vec<CynefinTransitionLayout>,
}

/// Complete layout result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutResult {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subgraph_boxes: Vec<LayoutSubgraphBox>,
    pub nodes: Vec<LayoutNode>,
    pub edges: Vec<LayoutEdge>,
    pub dimensions: Dimensions,
    #[serde(default)]
    pub pie_slices: Vec<PieSlice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pie_title: Option<String>,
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
}

fn is_zero_usize(value: &usize) -> bool {
    *value == 0
}
