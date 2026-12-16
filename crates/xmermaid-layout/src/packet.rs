use crate::types::{
    Bounds, Dimensions, LayoutConfig, LayoutResult, PacketBitLabel, PacketFieldLayout, PacketLayout,
};
use xmermaid_parser::ast::PacketAst;

const BIT_WIDTH: f64 = 18.0;
const ROW_HEIGHT: f64 = 56.0;
const TITLE_HEIGHT: f64 = 34.0;

pub fn layout(packet: &PacketAst, config: &LayoutConfig) -> LayoutResult {
    let default = xmermaid_parser::ast::PacketOptions::default();
    let options = packet.options.as_ref().unwrap_or(&default);
    let bits_per_row = options.bits_per_row.clamp(1, 128);
    let show_numbers = packet.options.is_some() && options.show_bits;
    let row_height = ROW_HEIGHT + if show_numbers { 12.0 } else { 0.0 };
    let top = config.padding + TITLE_HEIGHT + if show_numbers { 12.0 } else { 0.0 };
    let row_count = packet
        .fields
        .iter()
        .map(|field| field.end / bits_per_row + 1)
        .max()
        .unwrap_or(1);
    let base_width = bits_per_row as f64 * BIT_WIDTH + config.padding * 2.0;
    let width = if packet.options.is_some() {
        let title_lines = packet.title.lines().map(str::to_string).collect::<Vec<_>>();
        let (title_width, _) = crate::flowchart::label_size(&title_lines, 18.0, 20.0, 16.0, 0.0);
        base_width
            .max(title_width + config.padding * 2.0)
            .max(160.0)
    } else {
        base_width
    };
    let mut bit_labels = Vec::new();
    let fields = packet
        .fields
        .iter()
        .map(|field| {
            let segments = (field.start / bits_per_row..=field.end / bits_per_row)
                .map(|row| {
                    let start = if row == field.start / bits_per_row {
                        field.start % bits_per_row
                    } else {
                        0
                    };
                    let end = if row == field.end / bits_per_row {
                        field.end % bits_per_row
                    } else {
                        bits_per_row - 1
                    };
                    let column = if options.descending {
                        bits_per_row - 1 - end
                    } else {
                        start
                    };
                    let y = top + row as f64 * row_height;
                    if show_numbers {
                        for col in start..=end {
                            let visual_col = if options.descending {
                                bits_per_row - 1 - col
                            } else {
                                col
                            };
                            bit_labels.push(PacketBitLabel {
                                bit: row * bits_per_row + col,
                                leading: options.start_byte_color.is_some()
                                    && col == if options.descending { end } else { start },
                                center: crate::types::Point {
                                    x: config.padding + (visual_col as f64 + 0.5) * BIT_WIDTH,
                                    y: y - 9.0,
                                },
                            });
                        }
                    }
                    Bounds {
                        x: config.padding + column as f64 * BIT_WIDTH,
                        y,
                        width: (end - start + 1) as f64 * BIT_WIDTH,
                        height: ROW_HEIGHT - 12.0,
                    }
                })
                .collect();
            PacketFieldLayout {
                start: field.start,
                end: field.end,
                label: field.label.clone(),
                segments,
            }
        })
        .collect();

    LayoutResult {
        gantt_timeline: None,
        pie_show_data: false,
        pie_title: None,
        subgraph_boxes: Vec::new(),
        nodes: vec![],
        edges: vec![],
        dimensions: Dimensions {
            width,
            height: top + row_count as f64 * row_height + config.padding,
        },
        pie_slices: vec![],
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None,
        treemap: None,
        radar: None,
        packet: Some(PacketLayout {
            title: packet.title.clone(),
            fields,
            bit_labels,
            repeat_segment_keys: packet.options.is_some(),
            leading_bit_color: options.start_byte_color.clone(),
        }),
        venn: None,
        swimlanes: None,
        sequence: None,
        ishikawa: None,
        wardley: None,
        git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}
