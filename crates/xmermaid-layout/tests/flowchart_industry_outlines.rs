mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::{parse, DiagramAst};

#[test]
fn official_industrial_shapes_have_native_ids_and_keep_source_labels() {
    let shapes: [(&[&str], &str); 4] = [
        (&["hourglass", "collate"], "collate_hourglass"),
        (&["tri", "extract", "triangle"], "extract_triangle"),
        (&["notch-pent", "loop-limit", "notched-pentagon"], "loop_limit"),
        (&["bow-rect", "stored-data", "bow-tie-rectangle"], "stored_data"),
    ];
    for (aliases, native) in shapes {
        for alias in aliases {
            let source = format!("flowchart LR\nS --> A --> Z\nA@{{ shape: {alias}, label: \"业务标签<br/>第二行\" }}");
            let DiagramAst::Flowchart(ast) = parse(&source).unwrap_or_else(|e| panic!("{alias}: {e}")) else { panic!("flowchart expected") };
            let node = ast.nodes.iter().find(|n| n.id == "A").unwrap();
            assert_eq!(serde_json::to_value(&node.shape).unwrap(), native);
            assert_eq!(node.label.as_deref(), Some("业务标签\n第二行"));
            assert_eq!(ast.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect::<Vec<_>>(), [("S","A"), ("A","Z")]);
        }
    }
}

#[test]
fn default_axis_ports_touch_the_actual_outline_instead_of_the_aabb() {
    for dir in ["LR", "RL", "TD", "BT"] {
        for name in ["hourglass", "tri", "notch-pent", "bow-rect"] {
            let source = format!("flowchart {dir}\nS --> A --> Z\nA@{{ shape: {name}, label: \"生产复核要求<br/>特殊分支数据保存到队列\" }}");
            let ast = parse(&source).unwrap_or_else(|e| panic!("{dir} {name}: {e}"));
            let l = compute_layout(&ast, &config_for_ast(&ast));
            let node = l.nodes.iter().find(|n| n.id == "A").unwrap();
            let b = node.bounds;
            if name == "hourglass" {
                assert!((b.width - 30.0).abs() < 1e-6 && (b.height - 30.0).abs() < 1e-6, "metadata must not change the compact icon");
            }
            let pts = [l.edges[0].target_boundary.unwrap(), l.edges[1].source_boundary.unwrap()];
            let horizontal = dir == "LR" || dir == "RL";
            let mut actual = pts.map(|p| if horizontal { p.x } else { p.y });
            actual.sort_by(f64::total_cmp);
            let inset = match (name, horizontal) {
                ("hourglass", true) => b.width / 2.0,
                ("tri", true) => b.width / 4.0,
                ("bow-rect", true) => (b.height / 2.0) / (2.5 + b.height / 50.0),
                _ => 0.0,
            };
            let expect = if horizontal { [b.left() + inset, b.right() - inset] } else { [b.top(), b.bottom()] };
            for (a, e) in actual.into_iter().zip(expect) {
                assert!((a - e).abs() < 1e-4, "{dir} {name} {a} != {e}");
            }
        }
    }
}

#[test]
fn similar_names_and_asset_urls_do_not_silently_retype() {
    for shape in ["hour-glass", "extractor", "notched-pent", "stored-database"] {
        assert!(parse(&format!("flowchart TD\nA@{{ shape: {shape} }}")).is_err());
    }
    assert!(parse("flowchart LR\nA@{ shape: bow-rect, img: './external-shape.svg' }").is_err());
}
