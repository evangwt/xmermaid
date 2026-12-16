use crate::types::{Dimensions, LayoutResult};
use xmermaid_parser::ast::DirectoryTreeAst;

pub(super) fn layout(tree: &DirectoryTreeAst) -> LayoutResult {
    // The SVG renderer fits rows to the actual font metrics.
    LayoutResult {
        nodes: vec![],
        edges: vec![],
        subgraph_boxes: vec![],
        dimensions: Dimensions {
            width: 300.0,
            height: 40.0 + 24.0 * tree.rows.len() as f64,
        },
        directory_tree: Some(tree.clone()), railroad: None,
        git_graph: None,
        gantt_timeline: None,
        pie_slices: vec![],
        pie_title: None,
        pie_show_data: false,
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None,
        treemap: None,
        radar: None,
        packet: None,
        venn: None,
        swimlanes: None,
        sequence: None,
        ishikawa: None,
        wardley: None,
        cynefin: None,
    }
}
