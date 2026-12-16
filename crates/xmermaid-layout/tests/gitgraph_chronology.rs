mod common;

use common::config_for_ast;
use xmermaid_layout::compute_layout;
use xmermaid_parser::parse;

const BODY: &str = r#"
commit id:"Base"
branch release
checkout main
branch topic
commit id:"Topic"
checkout main
commit id:"Anchor"
checkout release
commit id:"Release"
checkout topic
commit id:"TopicTail"
checkout main
merge topic id:"Join"
cherry-pick id:"Release" tag:"保留注释并核对关系"
commit id:"Final"
"#;

#[test]
fn order_is_a_time_axis_and_branches_keep_their_lanes() {
    for (suffix, orientation) in [("", "LR"), (" LR:", "LR"), (" TB:", "TB"), (" BT:", "BT")] {
        let ast = parse(&format!("gitGraph{suffix}{BODY}")).unwrap();
        let chart = compute_layout(&ast, &config_for_ast(&ast));
        let axes = |p: xmermaid_layout::Point| match orientation {
            "LR" => (p.x, p.y),
            "TB" => (p.y, p.x),
            _ => (-p.y, p.x),
        };
        let coords = |id: &str| axes(chart.nodes.iter().find(|n| n.id == id).unwrap().center);
        let order = [
            "Base",
            "Topic",
            "Anchor",
            "Release",
            "TopicTail",
            "Join",
            "cherry-Release-7",
            "Final",
        ];
        for pair in order.windows(2) {
            assert!(
                coords(pair[0]).0 < coords(pair[1]).0,
                "{orientation}: authored commit order broken for {pair:?}"
            );
        }
        assert_eq!(coords("Base").1, coords("Anchor").1);
        assert_eq!(coords("Topic").1, coords("TopicTail").1);
        assert!(coords("Base").1 < coords("Release").1 && coords("Release").1 < coords("Topic").1);
        for edge in &chart.edges {
            assert!(coords(&edge.from).0 < coords(&edge.to).0);
            let target = chart.nodes.iter().find(|n| n.id == edge.to).unwrap();
            let p = edge.target_boundary.unwrap();
            assert!(
                ((p.x - target.center.x).hypot(p.y - target.center.y) - target.bounds.width / 2.)
                    .abs()
                    < 0.01
            );
        }
        assert_eq!(chart.edges.iter().filter(|e| e.to == "Join").count(), 2);
        assert!(chart.edges.iter().any(|e| e.from == "Release"
            && e.to == "cherry-Release-7"
            && e.end_marker.as_deref() == Some("arrow")));
    }
}

#[test]
fn rejects_unknown_headers_instead_of_silently_rendering_lr() {
    for invalid in [
        "gitGraph RL:",
        "gitGraph Tb:",
        "gitGraph TB",
        "gitGraph TB: TB:",
    ] {
        assert!(
            parse(&format!("{invalid}\ncommit id:\"A\"")).is_err(),
            "{invalid}"
        );
    }
}
