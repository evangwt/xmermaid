use crate::types::{Bounds, Dimensions, LayoutConfig, LayoutResult, Point, QuadrantChartLayout, QuadrantPointLayout};
use xmermaid_parser::ast::QuadrantAst;

const CHART_SIZE: f64 = 460.0;
const PLOT_LEFT: f64 = 72.0;
const PLOT_TOP: f64 = 64.0;
const PLOT_SIZE: f64 = 340.0;

pub fn layout(chart: &QuadrantAst, config: &LayoutConfig) -> LayoutResult {
    let opts = chart.options.as_ref();
    let custom_width = opts.and_then(|opts| opts.chart_width).map(f64::from);
    let custom_height = opts.and_then(|opts| opts.chart_height).map(f64::from);
    let default_size = CHART_SIZE + config.padding * 2.0;
    let x = if custom_width.is_some() { if chart.y_axis.is_some() { 104.0 } else { 36.0 } } else { config.padding + PLOT_LEFT };
    let y = if custom_height.is_some() { if chart.title.is_empty() { 36.0 } else { 64.0 } } else { config.padding + PLOT_TOP };
    let plot = Bounds {
        x, y,
        width: custom_width.map_or(PLOT_SIZE, |w| w - x - 40.0),
        height: custom_height.map_or(PLOT_SIZE, |h| h - y - 52.0),
    };
    let points = chart.points.iter().map(|point| QuadrantPointLayout {
        label: point.label.clone(),
        center: Point {
            x: plot.x + point.x * plot.width,
            y: plot.y + (1.0 - point.y) * plot.height,
        },
        radius: point.radius,
        fill_color: point.fill_color.clone(),
        stroke_color: point.stroke_color.clone(),
        stroke_width: point.stroke_width,
    }).collect();
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes: vec![], edges: vec![],
        dimensions: Dimensions { width: custom_width.unwrap_or(default_size), height: custom_height.unwrap_or(default_size) },
        pie_slices: vec![], xy_chart: None, sankey: None,
        block_diagram: None,
        kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
        quadrant_chart: Some(QuadrantChartLayout {
            title: chart.title.clone(), plot, x_axis: chart.x_axis.clone(), y_axis: chart.y_axis.clone(), quadrants: chart.quadrants.clone(), points,
            quadrant_text_fills: opts.map(|opts| opts.quadrant_text_fills.clone()).filter(|fills| fills.iter().any(Option::is_some)),
        }),
    }
}
