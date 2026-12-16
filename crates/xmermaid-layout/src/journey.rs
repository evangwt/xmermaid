
use crate::types::{Bounds, Dimensions, EdgeStyle, LayoutConfig, LayoutEdge, LayoutNode, LayoutResult, NodeShape, Point};
use xmermaid_parser::{ast::UserJourneyAst, Label};

const CARD_WIDTH: f64 = 152.0;
const GAP_X: f64 = 32.0;
const GAP_Y: f64 = 26.0;
const LINE_HEIGHT: f64 = 15.0;

pub fn layout(journey: &UserJourneyAst, config: &LayoutConfig) -> LayoutResult {
    let columns = journey.tasks.len().clamp(1, 2);
    let width = config.padding * 2.0 + columns as f64 * CARD_WIDTH + (columns - 1) as f64 * GAP_X;
    let title_lines = if journey.title.is_empty() { Vec::new() } else { wrap(journey.title.as_str(), width - 32.0, 8.5, 14.0) };
    let header = if title_lines.is_empty() { 0.0 } else { (title_lines.len().saturating_sub(1) as f64 * 17.0).max(12.0) };
    let labels = journey.tasks.iter().enumerate().map(|(i, task)| {
        let heading = Label::join(&[Label::sanitize(&format!("{:02} ·", i + 1)), task.label.clone()], " ");
        let score = Label::sanitize(&format!("{}/5", task.score));
        let section_score = if task.section.is_empty() { score } else { Label::join(&[task.section.clone(), score], " · ") };
        let mut fragments = vec![heading, section_score];
        if !task.actors.is_empty() { fragments.push(Label::sanitize(&task.actors.join(", "))); }
        let label = Label::join(&fragments, "\n");
        let lines = wrap(label.as_str(), CARD_WIDTH - 24.0, 7.5, 12.5);
        (label, lines)
    }).collect::<Vec<_>>();

    let mut nodes = Vec::with_capacity(labels.len());
    let mut top = config.padding + header;
    for (row, batch) in labels.chunks(columns).enumerate() {
        let height = batch.iter().map(|(_,lines)| lines.len()).max().unwrap_or(0) as f64 * LINE_HEIGHT + 15.0;
        for (item, (label, lines)) in batch.iter().enumerate() {
            // The arrow can turn down in the same column instead of cutting
            // diagonally across labels; the numbers keep the order explicit.
            let col = if row % 2 == 0 { item } else { columns - 1 - item };
            let center = Point {
                x: config.padding + CARD_WIDTH / 2.0 + col as f64 * (CARD_WIDTH + GAP_X),
                y: top + height / 2.0,
            };
            nodes.push(LayoutNode {
                id: format!("journey-{}", row * columns + item), hidden: false, center,
                bounds: Bounds::from_center(center, CARD_WIDTH, height),
                label: label.clone(), label_lines: lines.clone(), shape: NodeShape::RoundedRect,
                style: None, icon: None, usecase: None,
            });
        }
        top += height + GAP_Y;
    }

    let edges = nodes.windows(2).map(|link| {
        let a = &link[0];
        let b = &link[1];
        let (source, target) = if (a.center.x - b.center.x).abs() < f64::EPSILON {
            (Point { x: a.center.x, y: a.bounds.y + a.bounds.height }, Point { x: b.center.x, y: b.bounds.y })
        } else if a.center.x < b.center.x {
            (Point { x: a.bounds.x + a.bounds.width, y: a.center.y }, Point { x: b.bounds.x, y: b.center.y })
        } else {
            (Point { x: a.bounds.x, y: a.center.y }, Point { x: b.bounds.x + b.bounds.width, y: b.center.y })
        };
        LayoutEdge {
            from: a.id.clone(), to: b.id.clone(), waypoints: vec![source, target],
            label: None, label_lines: None, label_position: None, style: EdgeStyle::Arrow,
            source_boundary: Some(source), target_boundary: Some(target),
            path_end: None, final_tangent_angle: None, label_anchor: None,
            source_group: false, target_group: false, geometry_version: 1,
            start_marker: None, end_marker: None, c4_label_color: None, c4_label_offset: None, c4_slide_label: false, stroke_color: None, stroke_width: None,
            stroke_dasharray: None,
        }
    }).collect();

    LayoutResult {
        nodes, edges, dimensions: Dimensions { width, height: top - GAP_Y + config.padding },
        pie_title: if title_lines.is_empty() { None } else { Some(Label::sanitize(&title_lines.join("\n"))) },
        pie_show_data: false, pie_slices: vec![], subgraph_boxes: vec![], gantt_timeline: None,
        xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None,
        kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None,
        sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}

fn wrap(text: &str, max_width: f64, latin: f64, wide: f64) -> Vec<String> {
    let weight = |c: char| if c.is_ascii() || c == '·' { latin } else { wide };
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut row = String::new();
        let mut width = 0.0;
        for c in paragraph.chars() {
            if !row.is_empty() && width + weight(c) > max_width {
                let split = row.rfind(' ').map_or(row.len(), |i| if i == 0 { row.len() } else { i + 1 });
                let tail = row.split_off(split);
                lines.push(row);
                row = tail;
                width = row.chars().map(weight).sum();
            }
            row.push(c);
            width += weight(c);
        }
        lines.push(row);
    }
    lines
}

