use crate::types::{Bounds, Dimensions, LayoutConfig, LayoutResult, Point, WardleyComponentLayout, WardleyDependencyLayout, WardleyEvolutionLayout, WardleyLayout, WardleyNoteLayout};
use xmermaid_parser::ast::WardleyAst;

const PLOT_WIDTH: f64 = 760.0;
const PLOT_HEIGHT: f64 = 460.0;
const TITLE_SPACE: f64 = 54.0;

pub fn layout(diagram: &WardleyAst, config: &LayoutConfig) -> LayoutResult {
    let plot = Bounds { x: config.padding + 56.0, y: config.padding + TITLE_SPACE, width: PLOT_WIDTH, height: PLOT_HEIGHT };
    let components = diagram.components.iter().map(|component| WardleyComponentLayout {
        id: component.id.clone(),
        label: component.label.clone(),
        center: Point { x: plot.x + component.x * plot.width, y: plot.y + (1.0 - component.y) * plot.height },
        anchor: component.anchor,
        label_offset: component.label_offset,
    }).collect();
    let dependencies = diagram.dependencies.iter().map(|dependency| WardleyDependencyLayout {
        from: dependency.from.clone(), to: dependency.to.clone(), kind: dependency.kind, label: dependency.label.clone(),
    }).collect();
    let positions: std::collections::HashMap<&str, Point> = diagram
        .components
        .iter()
        .map(|component| (component.id.as_str(), Point { x: plot.x + component.x * plot.width, y: plot.y + (1.0 - component.y) * plot.height }))
        .collect();
    let evolutions = diagram
        .evolutions
        .iter()
        .filter_map(|evolution| {
            let from = *positions.get(evolution.component.as_str())?;
            Some(WardleyEvolutionLayout {
                component: Some(evolution.component.clone()),
                from,
                to: Point { x: plot.x + evolution.x * plot.width, y: from.y },
                label: evolution.label.clone(),
            })
        })
        .collect();
    let notes = diagram.notes.iter().map(|note| WardleyNoteLayout {
        position: Point { x: plot.x + note.x * plot.width, y: plot.y + (1.0 - note.y) * plot.height },
        text: note.text.clone(),
    }).collect();
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes: vec![], edges: vec![], dimensions: Dimensions { width: plot.x + plot.width + config.padding, height: plot.y + plot.height + config.padding },
        pie_slices: vec![], xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None,
        treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None,
        wardley: Some(WardleyLayout { title: diagram.title.clone(), plot, components, dependencies, evolutions, notes }), git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}
