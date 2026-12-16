use std::collections::HashMap;

use crate::flowchart::label_size;
use crate::types::{
    Bounds, Dimensions, LayoutConfig, LayoutResult, SankeyLayout, SankeyLink, SankeyNode,
};
use xmermaid_parser::ast::SankeyAst;

const CHART_WIDTH: f64 = 720.0;
const CHART_HEIGHT: f64 = 400.0;
const NODE_WIDTH: f64 = 18.0;
const NODE_GAP: f64 = 16.0;
const CHART_TOP: f64 = 30.0;
const CHART_BOTTOM: f64 = 30.0;
const MIN_FLOW_BAND: f64 = 128.0;
const CAPTION_PAD: f64 = 8.0;

pub fn layout(chart: &SankeyAst, config: &LayoutConfig) -> LayoutResult {
    let index_by_id = chart.nodes.iter().enumerate().map(|(index, id)| (id.as_str(), index)).collect::<HashMap<_, _>>();
    let mut columns = vec![0_usize; chart.nodes.len()];
    for _ in 0..chart.nodes.len() {
        let mut changed = false;
        for link in &chart.links {
            let source = index_by_id[link.source.as_str()];
            let target = index_by_id[link.target.as_str()];
            let next = columns[source] + 1;
            if next > columns[target] {
                columns[target] = next;
                changed = true;
            }
        }
        if !changed { break; }
    }
    let max_column = columns.iter().copied().max().unwrap_or_default();
    let mut incoming = vec![0.0; chart.nodes.len()];
    let mut outgoing = vec![0.0; chart.nodes.len()];
    for link in &chart.links {
        outgoing[index_by_id[link.source.as_str()]] += link.value;
        incoming[index_by_id[link.target.as_str()]] += link.value;
    }
    let values = incoming.iter().zip(outgoing.iter()).map(|(input, output)| input.max(*output)).collect::<Vec<_>>();
    let mut by_column = vec![Vec::new(); max_column + 1];
    for (index, column) in columns.iter().copied().enumerate() { by_column[column].push(index); }
    let max_node_gaps = NODE_GAP * by_column.iter().map(|rank| rank.len().saturating_sub(1)).max().unwrap_or(0) as f64;
    // Gaps are decoration, not flow. Grow the canvas before they can exhaust
    // the whole height and make positive amounts produce zero or negative ink.
    let plot_height = (CHART_HEIGHT - CHART_TOP - CHART_BOTTOM).max(max_node_gaps + MIN_FLOW_BAND);
    let scale = by_column.iter().filter_map(|indices| {
        let gaps = NODE_GAP * indices.len().saturating_sub(1) as f64;
        let total = indices.iter().map(|index| values[*index]).sum::<f64>();
        (total > 0.0).then_some((plot_height - gaps) / total)
    }).fold(f64::INFINITY, f64::min);
    let scale = if scale.is_finite() { scale } else { 1.0 };
    let horizontal_span = CHART_WIDTH - NODE_WIDTH;
    let mut extra_width = 0.0;
    let mut column_x = vec![horizontal_span / 2.0; max_column + 1];
    if max_column > 0 {
        column_x[0] = 0.0;
        let normal_pitch = horizontal_span / max_column as f64;
        let widest = by_column.iter().map(|rank| rank.iter()
            .map(|&i| caption_width(&chart.nodes[i]))
            .fold(0.0_f64, f64::max)).collect::<Vec<_>>();
        for column in 1..=max_column {
            // Intermediate captions start to the right. The final rank faces
            // left; its label plus the preceding rank's must both fit the gap.
            let opposite = if column == max_column { widest[column] + CAPTION_PAD } else { 0.0 };
            let need = NODE_WIDTH + CAPTION_PAD + widest[column - 1] + opposite + CAPTION_PAD;
            extra_width += (need - normal_pitch).max(0.0);
            column_x[column] = horizontal_span * column as f64 / max_column as f64 + extra_width;
        }
    }
    let mut bounds = vec![Bounds { x: 0.0, y: 0.0, width: NODE_WIDTH, height: 0.0 }; chart.nodes.len()];
    for (column, indices) in by_column.iter().enumerate() {
        let x = config.padding + column_x[column];
        let group_height = indices.iter().map(|index| values[*index] * scale).sum::<f64>() + NODE_GAP * indices.len().saturating_sub(1) as f64;
        let mut y = config.padding + CHART_TOP + (plot_height - group_height) / 2.0;
        for index in indices {
            let height = values[*index] * scale;
            bounds[*index] = Bounds { x, y, width: NODE_WIDTH, height };
            y += height + NODE_GAP;
        }
    }
    let nodes = chart.nodes.iter().enumerate().map(|(index, id)| SankeyNode { id: id.clone(), bounds: bounds[index], value: values[index], column: columns[index] }).collect::<Vec<_>>();
    let mut source_offsets = bounds.iter().map(|bounds| bounds.y).collect::<Vec<_>>();
    let mut target_offsets = bounds.iter().map(|bounds| bounds.y).collect::<Vec<_>>();
    let links = chart.links.iter().map(|link| {
        let source = index_by_id[link.source.as_str()];
        let target = index_by_id[link.target.as_str()];
        let thickness = link.value * scale;
        let source_y = source_offsets[source] + thickness / 2.0;
        let target_y = target_offsets[target] + thickness / 2.0;
        source_offsets[source] += thickness;
        target_offsets[target] += thickness;
        SankeyLink { source: link.source.clone(), target: link.target.clone(), value: link.value, source_y, target_y, thickness }
    }).collect();
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes: vec![], edges: vec![],
        dimensions: Dimensions { width: CHART_WIDTH + extra_width + config.padding * 2.0, height: plot_height + CHART_TOP + CHART_BOTTOM + config.padding * 2.0 },
        pie_slices: vec![], xy_chart: None,
        sankey: Some(SankeyLayout { nodes, links, show_values: chart.show_values }),
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}


fn caption_width(label: &str) -> f64 {
    let lines = label.lines().map(str::to_owned).collect::<Vec<_>>();
    let proportional = label_size(&lines, 12.0, 16.0, 0.0, 0.0).0;
    let mono = lines.iter().map(|line| {
        line.chars().map(|c| if c.is_ascii() { 7.2 } else { 12.0 }).sum::<f64>()
    }).fold(0.0, f64::max);
    proportional.max(mono).ceil()
}
