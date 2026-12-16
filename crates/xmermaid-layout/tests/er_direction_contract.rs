mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::EdgeStyle};
use xmermaid_parser::parse;

const BODY: &str = "DEPOT ||--o{ CART : stores\nCART }|..|| PANEL : assigned to";

#[test]
fn er_explicit_direction_controls_layout_without_swapping_relationship_ends() {
    for dir in ["LR", "RL", "TB", "BT"] {
        let ast = parse(&format!("erDiagram\ndirection {dir}\n{BODY}")).unwrap();
        let layout = compute_layout(&ast, &config_for_ast(&ast));
        let center = |id: &str| layout.nodes.iter().find(|n| n.id == id).unwrap().center;

        for (from, to) in [("DEPOT", "CART"), ("CART", "PANEL")] {
            let (a, b) = (center(from), center(to));
            let (forward, cross) = match dir {
                "LR" => (b.x-a.x, b.y-a.y),
                "RL" => (a.x-b.x, b.y-a.y),
                "TB" => (b.y-a.y, b.x-a.x),
                "BT" => (a.y-b.y, b.x-a.x),
                _ => unreachable!(),
            };
            assert!(forward > 40.0 && forward > cross.abs(), "{dir}: {from} → {to}");
        }

        let stores = &layout.edges[0];
        assert_eq!((stores.from.as_str(), stores.to.as_str()), ("DEPOT", "CART"));
        assert_eq!(stores.start_marker.as_deref(), Some("crow_one"));
        assert_eq!(stores.end_marker.as_deref(), Some("crow_many"));
        assert_eq!(stores.label.as_deref(), Some("stores"));
        let assigned = &layout.edges[1];
        assert_eq!((assigned.from.as_str(), assigned.to.as_str()), ("CART", "PANEL"));
        assert_eq!(assigned.start_marker.as_deref(), Some("crow_one_or_more"));
        assert_eq!(assigned.end_marker.as_deref(), Some("crow_one"));
        assert_eq!(assigned.style, EdgeStyle::Dotted);
    }
}

#[test]
fn er_keeps_default_orientation_and_rejects_unknown_direction() {
    let plain = parse(&format!("erDiagram\n{BODY}")).unwrap();
    let layout = compute_layout(&plain, &config_for_ast(&plain));
    let depot = layout.nodes.iter().find(|n| n.id == "DEPOT").unwrap();
    let cart = layout.nodes.iter().find(|n| n.id == "CART").unwrap();
    assert!(depot.center.x < cart.center.x);
    assert!(parse(&format!("erDiagram\ndirection diagonal\n{BODY}")).is_err());
}

#[test]
fn er_direction_inline_comment_is_not_an_alias_connector() {
    let chart = parse(&format!("erDiagram\ndirection TB %% go from top to bottom -- without changing ends\n{BODY}")).unwrap();
    let layout = compute_layout(&chart, &config_for_ast(&chart));
    let a = layout.nodes.iter().find(|n| n.id == "DEPOT").unwrap().center;
    let b = layout.nodes.iter().find(|n| n.id == "CART").unwrap().center;
    assert!(a.y < b.y);
}
