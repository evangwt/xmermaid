use crate::flowchart::label_size;

use crate::types::{Bounds, Dimensions, IshikawaCauseLayout, IshikawaLayout, LayoutConfig, LayoutResult, Point};
use xmermaid_parser::ast::IshikawaAst;

pub fn layout(diagram: &IshikawaAst, config: &LayoutConfig) -> LayoutResult {
    // Each pair of root causes shares one horizontal band, one above
    // and one below the spine. Give every descendant its own row; using
    // only the parent's coordinate makes siblings indistinguishable.
    let measure = |label: &str| {
        let lines = label.lines().map(String::from).collect::<Vec<_>>();
        label_size(&lines, 14.0, 18.0, 26.0, 14.0)
    };
    let mut roots = diagram.causes.iter().enumerate()
        .filter_map(|(i, c)| (c.depth == 0).then_some(i)).collect::<Vec<_>>();
    roots.push(diagram.causes.len());
    let bands = roots.windows(2).map(|pair| &diagram.causes[pair[0]..pair[1]]).collect::<Vec<_>>();
    let row = diagram.causes.iter().map(|c| measure(&c.label).1).fold(32.0, f64::max);
    let half = bands.iter().map(|b| row * (b.len() + 1) as f64).fold(116.0, f64::max);
    let spine_start = Point { x: config.padding, y: config.padding + half };
    let mut x = spine_start.x;
    let mut causes = Vec::new();
    for pair in bands.chunks(2) {
        let width = pair.iter().flat_map(|b| b.iter())
            .map(|c| measure(&c.label).0 + c.depth as f64 * 32.0).fold(76.0, f64::max);
        x += width + 82.0;
        for (side, branch) in pair.iter().enumerate() {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let height = half - row * 0.5;
            let foot = Point { x: x - side as f64 * 22.0, y: spine_start.y };
            let mut parents: Vec<Point> = Vec::new();
            for (index, cause) in branch.iter().enumerate() {
                let h = height - row * index as f64;
                let y = foot.y + sign * h;
                let trunk = Point { x: foot.x - 60.0 * h / height, y };
                let (branch_anchor, position) = match cause.depth {
                    0 => (foot, trunk),
                    1 => (trunk, Point { x: trunk.x - 32.0, y }),
                    depth => {
                        let parent = parents[depth - 1];
                        (parent, Point { x: parent.x - 32.0, y })
                    }
                };
                parents.truncate(cause.depth);
                parents.push(position);
                causes.push(IshikawaCauseLayout {
                    label: cause.label.clone(), parent: cause.parent.clone(), depth: cause.depth,
                    branch_anchor, position,
                });
            }
        }
    }
    let spine_end = Point { x: x + 36.0, y: spine_start.y };
    let (w, h) = measure(&diagram.effect);
    let effect_bounds = Bounds {
        x: spine_end.x + 16.0, y: spine_end.y - h.max(62.0) / 2.0,
        width: w.max(128.0), height: h.max(62.0),
    };
    let dimensions = Dimensions {
        width: effect_bounds.x + effect_bounds.width + config.padding,
        height: spine_start.y * 2.0,
    };
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: None, subgraph_boxes: Vec::new(),
        nodes: vec![], edges: vec![], dimensions,
        pie_slices: vec![], xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None,
        treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
        ishikawa: Some(IshikawaLayout { effect: diagram.effect.clone(), effect_bounds, spine_start, spine_end, causes }),
    }
}
