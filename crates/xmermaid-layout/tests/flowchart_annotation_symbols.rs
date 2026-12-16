mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn native_annotation_and_communication_aliases_preserve_the_identity_and_source_text() {
    let groups: [(&[&str], &str); 4] = [
        (&["comment", "brace", "brace-l"], "brace_left"),
        (&["brace-r"], "brace_right"),
        (&["braces"], "brace_pair"),
        (&["bolt", "com-link", "lightning-bolt"], "lightning_bolt"),
    ];
    for (aliases, shape) in groups {
        for alias in aliases {
            let source = format!("flowchart LR\nA --> X --> Z\nX@{{ shape: {alias}, label: \"审查&#44; 保留<br/>引用\" }}");
            let DiagramAst::Flowchart(ast) =
                parse(&source).unwrap_or_else(|e| panic!("{alias}: {e}"))
            else {
                panic!("expected flowchart")
            };
            let x = ast.nodes.iter().find(|n| n.id == "X").unwrap();
            assert_eq!(serde_json::to_value(&x.shape).unwrap(), shape);
            assert_eq!(x.label.as_deref(), Some("审查, 保留\n引用"));
            assert_eq!(ast.edges.len(), 2);
        }
    }
}

#[test]
fn lightning_ports_hit_the_concave_visible_outline_while_caption_does_not_size_the_symbol() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
    for dir in ["LR", "RL", "TB", "BT"] {
        let source = format!("flowchart {dir}\nS --> X --> Z\nX@{{ shape: bolt, label: \"通信链路的完整说明应该留在可访问标题中，不要改变符号尺寸\" }}");
        let ast = parse(&source).unwrap_or_else(|e| panic!("{dir}: {e}"));
        let l = compute_layout(&ast, &config_for_ast(&ast));
        let n = l.nodes.iter().find(|n| n.id == "X").unwrap();
        assert!(near(n.bounds.width, 36.0) && near(n.bounds.height, 70.0));
        let a = l.edges[0].target_boundary.unwrap();
        let b = l.edges[1].source_boundary.unwrap();
        let silhouette_x = 0.50 / 0.57;
        let silhouette_y = 0.57 / 2.0;
        let uv = |x, y| {
            (
                (x - n.bounds.left()) / n.bounds.width,
                (y - n.bounds.top()) / n.bounds.height,
            )
        };
        let (u1, v1) = uv(a.x, a.y);
        let (u2, v2) = uv(b.x, b.y);
        let want = match dir {
            "LR" => (1.0 - silhouette_x, 0.5, silhouette_x, 0.5),
            "RL" => (silhouette_x, 0.5, 1.0 - silhouette_x, 0.5),
            "TB" => (0.5, silhouette_y, 0.5, 1.0 - silhouette_y),
            _ => (0.5, 1.0 - silhouette_y, 0.5, silhouette_y),
        };
        assert!(
            near(u1, want.0) && near(v1, want.1) && near(u2, want.2) && near(v2, want.3),
            "{dir}: {u1} {v1}, {u2} {v2}"
        );
    }
}

#[test]
fn neither_shape_typos_nor_external_asset_metadata_are_accepted() {
    for source in [
        "A@{ shape: bracee }",
        "A@{ shape: brace-rr }",
        "A@{ shape: bolt, img: \"./never.svg\" }",
        "A@{ shape: braces, href: \"./never\" }",
    ] {
        assert!(
            parse(&format!("flowchart TD\n{source}")).is_err(),
            "{source}"
        );
    }
}
