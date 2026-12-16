use serde::{Deserialize, Serialize};

pub use crate::label::Label;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FlowDirection {
    TD,
    BT,
    LR,
    RL,
}

impl Default for FlowDirection {
    /// Left-to-right is the Mermaid default for class diagrams.
    fn default() -> Self {
        Self::LR
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeShape {
    Rect,
    Rounded,
    Circle,
    DoubleCircle,
    Diamond,
    Hexagon,
    Stadium,
    Subroutine,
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
    Cylinder,
    HorizontalCylinder,
    UsecaseActor,
    UsecaseEllipse,
    /// Fork/join synchronization bar (state diagrams).
    Bar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeStyle {
    Arrow,
    Line,
    Dotted,
    Thick,
    Invisible,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_dasharray: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_weight: Option<String>,
}

impl NodeStyle {
    pub fn is_empty(&self) -> bool {
        self.fill.is_none()
            && self.stroke.is_none()
            && self.color.is_none()
            && self.stroke_width.is_none()
            && self.stroke_dasharray.is_none()
            && self.font_weight.is_none()
    }
}

/// A `linkStyle` statement: safe visual overrides applied to edges by their
/// zero-based declaration index. An empty index list (`linkStyle default`)
/// applies to every edge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkStyle {
    pub indices: Vec<usize>,
    pub targets_default: bool,
    pub style: NodeStyle,
}

/// An icon tile attached to a node or a container.
///
/// Flowchart syntax has no icon, so the flowchart parser never sets one; a
/// diagram that lowers onto the flowchart layout (architecture) attaches
/// icons to the nodes it synthesizes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Icon {
    /// A named glyph. The renderer resolves the name against its icon table
    /// and draws a placeholder for names it does not know.
    Glyph(String),
    /// Short text painted inside a blank tile (`service id "txt"[title]`).
    Text(Label),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub label: Option<Label>,
    pub shape: NodeShape,
    pub classes: Vec<String>,
    pub styles: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<NodeStyle>,
    /// Icon tile drawn inside the node, above its label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
}

/// Endpoint decoration drawn on one side of an edge.
///
/// `style` still encodes the line pattern plus the implicit default arrowhead;
/// markers override or add decorations such as circles (`o`), crosses (`x`),
/// diamonds (class composition), and hollow triangles (class inheritance).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeMarker {
    /// Filled arrowhead — used explicitly for bidirectional edges and dotted arrows.
    Arrow,
    /// Hollow (open) triangle — class inheritance and realization heads.
    Triangle,
    /// Hollow circle — `o` flowchart endings and class aggregation.
    Circle,
    /// Cross — `x` flowchart endings.
    Cross,
    /// Hollow diamond — class composition owners.
    Diamond,
    /// ER zero-or-one: prong plus circle.
    CrowZeroOne,
    /// ER exactly-one: single prong.
    CrowOne,
    /// ER zero-or-more: three-prong fork.
    CrowMany,
    /// ER one-or-more: prong plus fork.
    CrowOneOrMore,
    RequirementContains,
    RequirementArrow,
    UsecaseOpen,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub style: EdgeStyle,
    pub label: Option<Label>,
    pub min_length: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_marker: Option<EdgeMarker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_marker: Option<EdgeMarker>,
}

impl Edge {
    pub fn new(from: String, to: String, style: EdgeStyle) -> Self {
        Self {
            from,
            to,
            style,
            label: None,
            min_length: 1,
            start_marker: None,
            end_marker: None,
        }
    }

    pub fn with_label(mut self, label: Option<Label>) -> Self {
        self.label = label;
        self
    }

    pub fn with_min_length(mut self, min_length: usize) -> Self {
        self.min_length = min_length.max(1);
        self
    }

    pub fn with_markers(
        mut self,
        start_marker: Option<EdgeMarker>,
        end_marker: Option<EdgeMarker>,
    ) -> Self {
        self.start_marker = start_marker;
        self.end_marker = end_marker;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubgraphWriteScope {
    pub start: usize,
    pub direct: Vec<usize>,
}

/// Preserve the author's TB/TD spelling, even though both mean top-to-bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubgraphDirection {
    TD,
    TB,
    BT,
    LR,
    RL,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subgraph {
    pub title: Label,
    /// Declared container id (`subgraph one [One]` → `one`), when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<SubgraphDirection>,
    pub nodes: Vec<String>,
    pub subgraphs: Vec<Subgraph>,
    // Lexical ownership and order for source writeback, not a layout input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_scope: Option<SubgraphWriteScope>,
    /// Icon tile drawn beside the container title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowchartAst {
    pub direction: FlowDirection,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub subgraphs: Vec<Subgraph>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub link_styles: Vec<LinkStyle>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceAst {
    pub participants: Vec<SequenceParticipant>,
    pub messages: Vec<SequenceMessage>,
    #[serde(default)]
    pub events: Vec<SequenceEvent>,
    /// `box` groups declared in source order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boxes: Vec<SequenceBox>,
}

/// A `box ... end` group framing participants.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceBox {
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub participants: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SequenceParticipantKind {
    Participant,
    Actor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceParticipant {
    pub id: String,
    pub label: Label,
    pub kind: SequenceParticipantKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SequenceMessage {
    pub from: String,
    pub to: String,
    pub label: Label,
    #[serde(default)]
    pub line_style: SequenceMessageLineStyle,
    #[serde(default)]
    pub end_marker: SequenceMessageEnd,
    #[serde(default)]
    pub activate_target: bool,
    #[serde(default)]
    pub deactivate_source: bool,
    /// `<->` / `<-->` links draw arrowheads on both lifelines.
    #[serde(default)]
    pub bidirectional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceMessageLineStyle {
    Solid,
    Dashed,
}

impl Default for SequenceMessageLineStyle {
    fn default() -> Self {
        Self::Solid
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SequenceMessageEnd {
    Arrow,
    Cross,
    /// Open arrowhead used by async `-)` / `--)` messages.
    Open,
    /// No arrowhead: the plain `-?` and `--?` line forms.
    None,
}

impl Default for SequenceMessageEnd {
    fn default() -> Self {
        Self::Arrow
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceNotePlacement {
    LeftOf,
    RightOf,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceBlockKind {
    Rect,
    Loop,
    Alt,
    Opt,
    Par,
    Critical,
    Break,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SequenceBlockDividerKind {
    Else,
    And,
    Option,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SequenceEvent {
    Autonumber {
        #[serde(default = "default_sequence_autonumber_start")]
        start: u32,
        #[serde(default = "default_sequence_autonumber_increment")]
        increment: u32,
    },
    Message { message_index: usize },
    Activation { participant: String, active: bool },
    Note {
        placement: SequenceNotePlacement,
        participants: Vec<String>,
        text: Label,
    },
    BlockStart {
        block: SequenceBlockKind,
        label: Label,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    BlockDivider { divider: SequenceBlockDividerKind, label: Label },
    BlockEnd,
    /// `create participant X` — registers the participant column.
    Create { participant: String },
    /// `destroy X` — terminates the participant lifeline.
    Destroy { participant: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassAst {
    pub classes: Vec<ClassDefinition>,
    pub relations: Vec<ClassRelation>,
    /// `namespace Foo { ... }` containers in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub namespaces: Vec<ClassNamespace>,
    /// Safe per-class style overrides from `style` directives.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<ClassStyleAssignment>,
    /// Optional `direction TB | BT | LR | RL` directive; defaults to LR.
    #[serde(default)]
    pub direction: FlowDirection,
    /// `note for X "t"` / `note left of X "t"` / `note right of X "t"` /
    /// floating `note "t"` declarations, rendered as dashed-linked note boxes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<ClassNote>,
}

/// A class diagram note. `left of` / `right of` placement hints are parsed
/// but not honored by the static layout; the note box is auto-placed and
/// dashed-linked to its target.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassNote {
    /// Class the note attaches to; `None` for a floating note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Sanitized note text; explicit `<br>` breaks are real line breaks.
    pub text: Label,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassNamespace {
    pub id: String,
    pub classes: Vec<String>,
}

/// A `style <Class> <props>` directive scoped to one class.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassStyleAssignment {
    pub class: String,
    pub style: NodeStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassDefinition {
    pub id: String,
    pub label: Label,
    /// Member strings (attributes and methods) rendered inside the class box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Label>,
    /// Classifier annotation such as `<<interface>>` or `<<abstract>>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<Label>,
    /// Enclosing namespace id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
}

/// Relationship kinds from the Mermaid class diagram grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassRelationKind {
    /// `<|--` / `--|>` generalization (solid triangle at the parent).
    Inheritance,
    /// `*--` composition (filled diamond at the owner).
    Composition,
    /// `o--` aggregation (hollow diamond at the owner).
    Aggregation,
    /// `-->` directed association.
    Association,
    /// `--` undirected link.
    Link,
    /// `..>` dependency (dotted arrow).
    Dependency,
    /// `..|>` / `<|..` realization (dotted triangle at the interface).
    Realization,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassRelation {
    /// Tail of the drawn edge (where the line starts).
    pub from: String,
    /// Head of the drawn edge (where the arrow or triangle marker points).
    pub to: String,
    pub kind: ClassRelationKind,
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_cardinality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_cardinality: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatePseudostate {
    Start,
    End,
    /// `<<choice>>` diamond branch point.
    Choice,
    /// `<<fork>>` split bar.
    Fork,
    /// `<<join>>` merge bar.
    Join,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateNode {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pseudostate: Option<StatePseudostate>,
    /// True when this node is a composite state container.
    #[serde(default)]
    pub composite: bool,
    /// Enclosing composite state id for nested declarations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

/// A `note left/right of STATE` annotation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateNote {
    pub target: String,
    pub placement: StateNotePlacement,
    pub text: Label,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateNotePlacement {
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateAst {
    pub states: Vec<StateNode>,
    pub transitions: Vec<StateTransition>,
    #[serde(default)]
    pub direction: FlowDirection,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<StateNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateTransition { pub from: String, pub to: String, pub label: Label }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErCardinality {
    ZeroOrOne,
    ExactlyOne,
    ZeroOrMore,
    OneOrMore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErEntity {
    pub name: Label,
    /// Optional visible title assigned by an entity declaration; name remains the identity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_label: Option<Label>,
    /// Attribute rows rendered inside the entity box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<ErAttribute>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErAttribute {
    pub kind: Label,
    pub name: Label,
    /// Key markers such as PK, FK, UK in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<Label>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErAst {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<FlowDirection>,
    pub entities: Vec<ErEntity>,
    pub relationships: Vec<ErRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErRelationship {
    pub from: Label,
    pub to: Label,
    pub label: Label,
    pub from_cardinality: ErCardinality,
    pub to_cardinality: ErCardinality,
    /// True for `..` non-identifying relationships.
    pub non_identifying: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GanttTaskState {
    Todo,
    Done,
    Active,
    Crit,
}

impl Default for GanttTaskState {
    fn default() -> Self {
        Self::Todo
    }
}

/// Start anchor of a Gantt task: an explicit date or the end of one or more
/// other tasks (`after t1 t2` starts after all listed tasks finish).
/// Duration-only tasks start after their predecessor in document order.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GanttStart {
    Date { date: String },
    Clock { millis: i64 },
    After { task_ids: Vec<String> },
    Previous,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttAst {
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub title: Label,
    pub tasks: Vec<GanttTask>,
    /// Calendar-day scale and clock-independent tick format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub civil_axis_format: Option<String>,
    /// Precise Unix scale; the empty format chooses an appropriate numeric axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_axis_format: Option<String>,
    /// Clock-only schedule, independent of a date or the browser time zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock_axis_format: Option<String>,
    /// Days excluded from working-time calculations (`excludes weekends, ...`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excludes: Vec<GanttExclusion>,
    /// Only affects entries declared by "excludes weekends".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekend_start: Option<GanttWeekendStart>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GanttWeekendStart {
    Friday,
    Saturday,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GanttExclusion {
    /// Both weekend days.
    Weekend,
    /// A single weekday: 0 = Monday … 6 = Sunday.
    Weekday { index: u32 },
    /// An explicit excluded date in ISO form.
    Date { date: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttTask {
    pub section: Label,
    pub label: Label,
    /// Identifier referenced by `after` dependencies; synthesized when absent.
    pub id: String,
    #[serde(default)]
    pub state: GanttTaskState,
    #[serde(default)]
    pub milestone: bool,
    /// A timeline annotation; it participates in scheduling but is not a row.
    #[serde(default, skip_serializing_if = "is_false")]
    pub vertical_marker: bool,
    pub start: GanttStart,
    /// Task length in calendar days; zero for milestones and date-end tasks.
    pub duration_days: f64,
    /// Explicit end date for tasks declared with `start, end` instead of a duration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// End at the first start among these task IDs, never their finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_task_ids: Option<Vec<String>>,
    /// Exact instants alongside the backwards-compatible normalized dates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_start_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_end_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock_end_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PieAst {
    pub title: Label,
    pub slices: Vec<PieSlice>,
    /// `showData` directive: render the slice table alongside the chart.
    #[serde(default)]
    pub show_data: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PieSlice { pub label: Label, pub value: f64 }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserJourneyAst { pub title: Label, pub tasks: Vec<UserJourneyTask> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserJourneyTask { pub section: Label, pub label: Label, pub score: u8, pub actors: Vec<String> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineAst { pub title: Label, pub entries: Vec<TimelineEntry> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry { pub period: Label, pub events: Vec<Label>, #[serde(default, skip_serializing_if = "Label::is_empty")] pub section: Label }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct MindmapAst { pub nodes: Vec<MindmapNode> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindmapNode {
    pub id: String,
    pub label: Label,
    pub parent: Option<String>,
    #[serde(default)]
    pub shape: NodeShape,
    /// FontAwesome icon name from `::icon(fa fa-book)`, normalized to `fa-book`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

impl Default for NodeShape {
    fn default() -> Self {
        Self::Rounded
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementAst {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<FlowDirection>,
    pub requirements: Vec<Requirement>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<RequirementElement>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub styles: std::collections::BTreeMap<String, NodeStyle>,
    pub relationships: Vec<RequirementRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementElement {
    pub name: Label,
    pub element_type: Option<Label>,
    pub doc_ref: Option<Label>,
}
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct Requirement { pub kind: String, pub name: Label, pub id: Option<Label>, pub text: Option<Label>, pub risk: Option<Label>, pub verify_method: Option<Label> }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct RequirementRelationship { pub from: String, pub to: String, pub label: Label }
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub enum GitGraphOrientation {
    #[default]
    LR,
    TB,
    BT,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitGraphAst {
    #[serde(default)]
    pub orientation: GitGraphOrientation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub branches: Vec<String>,
    pub commits: Vec<GitCommit>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCommit {
    pub id: String,
    /// Present only if the same authored name is used on distinct lanes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_id: Option<String>,
    pub branch: String,
    pub tag: Option<String>,
    pub commit_type: Option<String>,
    pub parents: Vec<String>,
    /// An explicit merge may have only one available parent on an empty destination.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_merge: bool,
    /// The copied commit and optional selected merge mainline. Provenance is
    /// not a second parent in the destination branch's history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cherry_pick: Option<GitCherryPick>,
    /// Display-only label (commit id, branch, and tag) normalized to plain
    /// text with `<br>` line breaks. `id` itself stays raw so identity lookups
    /// (duplicate detection, cherry-pick, parent edges) keep matching the
    /// original text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_label: Option<Label>,
}

impl GitCommit {
    pub fn authored_id(&self) -> &str {
        self.display_id.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCherryPick {
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mainline: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C4Ast {
    pub diagram_kind: String,
    pub title: Label,
    pub elements: Vec<C4Element>,
    pub relationships: Vec<C4Relationship>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout_rows: Option<C4LayoutRows>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boundaries: Vec<C4Boundary>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct C4LayoutRows {
    pub shapes: usize,
    pub boundaries: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C4Element {
    pub kind: String,
    pub id: String,
    pub label: Label,
    pub description: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technology: Option<Label>,
    /// Author metadata; tags are not custom visual styles in the pinned dialect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<NodeStyle>,
    /// Enclosing boundary or deployment node id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C4Relationship {
    pub from: String,
    pub to: String,
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technology: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<C4RelationshipAppearance>,
    /// `BiRel` draws arrowheads on both ends.
    #[serde(default)]
    pub bidirectional: bool,
    /// Authored endpoints stay in place; the one arrow points to the source.
    #[serde(default)]
    pub backward: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct C4RelationshipAppearance {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_y: Option<f64>,
}

/// A `System_Boundary` / `Container_Boundary` / `Enterprise_Boundary` /
/// `Deployment_Node` container.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct C4Boundary {
    pub kind: String,
    pub id: String,
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub technology: Option<Label>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Label>,
    /// Ids of elements declared directly inside.
    #[serde(default)]
    pub elements: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boundaries: Vec<C4Boundary>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZenUmlAst {
    pub participants: Vec<String>,
    pub messages: Vec<ZenUmlMessage>,
    /// Source-order event stream driving the sequence layout: one `Message`
    /// event per message plus `BlockStart` / `BlockDivider` / `BlockEnd`
    /// for `if` / `else` / `loop` / `for` / `while` control blocks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<SequenceEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZenUmlMessage {
    pub from: String,
    pub to: String,
    pub label: Label,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XyChartAst {
    pub title: Label,
    /// Categorical labels; empty when the x-axis is numeric.
    pub x_labels: Vec<Label>,
    /// Numeric x-axis: `(min, max)` with an optional axis title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_range: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub x_title: Label,
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub y_title: Label,
    #[serde(default)]
    pub horizontal: bool,
    pub y_min: f64,
    pub y_max: f64,
    pub series: Vec<XySeries>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XySeries {
    pub kind: XySeriesKind,
    pub values: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Label>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point_labels: Vec<Option<Label>>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum XySeriesKind { Bar, Line }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyAst {
    pub nodes: Vec<String>,
    pub links: Vec<SankeyLink>,
    /// `config:` / YAML block `showValues: true` — link values drawn as labels.
    #[serde(default)]
    pub show_values: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SankeyLink {
    pub source: String,
    pub target: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadrantAst {
    pub title: Label,
    pub x_axis: Option<(String, String)>,
    pub y_axis: Option<(String, String)>,
    pub quadrants: [String; 4],
    pub points: Vec<QuadrantPoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<QuadrantOptions>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuadrantOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_height: Option<u32>,
    #[serde(default)]
    pub quadrant_text_fills: [Option<String>; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuadrantPoint {
    pub label: Label,
    pub x: f64,
    pub y: f64,
    /// Direct `radius:` style in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// Direct `color:` fill; safe hexadecimal value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
    /// Direct `stroke-color:`; safe hexadecimal value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_color: Option<String>,
    /// Direct `stroke-width:` in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureAst {
    pub services: Vec<ArchitectureService>,
    pub relationships: Vec<ArchitectureRelationship>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<ArchitectureGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub junctions: Vec<ArchitectureJunction>,
    /// `align row|column <ids...>` hints in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alignments: Vec<ArchitectureAlignment>,
    /// The `title <text>` directive, last declaration wins. Mermaid keeps it as
    /// diagram metadata without drawing it; `accTitle:` is separate and is
    /// captured by the shared accessibility pass.
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub title: Label,
}

/// One `align row <ids...>` / `align column <ids...>` statement.
///
/// The delegated flowchart layout cannot enforce row/column grouping, so the
/// hint is recorded for consumers and reported as a non-blocking warning
/// instead of being silently discarded.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureAlignment {
    pub direction: ArchitectureAlignmentDirection,
    pub members: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchitectureAlignmentDirection {
    Row,
    Column,
}

/// A `service <id>(<icon>)[<title>] in <group>` declaration.
///
/// Mermaid's grammar takes exactly one of an icon identifier (`(<icon>)`) or
/// icon text (`"<text>"`); the title and the group are both optional. The
/// caption stays in `label` (empty for an untitled service) so the layout node
/// contract is unchanged.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureService {
    pub id: String,
    /// `id(<icon>)` glyph identifier, when the service names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// `id "<text>"[<title>]`: short text painted in a blank icon tile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_text: Option<Label>,
    /// `[<title>]` caption; empty for an untitled service.
    pub label: Label,
    /// Enclosing group id when declared with `in <group>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// A `group <id>(<icon>)[<label>] in <parent>` container.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureGroup {
    pub id: String,
    /// `id(<icon>)` glyph identifier, when the group names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Group caption; empty for an untitled group.
    pub label: Label,
    /// Enclosing group id when declared with `in <parent>`. The parent must be
    /// declared earlier, so nesting can never form a cycle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// A `junction <id>` node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureJunction {
    pub id: String,
    /// Enclosing group id when declared with `in <group>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// One `id{group}?:<port> <arrow> <port>:id{group}?` relationship.
///
/// The arrow is `--`, `-->`, `<--`, or `<-->`, or the same forms with a title
/// between the first dashes (`-[uses]->`). A `{group}` on an end asks for the
/// line to start or stop at the border of the enclosing group instead of the
/// service.
pub struct ArchitectureRelationship {
    pub from: String,
    pub to: String,
    pub arrow_at_target: bool,
    /// `<-->` draws arrowheads on both ends.
    #[serde(default)]
    pub arrow_at_source: bool,
    /// `-[<title>]->` text drawn on the line; empty for an untitled one.
    #[serde(default, skip_serializing_if = "Label::is_empty")]
    pub title: Label,
    /// `from{group}:<port>`: the line starts at the enclosing group's border.
    #[serde(default, skip_serializing_if = "is_false")]
    pub from_group: bool,
    /// `<port>:to{group}`: the line ends at the enclosing group's border.
    #[serde(default, skip_serializing_if = "is_false")]
    pub to_group: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockAst {
    pub columns: usize,
    pub blocks: Vec<Block>,
    pub relationships: Vec<BlockRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    /// Absent for legacy/plain cells and composites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<NodeShape>,
    pub label: Label,
    pub span: usize,
    pub row: usize,
    pub column: usize,
    /// Nested grid cells for a composite block (`block:id ... end`); empty for
    /// leaf cells and space cells.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Block>,
    /// Column count of a composite block's nested grid; 0 for leaf cells.
    #[serde(default, skip_serializing_if = "is_zero_usize")]
    pub columns: usize,
}

fn is_zero_usize(value: &usize) -> bool {
    *value == 0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockRelationship {
    pub from: String,
    pub to: String,
    pub arrow_at_target: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanAst {
    pub columns: Vec<KanbanColumn>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanColumn {
    pub id: String,
    pub label: Label,
    pub tasks: Vec<KanbanTask>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KanbanTask {
    pub id: String,
    pub label: Label,
    /// Ticket id from `@{ ticket: ... }` metadata, rendered on the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    /// `@{ assigned: bob }` and `@{ priority: high }` combine into one
    /// subtitle line (`@bob · !high`) rendered under the label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<Label>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapAst {
    pub nodes: Vec<TreemapNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<TreemapOptions>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TreemapOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diagram_padding: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_format: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub forest: bool,
}

impl TreemapOptions {
    pub fn is_empty(&self) -> bool {
        self.diagram_padding.is_none() && self.value_format.is_none() && !self.forest
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreemapNode {
  pub label: Label,
  pub value: Option<f64>,
  pub parent: Option<String>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub style: Option<NodeStyle>,
}

/// Graticule ring shape behind the radar web.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarGraticule {
    Circle,
    Polygon,
}

impl Default for RadarGraticule {
    fn default() -> Self {
        RadarGraticule::Circle
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarAst {
    pub title: Label,
    pub axes: Vec<RadarAxis>,
    pub curves: Vec<RadarCurve>,
    pub min: f64,
    pub max: f64,
    /// `graticule circle|polygon` ring shape; defaults to circle.
    #[serde(default)]
    pub graticule: RadarGraticule,
    /// Number of graticule rings (`ticks N`); defaults to Mermaid's five.
    #[serde(default = "default_radar_ticks")]
    pub ticks: u32,
    #[serde(default = "default_radar_legend")]
    pub show_legend: bool,
}

fn default_radar_legend() -> bool { true }

pub(crate) fn default_radar_ticks() -> u32 {
    5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarAxis {
    pub id: String,
    pub label: Label,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadarCurve {
    pub id: String,
    pub label: Label,
    pub values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketAst {
    pub title: Label,
    pub fields: Vec<PacketField>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<PacketOptions>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketOptions {
    pub bits_per_row: u32,
    pub descending: bool,
    pub show_bits: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_byte_color: Option<String>,
}
impl Default for PacketOptions {
    fn default() -> Self { Self { bits_per_row: 32, descending: false, show_bits: true, start_byte_color: None } }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketField {
    pub start: u32,
    pub end: u32,
    pub label: Label,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennAst { pub title: Label, pub sets: Vec<VennSet>, pub unions: Vec<VennUnion> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennSet {
    pub id: String,
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<VennAnnotation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennUnion {
    pub sets: Vec<String>,
    pub label: Label,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<VennAnnotation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VennAnnotation {
    pub id: String,
    pub label: Label,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwimlaneAst { pub direction: FlowDirection, pub lanes: Vec<Swimlane>, pub nodes: Vec<Node>, pub edges: Vec<Edge> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Swimlane { pub id: String, pub label: Label, pub nodes: Vec<String> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IshikawaAst { pub effect: Label, pub causes: Vec<IshikawaCause> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IshikawaCause { pub label: Label, pub parent: Option<String>, pub depth: usize }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventModelingAst { pub frames: Vec<EventFrame> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventFrame { pub id: String, pub entity_type: String, pub entity: Label, pub reset: bool }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyAst {
    pub title: Label,
    pub components: Vec<WardleyComponent>,
    pub dependencies: Vec<WardleyDependency>,
    /// `evolve X 0.85 [label]` directives: the component moves along the
    /// evolution axis to the target coordinate (dashed arrow from its
    /// current position), label optional.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evolutions: Vec<WardleyEvolution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<WardleyNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyNote {
    pub text: Label,
    pub x: f64,
    pub y: f64,
}

/// One `evolve` directive. Target visibility stays at the component's y.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyEvolution {
    /// Declared component id; validated after the loop like class notes.
    pub component: String,
    /// Evolution-axis target in [0, 1].
    pub x: f64,
    /// Optional `Evolved Label` text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyComponent {
    pub id: String,
    pub label: Label,
    pub x: f64,
    pub y: f64,
    pub anchor: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_offset: Option<WardleyLabelOffset>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WardleyLabelOffset {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardleyDependency {
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<WardleyLinkKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WardleyLinkKind {
    Dependency,
    Dashed,
    Flow,
    ReverseFlow,
    BidirectionalFlow,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinAst { pub title: Label, pub domains: Vec<CynefinDomain>, pub transitions: Vec<CynefinTransition> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinDomain { pub id: String, pub items: Vec<Label> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CynefinTransition { pub from: String, pub to: String, pub label: Label }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsecaseAst {
    pub direction: FlowDirection,
    pub nodes: Vec<UsecaseNode>,
    pub boundaries: Vec<UsecaseBoundary>,
    pub relationships: Vec<UsecaseRelation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsecaseNodeKind { Actor, Ellipse, Rectangle }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsecaseNode {
    pub id: String,
    pub label: Label,
    pub kind: UsecaseNodeKind,
    pub boundary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adornment: Option<UsecaseAdornment>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsecaseAdornment {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hollow: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub business: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stereotype: Option<Label>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsecaseBoundary { pub id: String, pub label: Label }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsecaseRelationKind { Association, Include, Extend, Generalization }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsecaseRelation {
    pub from: String,
    pub to: String,
    pub kind: UsecaseRelationKind,
    pub label: Option<Label>,
    pub start_marker: Option<EdgeMarker>,
    pub end_marker: Option<EdgeMarker>,
    pub min_length: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryTreeAst {
    pub title: Option<Label>,
    pub rows: Vec<DirectoryTreeRow>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectoryTreeIcon { File, Folder, None }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryTreeRow {
    pub label: Label,
    pub parent: Option<usize>,
    pub directory: bool,
    pub description: Option<Label>,
    pub highlight: bool,
    pub icon: Option<DirectoryTreeIcon>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadAst {
    pub title: Label,
    pub rules: Vec<RailroadRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadRule {
    pub name: String,
    pub alternatives: Vec<Vec<RailroadAtom>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailroadAtomKind {
    Terminal,
    Reference,
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailroadQuantifier {
    Optional,
    OneOrMore,
    ZeroOrMore,
}

impl RailroadQuantifier {
    pub const SIDE_PADDING: usize = 16;

    pub fn bypasses(self) -> bool {
        matches!(self, Self::Optional | Self::ZeroOrMore)
    }

    pub fn repeats(self) -> bool {
        matches!(self, Self::OneOrMore | Self::ZeroOrMore)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadAtom {
    pub kind: RailroadAtomKind,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantifier: Option<RailroadQuantifier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<Vec<RailroadAtom>>,
}

impl RailroadAtom {
    pub const GAP: usize = 16;
    pub const GROUP_PADDING: usize = 24;

    pub fn side_padding(&self) -> usize {
        self.quantifier.map_or(0, |_| RailroadQuantifier::SIDE_PADDING)
    }

    pub fn caption(&self) -> String {
        if self.value.is_empty() {
            return "ε".to_string();
        }
        let whitespace = self.value.chars().all(char::is_whitespace);
        self.value.chars().map(|ch| match ch {
            ' ' if whitespace => '␠',
            '\t' => '⇥',
            '\n' | '\r' => '⏎',
            other => other,
        }).collect()
    }

    pub fn track_width(&self) -> usize {
        if matches!(self.kind, RailroadAtomKind::Group) {
            return self.alternatives.iter().map(|track| Self::sequence_width(track)).max().unwrap_or(0)
                + 2 * Self::GROUP_PADDING;
        }
        let text = self.caption().chars().map(|ch| if ch.is_ascii() { 9 } else { 14 }).sum::<usize>();
        (text + 24).max(42)
    }

    pub fn sequence_width(track: &[Self]) -> usize {
        track.iter().map(|atom| atom.track_width() + 2 * atom.side_padding()).sum::<usize>()
            + track.len().saturating_sub(1) * Self::GAP
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum DiagramAst {
    Flowchart(FlowchartAst),
    Sequence(SequenceAst),
    Class(ClassAst),
    State(StateAst),
    Er(ErAst),
    Gantt(GanttAst),
    Pie(PieAst),
    UserJourney(UserJourneyAst),
    Timeline(TimelineAst),
    Mindmap(MindmapAst),
    Treeview(MindmapAst),
    DirectoryTree(DirectoryTreeAst),
    Requirement(RequirementAst),
    Usecase(UsecaseAst),
    GitGraph(GitGraphAst),
    C4(C4Ast),
    ZenUml(ZenUmlAst),
    XyChart(XyChartAst),
    Sankey(SankeyAst),
    Quadrant(QuadrantAst),
    Architecture(ArchitectureAst),
    Block(BlockAst),
    Kanban(KanbanAst),
    Treemap(TreemapAst),
    Radar(RadarAst),
    Packet(PacketAst),
    Venn(VennAst),
    Swimlanes(SwimlaneAst),
    Ishikawa(IshikawaAst),
    EventModeling(EventModelingAst),
    Wardley(WardleyAst),
    Cynefin(CynefinAst),
    Railroad(RailroadAst),
}

fn default_sequence_autonumber_start() -> u32 {
    1
}

fn default_sequence_autonumber_increment() -> u32 {
    1
}
