use crate::types::{Bounds, Dimensions, KanbanBoardLayout, KanbanColumnLayout, KanbanTaskLayout, LayoutConfig, LayoutResult};
use xmermaid_parser::ast::{KanbanAst, KanbanColumn, KanbanTask};
use xmermaid_parser::Label;

const COLUMN_WIDTH: f64 = 220.0;
const HEADER_HEIGHT: f64 = 46.0;
const TASK_HEIGHT: f64 = 64.0;
/// Extra band a subtitle line adds to a card.
const SUBTITLE_HEIGHT: f64 = 16.0;
const GAP: f64 = 18.0;

pub fn layout(board: &KanbanAst, config: &LayoutConfig) -> LayoutResult {
    // Cards advance by their real height so a subtitle grows the pitch
    // instead of overlapping the next card (same rule as cynefin items).
    let task_height = |task: &KanbanTask| if task.subtitle.is_some() { TASK_HEIGHT + SUBTITLE_HEIGHT } else { TASK_HEIGHT };
    let column_content_height = |column: &KanbanColumn| -> f64 {
        if column.tasks.is_empty() { 0.0 } else {
            let sum: f64 = column.tasks.iter().map(|task| task_height(task)).sum();
            sum + (column.tasks.len() - 1) as f64 * GAP
        }
    };
    let tallest = board.columns.iter().map(column_content_height).fold(0.0_f64, f64::max);
    let content_height = HEADER_HEIGHT + if tallest == 0.0 { 0.0 } else { GAP + tallest };
    let columns = board.columns.iter().enumerate().map(|(index, column)| {
        let x = config.padding + index as f64 * (COLUMN_WIDTH + GAP);
        let header = Bounds { x, y: config.padding, width: COLUMN_WIDTH, height: HEADER_HEIGHT };
        let mut cursor = header.bottom() + GAP;
        let tasks = column.tasks.iter().map(|task| {
            let height = task_height(task);
            let layout_task = KanbanTaskLayout {
                id: task.id.clone(),
                label: match &task.ticket {
                    Some(ticket) => Label::join(&[task.label.clone(), Label::sanitize(&format!("(#{})", ticket))], " "),
                    None => task.label.clone(),
                },
                subtitle: task.subtitle.clone(),
                bounds: Bounds { x, y: cursor, width: COLUMN_WIDTH, height },
            };
            cursor += height + GAP;
            layout_task
        }).collect();
        KanbanColumnLayout { id: column.id.clone(), label: column.label.clone(), header, tasks }
    }).collect();
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes: vec![], edges: vec![],
        dimensions: Dimensions { width: board.columns.len() as f64 * COLUMN_WIDTH + board.columns.len().saturating_sub(1) as f64 * GAP + config.padding * 2.0, height: content_height + config.padding * 2.0 },
        pie_slices: vec![], xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None,
        kanban_board: Some(KanbanBoardLayout { columns }), treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}
