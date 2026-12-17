mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::parse;

#[test]
fn er_relationship_labels_and_attribute_comments_render_without_syntax_quotes() {
    let ast = parse(r#"erDiagram
        "Customer Account" ||--o{ "Order Item" : "submits"
        "Order Item" {
            int quantity "ordered units"
        }"#)
    .unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));

    assert_eq!(layout.edges[0].label.as_deref(), Some("submits"));
    let item = layout.nodes.iter().find(|node| node.id == "Order Item").unwrap();
    assert!(
        item.label_lines.iter().any(|line| line == "int quantity ordered units"),
        "{:?}",
        item.label_lines
    );
    assert!(
        item.label_lines.iter().all(|line| !line.contains('"')),
        "{:?}",
        item.label_lines
    );
}
