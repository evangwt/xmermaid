mod common;
use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::EdgeStyle};
use xmermaid_parser::parse;

#[test]
fn requirement_nodes_keep_semantics_and_relationship_markers() {
    let source = include_str!("../../xmermaid-parser/tests/requirement-official-4.mmd");
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    assert_eq!(layout.nodes.len(), 9);
    let source = layout.nodes.iter().find(|n| n.id == "test_entity2").unwrap();
    let target = layout.nodes.iter().find(|n| n.id == "test_req").unwrap();
    assert!(source.label.as_str().contains("Doc: reqs/test_entity"));
    assert!(target.label.as_str().contains("Risk: high"));
    assert!(target.label.as_str().contains("Verify: test"));
    let contained = layout.edges.iter().find(|e| e.from == "test_req" && e.to == "test_req3").unwrap();
    assert_eq!(contained.style, EdgeStyle::Line);
    assert_eq!(contained.start_marker.as_deref(), Some("requirement_contains"));
    assert_eq!(contained.end_marker, None);
    let copies = layout.edges.iter().find(|e| e.label.as_deref() == Some("copies")).unwrap();
    assert_eq!((copies.from.as_str(), copies.to.as_str()), ("test_entity2", "test_req"));
    assert_eq!(copies.style, EdgeStyle::Dotted);
    assert_eq!(copies.end_marker.as_deref(), Some("requirement_arrow"));
}

#[test]
fn requirement_layout_honors_all_explicit_directions_and_defaults_to_tb() {
    let nodes = "element Check {\n  type: test panel\n}\nrequirement Need {\n  risk: high\n}\nNeed <- verifies - Check";
    for (input, direction) in [("", "TB"), ("direction TB\n", "TB"), ("direction BT\n", "BT"), ("direction LR\n", "LR"), ("direction RL\n", "RL")] {
        let ast = parse(&format!("requirementDiagram\n{input}{nodes}")).unwrap();
        let layout = compute_layout(&ast, &config_for_ast(&ast));
        let from = layout.nodes.iter().find(|n| n.id == "Check").unwrap().center;
        let to = layout.nodes.iter().find(|n| n.id == "Need").unwrap().center;
        assert_eq!((layout.edges[0].from.as_str(), layout.edges[0].to.as_str()), ("Check", "Need"));
        let moved = match direction {
            "TB" => to.y - from.y,
            "BT" => from.y - to.y,
            "LR" => to.x - from.x,
            _ => from.x - to.x,
        };
        assert!(moved > 20.0, "{direction}: {from:?} -> {to:?}");
    }
}
