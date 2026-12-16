mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::Bounds};
use xmermaid_parser::parse;

#[test]
fn expanded_text_and_card_keep_labels_types_and_ports() {
    for (name, expected) in [
        ("text", "TextBlock"),
        ("notch-rect", "Card"),
        ("card", "Card"),
        ("notched-rectangle", "Card"),
    ] {
        for dir in ["LR", "RL", "TB", "BT"] {
            let source = format!("flowchart {dir}\nA --> X\nX@{{ shape: {name}, label: \"Text<br/>第二行\" }}\nX --> Z");
            let ast = parse(&source).unwrap_or_else(|e| panic!("{name}: {e}"));
            let layout = compute_layout(&ast, &config_for_ast(&ast));
            let node = layout.nodes.iter().find(|n| n.id == "X").unwrap();
            assert_eq!(format!("{:?}", node.shape), expected);
            assert_eq!(node.label_lines, ["Text", "第二行"]);
            let Bounds { x, y, width, height } = node.bounds;
            for point in [
                layout.edges[0].target_boundary.unwrap(),
                layout.edges[1].source_boundary.unwrap(),
            ] {
                let dx = point.x - x;
                let dy = point.y - y;
                let boundary = dx.abs().min(dy.abs()).min((width - dx).abs()).min((height - dy).abs());
                let corner = if expected == "Card" { (dx + dy - 12.0).abs() } else { f64::INFINITY };
                assert!(boundary.min(corner) < 1e-5, "{dir} {name}: {point:?}");
                assert!(dx >= -1e-5 && dy >= -1e-5 && dx <= width + 1e-5 && dy <= height + 1e-5);
                assert!(expected != "Card" || dx + dy >= 12.0 - 1e-5);
            }
        }
    }
}

#[test]
fn new_card_owns_only_a_top_left_cut_and_no_near_miss() {
    let ast = parse("flowchart LR\nA@{ shape: notch-rect, label: Q }\nB@{ shape: text, label: Q }\nC[Q]").unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let bounds = |id| layout.nodes.iter().find(|n| n.id == id).unwrap().bounds;
    assert_eq!(bounds("A").width - bounds("C").width, 12.0);
    assert_eq!(bounds("B").height, bounds("C").height);
    assert!(bounds("B").width < bounds("C").width);
    for bad in ["textual", "notch-rectt", "notched_rectangle", "sm-circc", "fr-circc"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {bad} }}")).unwrap_err().to_string().contains("Unsupported expanded shape name"));
    }
}
