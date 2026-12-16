use crate::types::{Bounds, Dimensions, LayoutConfig, LayoutResult, Point};
use serde::{Deserialize, Serialize};
use xmermaid_parser::{Label, RailroadAst, RailroadAtom, RailroadAtomKind, RailroadQuantifier};

const GROUP_JOIN_INSET: f64 = 12.0;
const TRACK_STEP: f64 = 42.0;
const ATOM_HEIGHT: f64 = 27.0;
const VARIATION_CLEARANCE: f64 = 16.0;
const VARIATION_OFFSET: f64 = 28.0;

#[derive(Clone, Copy, Default)]
struct Span {
    above: f64,
    below: f64,
}

fn span_of_track(track: &[RailroadAtom]) -> Span {
    track.iter().fold(Span::default(), |span, atom| {
        let inner = arrange_rows(&atom.alternatives).1;
        let above = if atom.quantifier.is_some_and(RailroadQuantifier::bypasses) { VARIATION_CLEARANCE } else { 0.0 };
        let below = if atom.quantifier.is_some_and(RailroadQuantifier::repeats) { VARIATION_CLEARANCE } else { 0.0 };
        Span { above: span.above.max(inner.above + above), below: span.below.max(inner.below + below) }
    })
}

fn arrange_rows(alternatives: &[Vec<RailroadAtom>]) -> (Vec<f64>, Span) {
    let mut rows = Vec::with_capacity(alternatives.len());
    let (mut extent, mut tail) = (Span::default(), 0.0);
    for (i, track) in alternatives.iter().enumerate() {
        let span = span_of_track(track);
        let base = if i == 0 { extent.above = span.above; 0.0 } else { tail + TRACK_STEP + span.above };
        tail = base + span.below;
        rows.push(base);
    }
    extent.below = tail;
    (rows, extent)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RailroadRouteKind {
    Bypass,
    Repeat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadRouteLayout {
    pub kind: RailroadRouteKind,
    pub start: Point,
    pub finish: Point,
    pub rail_y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadTokenLayout {
    pub kind: RailroadAtomKind,
    pub value: String,
    pub caption: String,
    pub bounds: Bounds,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantifier: Option<RailroadQuantifier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<RailroadRouteLayout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<RailroadGroupLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadTrackLayout {
    pub y: f64,
    pub tokens: Vec<RailroadTokenLayout>,
    pub rails: Vec<[Point; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadGroupLayout {
    pub entry: Point,
    pub exit: Point,
    pub split_x: f64,
    pub join_x: f64,
    pub alternatives: Vec<RailroadTrackLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadRuleLayout {
    pub name: String,
    pub heading: Point,
    pub start: Point,
    pub finish: Point,
    pub split_x: f64,
    pub join_x: f64,
    pub alternatives: Vec<RailroadTrackLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RailroadLayout {
    pub title: Label,
    pub title_at: Point,
    pub rules: Vec<RailroadRuleLayout>,
}

fn layout_track(track: &[RailroadAtom], split_x: f64, first_x: f64, join_x: f64, y: f64) -> RailroadTrackLayout {
    let mut at = first_x;
    let mut previous = split_x;
    let mut rails = Vec::with_capacity(track.len() + 1);
    let tokens = track.iter().map(|atom| {
        let width = atom.track_width() as f64;
        let side = atom.side_padding() as f64;
        let left = Point { x: at, y };
        let right = Point { x: at + width + 2.0 * side, y };
        let x = at + side;
        let (rows, inner) = arrange_rows(&atom.alternatives);
        let bounds = Bounds { x, y: y - ATOM_HEIGHT / 2.0 - inner.above,
            width, height: ATOM_HEIGHT + inner.above + inner.below };
        rails.push([Point { x: previous, y }, Point { x, y }]);
        previous = x + width;
        at = right.x + RailroadAtom::GAP as f64;
        let mut routes = Vec::new();
        if let Some(quantifier) = atom.quantifier {
            if quantifier.bypasses() {
                routes.push(RailroadRouteLayout { kind: RailroadRouteKind::Bypass,
                    start: left, finish: right, rail_y: y - VARIATION_OFFSET - inner.above });
            }
            if quantifier.repeats() {
                routes.push(RailroadRouteLayout { kind: RailroadRouteKind::Repeat,
                    start: right, finish: left, rail_y: y + VARIATION_OFFSET + inner.below });
            }
        }
        let group = matches!(atom.kind, RailroadAtomKind::Group).then(|| {
            let split_x = x + GROUP_JOIN_INSET;
            let join_x = x + width - GROUP_JOIN_INSET;
            let first_x = x + RailroadAtom::GROUP_PADDING as f64;
            RailroadGroupLayout {
                entry: Point { x, y }, exit: Point { x: x + width, y }, split_x, join_x,
                alternatives: atom.alternatives.iter().zip(rows).map(|(lane, dy)| layout_track(lane, split_x, first_x, join_x, y + dy)).collect(),
            }
        });
        RailroadTokenLayout { kind: atom.kind, value: atom.value.clone(),
            caption: if group.is_some() { String::new() } else { atom.caption() },
            bounds, quantifier: atom.quantifier, routes, group }
    }).collect();
    rails.push([Point { x: previous, y }, Point { x: join_x, y }]);
    RailroadTrackLayout { y, tokens, rails }
}

pub(crate) fn layout(diagram: &RailroadAst, config: &LayoutConfig) -> LayoutResult {
    let pad = config.padding.clamp(20.0, 80.0);
    let start_x = pad;
    let split_x = start_x + 25.0;
    let first_x = split_x + 36.0;
    let title_at = Point { x: start_x, y: pad };
    let mut y = pad + if diagram.title.is_empty() { 0.0 } else { 40.0 };
    let mut rightmost: f64 = 300.0;
    let rules = diagram.rules.iter().map(|rule| {
        let heading = Point { x: start_x, y };
        y += 28.0;
        let (rows, extent) = arrange_rows(&rule.alternatives);
        let longest = rule.alternatives.iter().map(|track| RailroadAtom::sequence_width(track)).max().unwrap_or(0) as f64;
        let join_x = first_x + longest + 36.0;
        y += extent.above;
        let start = Point { x: start_x, y };
        let finish = Point { x: join_x + 25.0, y };
        rightmost = rightmost.max(finish.x + 12.0).max(start_x + rule.name.chars().count() as f64 * 14.0);
        let alternatives = rule.alternatives.iter().zip(rows)
            .map(|(track, dy)| layout_track(track, split_x, first_x, join_x, y + dy)).collect();
        y += extent.below + TRACK_STEP + 19.0;
        RailroadRuleLayout { name: rule.name.clone(), heading, start, finish, split_x, join_x, alternatives }
    }).collect();
    let title_edge = title_at.x + diagram.title.chars().count() as f64 * 20.0;
    LayoutResult {
        railroad: Some(RailroadLayout { title: diagram.title.clone(), title_at, rules }),
        nodes: vec![], edges: vec![], dimensions: Dimensions { width: rightmost.max(title_edge) + pad, height: y + pad - 26.0 },
        gantt_timeline: None, subgraph_boxes: vec![], pie_slices: vec![], pie_title: None, pie_show_data: false,
        xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None, treemap: None,
        radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None,
        cynefin: None, directory_tree: None, git_graph: None,
    }
}
