mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, Bounds, LayoutEdge, LayoutResult};
use xmermaid_parser::parse;

const OFFICIAL: &str = "flowchart LR
  subgraph TOP
    direction TB
    subgraph B1
        direction RL
        i1 -->f1
    end
    subgraph B2
        direction BT
        i2 -->f2
    end
  end
  A --> TOP --> B
  B1 --> B2";

const REVERSED: &str = "flowchart RL
Entry[申请] --> TOP --> End[结束]
subgraph TOP[双层审批]
direction BT
 subgraph B1[同标题]
 direction LR
 X[材料] -->|交卷| Y[登记]
 end
 subgraph B2[同标题]
 direction TB
 Z[核验] --> W[反馈] --> V[结案]
 end
 B1 -->|进入复核和确认| B2
end";

fn layout(source: &str) -> LayoutResult {
    let ast = parse(source).unwrap_or_else(|e| panic!("{e}: {source}"));
    compute_layout(&ast, &config_for_ast(&ast))
}
fn frame(l: &LayoutResult, id: &str) -> Bounds {
    l.subgraph_boxes.iter().find(|f| f.id == id).unwrap().bounds
}
fn node(l: &LayoutResult, id: &str) -> Bounds {
    l.nodes
        .iter()
        .find(|n| n.id == id && !n.hidden)
        .unwrap()
        .bounds
}
fn edge<'a>(l: &'a LayoutResult, from: &str, to: &str) -> &'a LayoutEdge {
    l.edges
        .iter()
        .find(|e| e.from == from && e.to == to)
        .unwrap()
}
fn encloses(outer: Bounds, inner: Bounds) -> bool {
    outer.left() < inner.left()
        && outer.top() < inner.top()
        && outer.right() > inner.right()
        && outer.bottom() > inner.bottom()
}
fn approximately_equal(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn official_nested_frames_obey_parent_and_each_leaf_axes_without_changing_relations() {
    let l = layout(OFFICIAL);
    let top = frame(&l, "TOP");
    let b1 = frame(&l, "B1");
    let b2 = frame(&l, "B2");
    assert!(encloses(top, b1) && encloses(top, b2));
    assert!(node(&l, "A").right() < top.left() && top.right() < node(&l, "B").left());
    let i1 = node(&l, "i1");
    let f1 = node(&l, "f1");
    let i2 = node(&l, "i2");
    let f2 = node(&l, "f2");
    assert!(
        approximately_equal(i1.center().y, f1.center().y) && i1.left() > f1.right(),
        "B1 must run right→left: {i1:?} → {f1:?}"
    );
    assert!(
        approximately_equal(i2.center().x, f2.center().x) && i2.top() > f2.bottom(),
        "B2 must run bottom→top: {i2:?} → {f2:?}"
    );
    assert!(approximately_equal(b1.center().x, b2.center().x) && b1.bottom() < b2.top());
    assert!(encloses(b1, i1) && encloses(b1, f1) && encloses(b2, i2) && encloses(b2, f2));
    assert!(approximately_equal(
        edge(&l, "B1", "B2").source_boundary.unwrap().y,
        b1.bottom()
    ));
    assert!(approximately_equal(
        edge(&l, "B1", "B2").target_boundary.unwrap().y,
        b2.top()
    ));
    assert!(approximately_equal(
        edge(&l, "i1", "f1").target_boundary.unwrap().x,
        f1.right()
    ));
    assert!(approximately_equal(
        edge(&l, "i2", "f2").target_boundary.unwrap().y,
        f2.bottom()
    ));
    assert!(approximately_equal(
        edge(&l, "A", "TOP").target_boundary.unwrap().x,
        top.left()
    ));
    assert!(approximately_equal(
        edge(&l, "TOP", "B").source_boundary.unwrap().x,
        top.right()
    ));
    assert_eq!(l.nodes.iter().filter(|n| !n.hidden).count(), 6);
    assert_eq!(l.edges.len(), 5);
    assert!(l
        .subgraph_boxes
        .iter()
        .all(|b| b.unapplied_direction.is_none()));
}

#[test]
fn reversed_parent_with_same_child_titles_uses_the_frame_gap_for_its_edge_label() {
    let l = layout(REVERSED);
    let top = frame(&l, "TOP");
    let first = frame(&l, "B1");
    let second = frame(&l, "B2");
    assert!(node(&l, "End").right() < top.left() && top.right() < node(&l, "Entry").left());
    assert!(encloses(top, first) && encloses(top, second));
    assert!(
        first.top() > second.bottom() && approximately_equal(first.center().x, second.center().x)
    );
    assert!(node(&l, "X").right() < node(&l, "Y").left());
    assert!(
        node(&l, "Z").bottom() < node(&l, "W").top()
            && node(&l, "W").bottom() < node(&l, "V").top()
    );
    let e = edge(&l, "B1", "B2");
    assert_eq!(e.label.as_ref().unwrap().as_str(), "进入复核和确认");
    let anchor = e.label_anchor.unwrap();
    assert!(
        second.bottom() + 8. < anchor.y && anchor.y < first.top() - 8.,
        "{anchor:?}, {first:?}, {second:?}"
    );
    assert_eq!(l.edges.len(), 6);
    assert!(l
        .subgraph_boxes
        .iter()
        .all(|b| b.unapplied_direction.is_none()));
}

#[test]
fn nested_cycles_and_cross_frame_members_do_not_claim_applied_or_redirect_edges() {
    for suffix in ["\nB2 --> B1", "\nA --> i1", "\ni1 --> i2", "\nA --> B2"] {
        let l = layout(&(OFFICIAL.to_owned() + suffix));
        assert!(
            l.subgraph_boxes
                .iter()
                .any(|b| b.id == "TOP" && b.unapplied_direction.is_some()),
            "{suffix}"
        );
        let mut endpoints = suffix.trim().split(" --> ");
        assert!(
            edge(&l, endpoints.next().unwrap(), endpoints.next().unwrap())
                .source_boundary
                .is_some(),
            "{suffix}"
        );
        assert_eq!(l.edges.len(), 6);
    }
}
