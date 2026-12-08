use crate::types::{BlockDiagramLayout, BlockLayout, Bounds, Dimensions, EdgeStyle, LayoutConfig, LayoutEdge, LayoutResult};
use std::collections::HashMap;
use xmermaid_parser::ast::{Block, BlockAst};

const CELL_WIDTH: f64 = 132.0;
const CELL_HEIGHT: f64 = 72.0;
const CELL_GAP: f64 = 20.0;
/// Narrowest cell of a nested grid. Two of them, with the gap and the
/// container padding, make exactly one cell of the grid above.
const NESTED_CELL_WIDTH: f64 = (CELL_WIDTH - CELL_GAP - 2.0 * CONTAINER_PADDING) / 2.0;
/// Inner breathing room between a composite's frame and its nested grid.
const CONTAINER_PADDING: f64 = 12.0;
const CONTAINER_HEADER_PAD: f64 = 8.0;
const CONTAINER_HEADER_LINE: f64 = 18.0;

/// Lay out a `block-beta` grid recursively.
///
/// The parent grid keeps the flat-grid contract: one cell width for every
/// cell, rows taken from the parse (`row`), spans widening a cell. That width
/// is the default cell unless a composite needs more for its nested grid (see
/// [`grid_cell_width`]), in which case every cell of the grid grows to it. A
/// composite lays its children out in a nested grid of the same kind: the
/// room it has is split evenly, but never below the nested minimum, so an
/// inner `columns` count is independent of the outer grid. Row heights are
/// the maximum measured height of the cells in that row (a composite grows to
/// fit its header and nested grid); every cell in the row stretches to that
/// height so rows stay aligned.
pub fn layout(diagram: &BlockAst, config: &LayoutConfig) -> LayoutResult {
    let columns = diagram.columns.max(1);
    let cell_width = grid_cell_width(&diagram.blocks, CELL_WIDTH);
    let width = columns as f64 * cell_width + columns.saturating_sub(1) as f64 * CELL_GAP;
    let row_heights = measured_row_heights(&diagram.blocks);
    let height = total_grid_height(&row_heights);

    let blocks = place_grid(
        &diagram.blocks,
        config.padding,
        config.padding,
        cell_width,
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

/// The width of a block: the narrowest cell of its grid for a leaf, and for a
/// composite the room its nested grid needs — the nested cell width of that
/// grid, counted by the same rule, never below [`NESTED_CELL_WIDTH`].
fn required_width(block: &Block, leaf_width: f64) -> f64 {
    if block.children.is_empty() {
        return leaf_width;
    }
    let inner_columns = block.columns.max(1) as f64;
    (CONTAINER_PADDING * 2.0
        + inner_columns * grid_cell_width(&block.children, NESTED_CELL_WIDTH)
        + (inner_columns - 1.0) * CELL_GAP)
        .max(leaf_width)
}

/// The one width of every cell in a grid: `leaf_width`, or what the widest
/// block needs across the columns it spans.
///
/// A composite with three cells nested in one column cannot fit the default
/// cell, so the whole grid widens for it; squeezing the nested cells instead
/// drew them a few pixels wide and let a nested composite spill over its
/// siblings.
fn grid_cell_width(blocks: &[Block], leaf_width: f64) -> f64 {
    blocks
        .iter()
        .map(|block| {
            (required_width(block, leaf_width) - (block.span - 1) as f64 * CELL_GAP) / block.span as f64
        })
        .fold(leaf_width, f64::max)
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
                // The grid above already reserved the nested minimum for every
                // inner column; a wider composite (a span) splits the extra
                // room evenly.
                let inner_cell_width = ((width - CONTAINER_PADDING * 2.0
                    - (inner_columns - 1) as f64 * CELL_GAP)
                    / inner_columns as f64)
                    .max(NESTED_CELL_WIDTH);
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
