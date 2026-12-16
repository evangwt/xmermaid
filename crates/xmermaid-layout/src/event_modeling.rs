use crate::flowchart::label_size;
use crate::types::{Bounds, Dimensions, EdgeStyle, LayoutConfig, LayoutEdge, LayoutNode, LayoutResult, NodeShape, Point, SwimlaneLaneLayout, SwimlaneLayout};
use xmermaid_parser::ast::{EventFrame, EventModelingAst};
use xmermaid_parser::Label;

const HEADER_HEIGHT: f64 = 34.0;
const LANE_HEIGHT: f64 = 116.0;
const LANE_GAP: f64 = 16.0;

const LANES: [(&str, &str); 3] = [
    ("automation", "UI / Automation"),
    ("command-readmodel", "Command / Read Model"),
    ("events", "Events"),
];

fn lane_index(frame: &EventFrame) -> usize {
    match frame.entity_type.as_str() {
        "ui" | "pcr" => 0,
        "cmd" | "rmo" => 1,
        "evt" => 2,
        _ => unreachable!("Event Modeling parser normalizes frame entity types"),
    }
}

pub fn layout(diagram: &EventModelingAst, config: &LayoutConfig) -> LayoutResult {
    let column_width = config.node_width + config.h_spacing * 0.65;
    let mut added_width = 0.0;
    let frames = diagram.frames.iter().enumerate().map(|(index, frame)| {
        let label = Label::join(&[Label::sanitize(&format!("{} ·", frame.id)), frame.entity.clone()], " ");
        let lines = label.lines().map(str::to_owned).collect::<Vec<_>>();
        // Live can use a monospace theme. Reserve the larger of its glyph advance
        // and the proportional estimate so labels never depend on adjacent lanes.
        let proportional = label_size(&lines, 14.0, 18.0, 0.0, 0.0).0;
        let mono = lines.iter().map(|line| {
            line.chars().map(|c| if c.is_ascii() || c == '·' { 7.5 } else { 13.5 }).sum::<f64>()
        }).fold(0.0, f64::max);
        let width = config.node_width.max((proportional.max(mono) + 18.0).ceil());
        let x = config.padding * 2.0 + index as f64 * column_width + added_width + width / 2.0;
        added_width += width - config.node_width;
        (frame, label, lines, width, x)
    }).collect::<Vec<_>>();
    let lane_width = (diagram.frames.len() as f64 * column_width + added_width + config.padding * 2.0).max(520.0);
    let mut lanes = Vec::with_capacity(LANES.len());
    for (index, (id, label)) in LANES.iter().enumerate() {
        lanes.push(SwimlaneLaneLayout {
            id: (*id).to_string(),
            label: Label::sanitize(label),
            bounds: Bounds { x: config.padding, y: config.padding + index as f64 * (LANE_HEIGHT + LANE_GAP), width: lane_width, height: LANE_HEIGHT },
        });
    }

    let nodes = frames.into_iter().map(|(frame, label, label_lines, width, x)| {
        let lane = &lanes[lane_index(frame)];
        let center = Point {
            x,
            y: lane.bounds.y + HEADER_HEIGHT + (LANE_HEIGHT - HEADER_HEIGHT) / 2.0,
        };
        LayoutNode {
            hidden: false,
            id: format!("frame-{}", frame.id),
            center,
            bounds: Bounds::from_center(center, width, config.node_height),
            shape: NodeShape::RoundedRect,
            label,
            label_lines,
            style: None,
            icon: None, usecase: None,
        }
    }).collect::<Vec<_>>();

    let edges = (1..diagram.frames.len()).filter_map(|index| {
        let current = &diagram.frames[index];
        if current.reset {
            return None;
        }
        let source = &nodes[index - 1];
        let target = &nodes[index];
        Some(LayoutEdge {
            from: source.id.clone(), to: target.id.clone(), waypoints: vec![source.center, target.center],
            label: None, label_lines: None, label_position: None, style: EdgeStyle::Arrow,
            source_boundary: None, target_boundary: None, path_end: None, final_tangent_angle: None,
            label_anchor: None, source_group: false, target_group: false, geometry_version: 1,
start_marker: None, end_marker: None,
            c4_label_color: None, c4_label_offset: None, c4_slide_label: false, stroke_color: None,
            stroke_width: None,
            stroke_dasharray: None,
})
    }).collect();

    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes,
        edges,
        dimensions: Dimensions { width: lane_width + config.padding * 2.0, height: LANES.len() as f64 * LANE_HEIGHT + (LANES.len() - 1) as f64 * LANE_GAP + config.padding * 2.0 },
        pie_slices: vec![], xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None,
        treemap: None, radar: None, packet: None, venn: None,
        swimlanes: Some(SwimlaneLayout { direction: crate::types::FlowDirection::LR, lanes }), sequence: None,
        ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}
