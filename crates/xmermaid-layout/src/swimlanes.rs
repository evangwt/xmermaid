use crate::types::{Bounds, Dimensions, EdgeStyle, LayoutConfig, LayoutEdge, LayoutNode, LayoutResult, NodeShape, Point, SwimlaneLaneLayout, SwimlaneLayout};
use xmermaid_parser::ast::SwimlaneAst;
use xmermaid_parser::Label;

const HEADER_HEIGHT: f64 = 34.0;
const LANE_HEIGHT: f64 = 146.0;
const LANE_GAP: f64 = 18.0;
const NODE_FONT_SIZE: f64 = 14.0;
const NODE_LINE_HEIGHT: f64 = 19.0;
const NODE_H_PAD: f64 = 32.0;
const NODE_V_PAD: f64 = 24.0;
const LANE_VERTICAL_MARGIN: f64 = 58.0;

pub fn layout(diagram: &SwimlaneAst, config: &LayoutConfig) -> LayoutResult {
    struct SizedNode {
        id: String,
        label: Label,
        label_lines: Vec<String>,
        width: f64,
        height: f64,
    }

    let mut sized_lanes: Vec<(Vec<SizedNode>, f64, f64)> = Vec::with_capacity(diagram.lanes.len());
    let mut lane_width: f64 = 460.0;
    for lane in &diagram.lanes {
        let mut row_nodes = Vec::with_capacity(lane.nodes.len());
        let mut row_width = config.padding * 2.0;
        let mut max_node_height = config.node_height;
        for (index, id) in lane.nodes.iter().enumerate() {
            let ast_node = diagram.nodes.iter().find(|node| node.id == *id).expect("lane node exists");
            let label = ast_node.label.clone().unwrap_or_else(|| Label::sanitize(id));
            let label_lines = crate::flowchart::wrap_label(label.as_str());
            let (est_w, est_h) = crate::flowchart::label_size(
                &label_lines,
                NODE_FONT_SIZE,
                NODE_LINE_HEIGHT,
                NODE_H_PAD,
                NODE_V_PAD,
            );
            // Monospace/system UI fonts in browser SVG run slightly wider than proportional glyph metrics.
            let width = (est_w * 1.15).ceil().max(config.node_width);
            let height = est_h.ceil().max(config.node_height);
            if index > 0 {
                row_width += config.h_spacing;
            }
            row_width += width;
            max_node_height = max_node_height.max(height);
            row_nodes.push(SizedNode {
                id: id.clone(),
                label,
                label_lines,
                width,
                height,
            });
        }
        let lane_height = (HEADER_HEIGHT + max_node_height + LANE_VERTICAL_MARGIN).max(LANE_HEIGHT);
        lane_width = lane_width.max(row_width);
        sized_lanes.push((row_nodes, row_width, lane_height));
    }

    let mut nodes = Vec::new();
    let mut lanes = Vec::new();
    let mut cursor_y = config.padding;
    for (lane_index, (lane, (row_nodes, _row_width, lane_height))) in diagram.lanes.iter().zip(sized_lanes).enumerate() {
        if lane_index > 0 {
            cursor_y += LANE_GAP;
        }
        let y = cursor_y;
        lanes.push(SwimlaneLaneLayout {
            id: lane.id.clone(),
            label: lane.label.clone(),
            bounds: Bounds { x: config.padding, y, width: lane_width, height: lane_height },
        });
        let mut cursor_x = config.padding * 2.0;
        for sized in row_nodes {
            let center = Point {
                x: cursor_x + sized.width / 2.0,
                y: y + HEADER_HEIGHT + (lane_height - HEADER_HEIGHT) / 2.0,
            };
            cursor_x += sized.width + config.h_spacing;
            nodes.push(LayoutNode {
                hidden: false,
                id: sized.id,
                center,
                bounds: Bounds::from_center(center, sized.width, sized.height),
                shape: NodeShape::RoundedRect,
                label: sized.label,
                label_lines: sized.label_lines,
                style: None,
                icon: None,
                usecase: None,
            });
        }
        cursor_y += lane_height;
    }
    let edges = diagram.edges.iter().filter_map(|edge| {
        let source = nodes.iter().find(|node| node.id == edge.from)?;
        let target = nodes.iter().find(|node| node.id == edge.to)?;
        Some(LayoutEdge { from: edge.from.clone(), to: edge.to.clone(), waypoints: vec![source.center, target.center], label: edge.label.clone(), label_lines: None, label_position: None, style: EdgeStyle::Arrow, source_boundary: None, target_boundary: None, path_end: None, final_tangent_angle: None, label_anchor: None, source_group: false, target_group: false, geometry_version: 1,
c4_label_color: None, c4_label_offset: None, c4_slide_label: false, stroke_color: None, stroke_width: None, stroke_dasharray: None, start_marker: None, end_marker: None,
})
    }).collect();
    let direction = match diagram.direction { xmermaid_parser::ast::FlowDirection::TD => crate::types::FlowDirection::TB, xmermaid_parser::ast::FlowDirection::BT => crate::types::FlowDirection::BT, xmermaid_parser::ast::FlowDirection::LR => crate::types::FlowDirection::LR, xmermaid_parser::ast::FlowDirection::RL => crate::types::FlowDirection::RL };
    let total_height = if diagram.lanes.is_empty() {
        config.padding * 2.0
    } else {
        cursor_y + config.padding
    };
    LayoutResult { gantt_timeline: None, subgraph_boxes: Vec::new(), pie_show_data: false, nodes, edges, dimensions: Dimensions { width: lane_width + config.padding * 2.0, height: total_height }, pie_slices: vec![], xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: Some(SwimlaneLayout { direction, lanes }), sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None, pie_title: None }
}
