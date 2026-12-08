use crate::types::{BlockDiagramLayout, BlockLayout, Bounds, Dimensions, EdgeStyle, LayoutConfig, LayoutEdge, LayoutResult};
use std::collections::HashMap;
use xmermaid_parser::ast::{Block, BlockAst};

const CELL_WIDTH: f64 = 132.0;
const CELL_HEIGHT: f64 = 72.0;
const CELL_GAP: f64 = 20.0;
/// Inner breathing room between a composite's frame and its nested grid.
const CONTAINER_PADDING: f64 = 12.0;
const CONTAINER_HEADER_PAD: f64 = 8.0;
const CONTAINER_HEADER_LINE: f64 = 18.0;

/// Lay out a `block-beta` grid recursively.
///
/// The parent grid keeps the flat-grid contract: fixed cell width, rows taken
/// from the parse (`row`), spans widening a cell. A composite block occupies
/// one such cell and lays its children out in a nested grid whose cell width is
/// derived from the parent's available width, so an inner `columns` count is
/// independent of the outer grid. Row heights are the maximum measured height
/// of the cells in that row (a composite grows to fit its header and nested
/// grid); every cell in the row stretches to that height so rows stay aligned.
pub fn layout(diagram: &BlockAst, config: &LayoutConfig) -> LayoutResult {
    let columns = diagram.columns.max(1);
    let width = columns as f64 * CELL_WIDTH + columns.saturating_sub(1) as f64 * CELL_GAP;
    let row_heights = measured_row_heights(&diagram.blocks);
    let height = total_grid_height(&row_heights);

    let blocks = place_grid(
        &diagram.blocks,
        config.padding,
        config.padding,
        CELL_WIDTH,
    );

    let mut lookup: HashMap<&str, Bounds> = HashMap::new();
    collect_bounds(&blocks, &mut lookup);
    let edges = diagram
        .relationships
        .iter()
        .filter_map(|relationship| {
            let from = lookup.get(relationship.from.as_str())?;
            let to = lookup.get(relationship.to.as_str())?;
            Some(LayoutEdge {
                from: relationship.from.clone(),
                to: relationship.to.clone(),
                waypoints: vec![from.center(), to.center()],
                label: None,
                label_lines: None,
                label_position: None,
                style: if relationship.arrow_at_target {
                    EdgeStyle::Arrow
                } else {
                    EdgeStyle::Line
                },
                stroke_color: None,
                stroke_width: None,
                stroke_dasharray: None,
                start_marker: None,
                end_marker: None,
                source_boundary: None,
                target_boundary: None,
                path_end: None,
                final_tangent_angle: None,
                label_anchor: None,
                source_group: false, target_group: false,
                geometry_version: 1,
            })
        })
        .collect();

    LayoutResult {
        pie_show_data: false,
        pie_title: None,
        subgraph_boxes: Vec::new(),
        nodes: vec![],
        edges,
        dimensions: Dimensions {
            width: width + config.padding * 2.0,
            height: height + config.padding * 2.0,
        },
        pie_slices: vec![],
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: Some(BlockDiagramLayout { columns: diagram.columns, blocks }),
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

/// Height reserved for a composite's label header (zero for an unlabeled or
/// leaf block).
fn container_header_height(block: &Block) -> f64 {
    if block.children.is_empty() || block.label.is_empty() {
        return 0.0;
    }
    CONTAINER_HEADER_PAD + block.label.lines().count().max(1) as f64 * CONTAINER_HEADER_LINE
}

/// Measured (minimum) height of a single cell. Composite height is recursive:
/// header + padding + the nested grid's rows.
fn measured_block_height(block: &Block) -> f64 {
    if block.children.is_empty() {
        return CELL_HEIGHT;
    }
    let content = total_grid_height(&measured_row_heights(&block.children));
    (CONTAINER_PADDING * 2.0 + container_header_height(block) + content).max(CELL_HEIGHT)
}

/// Height of every row in a grid, indexed by the parse row.
fn measured_row_heights(blocks: &[Block]) -> Vec<f64> {
    let mut heights: Vec<f64> = Vec::new();
    for block in blocks {
        let row = block.row;
        if heights.len() <= row {
            heights.resize(row + 1, 0.0);
        }
        heights[row] = heights[row].max(measured_block_height(block));
    }
    heights
}

fn total_grid_height(row_heights: &[f64]) -> f64 {
    if row_heights.is_empty() {
        return 0.0;
    }
    row_heights.iter().sum::<f64>() + (row_heights.len() - 1) as f64 * CELL_GAP
}

fn row_offsets(row_heights: &[f64]) -> Vec<f64> {
    let mut offsets = Vec::with_capacity(row_heights.len());
    let mut y = 0.0;
    for height in row_heights {
        offsets.push(y);
        y += height + CELL_GAP;
    }
    offsets
}

fn place_grid(blocks: &[Block], origin_x: f64, origin_y: f64, cell_width: f64) -> Vec<BlockLayout> {
    let row_heights = measured_row_heights(blocks);
    let offsets = row_offsets(&row_heights);
    blocks
        .iter()
        .map(|block| {
            let x = origin_x + block.column as f64 * (cell_width + CELL_GAP);
            let width =
                block.span as f64 * cell_width + block.span.saturating_sub(1) as f64 * CELL_GAP;
            let y = origin_y + offsets[block.row];
            let height = row_heights[block.row];
            let children = if block.children.is_empty() {
                Vec::new()
            } else {
                let inner_columns = block.columns.max(1);
                let inner_width = (width - CONTAINER_PADDING * 2.0).max(CELL_WIDTH / 2.0);
                let inner_cell_width = ((inner_width
                    - (inner_columns - 1) as f64 * CELL_GAP)
                    / inner_columns as f64)
                    .max(4.0);
                place_grid(
                    &block.children,
                    x + CONTAINER_PADDING,
                    y + container_header_height(block) + CONTAINER_PADDING,
                    inner_cell_width,
                )
            };
            BlockLayout {
                id: block.id.clone(),
                label: block.label.clone(),
                span: block.span,
                bounds: Bounds { x, y, width, height },
                columns: block.columns,
                children,
            }
        })
        .collect()
}

fn collect_bounds<'a>(blocks: &'a [BlockLayout], lookup: &mut HashMap<&'a str, Bounds>) {
    for block in blocks {
        if !block.id.is_empty() {
            lookup.insert(block.id.as_str(), block.bounds);
        }
        collect_bounds(&block.children, lookup);
    }
}
