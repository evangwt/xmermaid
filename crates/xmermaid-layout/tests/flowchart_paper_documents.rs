mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn official_document_aliases_preserve_shape_and_forward_labels() {
    let groups: [(&[&str], &str); 4] = [
        (&["doc", "document"], "document"),
        (&["lin-doc", "lined-document"], "lined_document"),
        (&["docs", "documents", "st-doc", "stacked-document"], "stacked_document"),
        (&["tag-doc", "tagged-document"], "tagged_document"),
    ];
    for (names, shape) in groups {
        for alias in names {
            let code = format!("flowchart TD\nA --> X --> B\nX@{{ shape: {alias}, label: \"交付<br/>记录\" }}");
            let DiagramAst::Flowchart(ast) = parse(&code).unwrap_or_else(|e| panic!("{alias}: {e}")) else {
                panic!("missing flowchart");
            };
            let node = ast.nodes.iter().find(|n| n.id == "X").unwrap();
            assert_eq!(serde_json::to_value(&node.shape).unwrap(), shape);
            assert_eq!(node.label.as_deref(), Some("交付\n记录"));
            assert_eq!(ast.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect::<Vec<_>>(), [("A", "X"), ("X", "B")]);
        }
    }
}

#[test]
fn wave_ports_are_not_box_bottom_and_top_and_side_attach_to_paper() {
    for alias in ["doc", "lin-doc", "docs", "tag-doc"] {
        for direction in ["TD", "BT", "LR", "RL"] {
            let source = format!("flowchart {direction}\nA --> X\nX@{{ shape: {alias}, label: \"Evidence\" }}\nX --> Z");
            let ast = parse(&source).unwrap_or_else(|e| panic!("{direction} {alias}: {e}"));
            let layout = compute_layout(&ast, &config_for_ast(&ast));
            let node = layout.nodes.iter().find(|n| n.id == "X").unwrap();
            let i = layout.edges[0].target_boundary.unwrap();
            let o = layout.edges[1].source_boundary.unwrap();
            let b = node.bounds;
            let (top, bottom) = if i.y < o.y { (i, o) } else { (o, i) };
            match direction {
                "TD" | "BT" => {
                    assert!((top.y - b.y).abs() < 0.001, "{direction} {alias} top: {top:?}, {b:?}");
                    assert!(bottom.y > b.bottom() - 12.0 && bottom.y < b.bottom() - 3.0, "{direction} {alias} bottom: {bottom:?}, {b:?}");
                }
                _ => {
                    let (left, right) = if i.x < o.x { (i, o) } else { (o, i) };
                    assert!((left.x - b.x).abs() < 0.001, "{direction} {alias} left: {left:?}, {b:?}");
                    assert!((right.x - b.right()).abs() < 0.001, "{direction} {alias} right: {right:?}, {b:?}");
                }
            }
        }
    }
}

#[test]
fn incompatible_icons_and_nearby_not_document_shapes_do_not_degrade_to_rectangles() {
    for shape in ["doct", "tag-document", "st-docs", "paper-tapee"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {shape} }}")).unwrap_err().to_string().contains("Unsupported expanded shape name"));
    }
    assert!(parse("flowchart LR\nA@{ shape: doc, img: './would-not-load.png' }").is_err());
}

