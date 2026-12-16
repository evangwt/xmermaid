mod common;
use common::config_for_ast;
use xmermaid_layout::{compute_layout, Bounds, LayoutResult, Point};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    let ast = parse(source).unwrap_or_else(|e| panic!("{e}: {source}"));
    compute_layout(&ast, &config_for_ast(&ast))
}
fn center(l: &LayoutResult, id: &str) -> Point {
    l.nodes
        .iter()
        .find(|n| n.id == id && !n.hidden)
        .unwrap()
        .center
}
fn box_of(l: &LayoutResult, id: &str) -> Bounds {
    l.nodes
        .iter()
        .find(|n| n.id == id && !n.hidden)
        .unwrap()
        .bounds
}
fn scope_box(l: &LayoutResult, id: &str) -> Bounds {
    l.subgraph_boxes.iter().find(|g| g.id == id).unwrap().bounds
}
fn encloses(outer: Bounds, inner: Bounds) -> bool {
    outer.left() < inner.left()
        && outer.right() > inner.right()
        && outer.top() < inner.top()
        && outer.bottom() > inner.bottom()
}
fn axis(a: Point, b: Point, dir: &str) -> bool {
    match dir {
        "TB" | "TD" => (a.x - b.x).abs() < 1e-6 && b.y - a.y > 25.0,
        "BT" => (a.x - b.x).abs() < 1e-6 && a.y - b.y > 25.0,
        "LR" => (a.y - b.y).abs() < 1e-6 && b.x - a.x > 25.0,
        "RL" => (a.y - b.y).abs() < 1e-6 && a.x - b.x > 25.0,
        _ => false,
    }
}
#[test]
fn link_to_a_frame_keeps_its_own_direction_and_link_to_its_member_inherits_the_outer_direction() {
    let l=layout("flowchart LR\nsubgraph R[同标题]\n direction TB\nA[上] -->|内边| B[下]\nend\nsubgraph Q[同标题]\n direction TB\nC[左] --> D[右]\nend\nS[外部] -->|框端口| R\nS -->|成员端口| C");
    assert!(axis(center(&l, "A"), center(&l, "B"), "TB"));
    assert!(axis(center(&l, "C"), center(&l, "D"), "LR"));
    let r = scope_box(&l, "R");
    assert!(
        box_of(&l, "S").right() < r.left()
            && encloses(r, box_of(&l, "A"))
            && encloses(r, box_of(&l, "B"))
    );
    assert!(!encloses(r, box_of(&l, "S")) && !encloses(r, box_of(&l, "C")));
    let e = l
        .edges
        .iter()
        .find(|e| e.from == "S" && e.to == "R")
        .unwrap();
    assert!((e.target_boundary.unwrap().x - r.left()).abs() < 1e-6);
    let i = l
        .edges
        .iter()
        .find(|e| e.from == "A" && e.to == "B")
        .unwrap();
    assert!((i.target_boundary.unwrap().y - box_of(&l, "B").top()).abs() < 1e-6);
    assert_eq!(i.label.as_ref().unwrap().as_str(), "内边");
    assert_eq!(l.edges.len(), 4);
    assert!(l
        .subgraph_boxes
        .iter()
        .find(|b| b.id == "R")
        .unwrap()
        .unapplied_direction
        .is_none());
    let q = serde_json::to_value(l.subgraph_boxes.iter().find(|b| b.id == "Q").unwrap()).unwrap();
    assert_eq!(q["member_direction_inherited"], "TB");
}
#[test]
fn each_flat_group_direction_controls_real_geometry_under_both_horizontal_outer_axes() {
    for outer in ["LR", "RL"] {
        for inside in ["TB", "TD", "BT", "LR", "RL"] {
            let source=format!("flowchart {outer}\nS --> GROUP --> T\nsubgraph GROUP[审核]\ndirection {inside}\nA[始] <--> B[中]\nB ----> C[终]\nend");
            let l = layout(&source);
            assert!(
                axis(center(&l, "A"), center(&l, "B"), inside),
                "{outer} {inside} A→B"
            );
            assert!(
                axis(center(&l, "B"), center(&l, "C"), inside),
                "{outer} {inside} B→C"
            );
            let g = scope_box(&l, "GROUP");
            assert!(["A", "B", "C"].iter().all(|id| encloses(g, box_of(&l, id))));
            let (first, last) = if outer == "LR" {
                (box_of(&l, "S"), box_of(&l, "T"))
            } else {
                (box_of(&l, "T"), box_of(&l, "S"))
            };
            assert!(first.right() < g.left() && g.right() < last.left());
            assert_eq!(l.edges.len(), 4);
            let special = l
                .edges
                .iter()
                .find(|e| e.from == "A" && e.to == "B")
                .unwrap();
            assert!(special.start_marker.is_some() && special.end_marker.is_some());
        }
    }
}
#[test]
fn a_diamond_dag_preserves_its_join_and_plain_group_has_no_synthetic_edges() {
    let l=layout("flowchart LR\nS --> R --> T\nsubgraph R[审核]\ndirection BT\nA{待核?} --> B[复核一]\nA --> C[复核二] --> D[完成]\nB --> D\nend");
    assert!(center(&l, "A").y > center(&l, "B").y && center(&l, "A").y > center(&l, "C").y);
    assert!(center(&l, "D").y < center(&l, "B").y && center(&l, "D").y < center(&l, "C").y);
    assert_eq!(
        l.edges
            .iter()
            .map(|e| (e.from.as_str(), e.to.as_str()))
            .collect::<Vec<_>>(),
        [
            ("S", "R"),
            ("R", "T"),
            ("A", "B"),
            ("A", "C"),
            ("C", "D"),
            ("B", "D")
        ]
    );
}
#[test]
fn ambiguous_scopes_nested_groups_and_cycles_do_not_claim_that_local_direction_was_applied() {
    for source in [
        "flowchart LR\nS --> R\nsubgraph R[审核]\ndirection TB\nA --> B\nB --> A\nend",
        "flowchart LR\nS --> R\nsubgraph R[审核]\ndirection TB\nsubgraph CHILD[子]\nA --> B\nend\nend",
        "flowchart LR\nS --> R\nsubgraph R[审核]\ndirection TB\nA --> B\nend\nsubgraph Q[复用成员]\nA --> C\nend",
        "flowchart LR\nS --> R\nsubgraph R[审核]\ndirection TB\nA --> B\nend\nsubgraph R[重复ID]\nC --> D\nend",
        "flowchart TB\nS --> R\nsubgraph R[审核]\ndirection LR\nA --> B\nend",
    ] {
        let l=layout(source);
        assert!(l.subgraph_boxes.iter().find(|g|g.id=="R").unwrap().unapplied_direction.is_some(),"{source}");
    }
}
