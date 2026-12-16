mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::parse;

#[test]
fn rendered_groups_receive_authoritative_nested_members_not_adjacent_endpoints() {
    let source = "flowchart LR\nsubgraph P[父组]\nL[组内直接成员]\nsubgraph C[子组]\nA --> B\nend\nend\nsubgraph SIDE[旁组]\nD --> E\nend\nS[外部] --> A\nB --> D\nL --> SIDE";
    let ast = parse(source).expect("valid flowchart");
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let members = |id: &str| {
        layout.subgraph_boxes.iter().find(|b| b.id == id).unwrap()
            .member_ids.iter().map(String::as_str).collect::<Vec<_>>()
    };
    assert_eq!(members("P"), ["A", "B", "L"]);
    assert_eq!(members("C"), ["A", "B"]);
    assert_eq!(members("SIDE"), ["D", "E"]);
    // Telling whether an incoming ID is rendered as the group port is a separate concern.
    // The membership list must not absorb an explicit reference to the group identifier.
    assert!(layout.subgraph_boxes.iter().all(|b| !b.member_ids.iter().any(|id| id == "SIDE")));
    assert_eq!(
        layout.edges.iter().filter(|e| e.from == "S" || e.to == "D" || e.to == "SIDE").count(),
        3,
    );
}
