
use xmermaid_layout::{compute_layout, types::LayoutConfig};
use xmermaid_parser::parse;

fn layout(s: &str) -> xmermaid_layout::types::LayoutResult {
    compute_layout(&parse(s).expect("acyclic positive Sankey"), &LayoutConfig::default())
}

fn direct_fan_in(n: usize) -> String {
    let rows = (0..n).map(|i| format!("Source{},Sink,{}", i, 1 + i % 4)).collect::<Vec<_>>();
    format!("sankey-beta\n{}", rows.join("\n"))
}

#[test]
fn more_than_twenty_two_same_column_nodes_still_have_positive_finite_flow_bands() {
    for n in [20, 22, 23, 24, 35, 60] {
        let result = layout(&direct_fan_in(n));
        let chart = result.sankey.unwrap();
        let scale = chart.links.first().unwrap().thickness / chart.links.first().unwrap().value;
        assert!(scale.is_finite() && scale > 0.0, "n={n}: scale = {scale}");
        assert_eq!(chart.links.len(), n);
        assert!(chart.nodes.iter().all(|node| {
            let b = &node.bounds;
            b.height > 0.0 && b.height.is_finite() && b.y >= 0.0 && b.y + b.height <= result.dimensions.height
        }));
        let last = chart.nodes.iter().find(|x| x.id == "Sink").unwrap();
        let sum = chart.links.iter().map(|link| link.value).sum::<f64>();
        assert!((last.value - sum).abs() < 1e-8);
        assert!((last.bounds.height - sum * scale).abs() < 1e-8);
        for link in &chart.links {
            assert_eq!(link.target, "Sink");
            let src=chart.nodes.iter().find(|x| x.id == link.source).unwrap();
            let h=link.thickness/2.0;
            assert!((link.thickness - scale * link.value).abs() < 1e-8);
            assert!(link.source_y-h >= src.bounds.y-1e-8 && link.source_y+h <= src.bounds.y+src.bounds.height+1e-8);
            assert!(link.target_y-h >= last.bounds.y-1e-8 && link.target_y+h <= last.bounds.y+last.bounds.height+1e-8);
        }
    }
}

#[test]
fn ordinary_small_chart_keeps_existing_geometry_and_direction() {
    let result = layout("sankey-beta\nLeft,Middle,3\nMiddle,Right,2");
    assert_eq!(result.dimensions.width, 800.0);
    assert_eq!(result.dimensions.height, 480.0);
    let chart = result.sankey.unwrap();
    assert_eq!(chart.nodes.iter().map(|n| n.column).collect::<Vec<_>>(),[0,1,2]);
    assert_eq!(chart.links.iter().map(|l| l.value).collect::<Vec<_>>(),[3.0,2.0]);
    assert!((chart.links[0].thickness - 340.0).abs() < 1e-8);
    assert!((chart.links[0].thickness / chart.links[1].thickness - 1.5).abs() < 1e-8);
}


#[test]
fn adjacent_rank_corridor_keeps_both_caption_sides_separate() {
    let result = layout("sankey-beta\nSource with a deliberately long name,First enlarged process stage,7\nFirst enlarged process stage,Middle with a very verbose name,7\nMiddle with a very verbose name,Final receiving organisation has a long official name,7");
    let chart = result.sankey.unwrap();
    assert_eq!(chart.nodes.iter().map(|n| n.column).collect::<Vec<_>>(), [0,1,2,3]);
    let left = chart.nodes.iter().find(|n| n.column == 2).unwrap();
    let right = chart.nodes.iter().find(|n| n.column == 3).unwrap();
    let safe_distance = 16.0 + (left.id.chars().count() + right.id.chars().count()) as f64 * 6.6;
    assert!(right.bounds.x - (left.bounds.x + left.bounds.width) >= safe_distance);
    assert!(right.bounds.x + right.bounds.width < result.dimensions.width);
}
