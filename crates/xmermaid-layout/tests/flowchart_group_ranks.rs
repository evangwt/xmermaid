mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, Bounds, LayoutResult};
use xmermaid_parser::parse;

fn layout(source: &str) -> LayoutResult {
    let ast = parse(source).unwrap();
    compute_layout(&ast, &config_for_ast(&ast))
}

fn frame(graph: &LayoutResult, id: &str) -> Bounds {
    graph
        .subgraph_boxes
        .iter()
        .find(|g| g.id == id)
        .unwrap()
        .bounds
}

fn node(graph: &LayoutResult, id: &str) -> Bounds {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id && !n.hidden)
        .unwrap()
        .bounds
}

fn follows(dir: &str, earlier: Bounds, later: Bounds) -> bool {
    if dir == "LR" {
        earlier.right() + 12.0 <= later.left()
    } else {
        later.right() + 12.0 <= earlier.left()
    }
}

fn close_port(dir: &str, graph: &LayoutResult, from: &str, to: &str, a: Bounds, b: Bounds) {
    let edge = graph
        .edges
        .iter()
        .find(|e| e.from == from && e.to == to)
        .unwrap();
    let (exit, entry) = if dir == "LR" {
        (a.right(), b.left())
    } else {
        (a.left(), b.right())
    };
    let p = edge.source_boundary.unwrap();
    let q = edge.target_boundary.unwrap();
    assert!(
        (exit - p.x).abs() < 1e-6 && (entry - q.x).abs() < 1e-6,
        "{dir} {from}->{to}: {p:?}, {q:?}, wanted x {exit}/{entry}"
    );
    assert!(
        (a.top() + 1.0..=a.bottom() - 1.0).contains(&p.y)
            && (b.top() + 1.0..=b.bottom() - 1.0).contains(&q.y)
    );
}

#[test]
fn when_a_group_is_the_endpoint_of_lr_and_rl_the_nodes_flank_the_actual_frame() {
    for dir in ["LR", "RL"] {
        for declared_first in [true, false] {
            let members = "subgraph REVIEW[审查步骤]\n A[检查] --> B[复核]\nend";
            let outside = "S[来件] -->|开始审核| REVIEW -->|确认归档| T[完成]";
            let statements = if declared_first {
                format!("{members}\n{outside}")
            } else {
                format!("{outside}\n{members}")
            };
            let graph = layout(&format!("flowchart {dir}\n{statements}"));
            let (s, r, t) = (
                node(&graph, "S"),
                frame(&graph, "REVIEW"),
                node(&graph, "T"),
            );
            assert!(
                follows(dir, s, r) && follows(dir, r, t),
                "{dir} {declared_first}: {s:?}, {r:?}, {t:?}"
            );
            close_port(dir, &graph, "S", "REVIEW", s, r);
            close_port(dir, &graph, "REVIEW", "T", r, t);
            assert_eq!(graph.edges.len(), 3);
            assert_eq!(
                graph
                    .nodes
                    .iter()
                    .filter(|n| n.hidden)
                    .map(|n| n.id.as_str())
                    .collect::<Vec<_>>(),
                ["REVIEW"]
            );
            assert_eq!(graph.subgraph_boxes[0].member_ids, ["A", "B"]);
        }
    }
}

#[test]
fn two_root_groups_follow_axis_order_with_a_nested_child_and_equal_titles() {
    for dir in ["LR", "RL"] {
        let graph = layout(&format!("flowchart {dir}\nS --> OUT --> NEXT --> T\nsubgraph OUT[同标题]\nsubgraph CHILD[内层]\nA --> B\nend\nend\nsubgraph NEXT[同标题]\nC --> D\nend"));
        let (s, a, b, t) = (
            node(&graph, "S"),
            frame(&graph, "OUT"),
            frame(&graph, "NEXT"),
            node(&graph, "T"),
        );
        assert!(
            follows(dir, s, a) && follows(dir, a, b) && follows(dir, b, t),
            "{dir}: {s:?}, {a:?}, {b:?}, {t:?}"
        );
        close_port(dir, &graph, "OUT", "NEXT", a, b);
        assert_eq!(
            graph
                .edges
                .iter()
                .map(|e| (e.from.as_str(), e.to.as_str()))
                .collect::<Vec<_>>(),
            [
                ("S", "OUT"),
                ("OUT", "NEXT"),
                ("NEXT", "T"),
                ("A", "B"),
                ("C", "D")
            ]
        );
        assert_eq!(graph.nodes.iter().filter(|n| n.hidden).count(), 2);
        assert_eq!(graph.subgraph_boxes.len(), 3);
        assert_eq!(
            graph
                .subgraph_boxes
                .iter()
                .find(|f| f.id == "OUT")
                .unwrap()
                .member_ids,
            ["A", "B"]
        );
    }
}

#[test]
fn a_long_label_has_space_between_the_node_and_the_frame() {
    let label = "这条横向连线说明组边界之前的审核条件";
    for dir in ["LR", "RL"] {
        let graph=layout(&format!("flowchart {dir}\nS -->|{label}| REVIEW --> T\nsubgraph REVIEW[审查]\nA --> B --> C\nend"));
        let s = node(&graph, "S");
        let r = frame(&graph, "REVIEW");
        let (left, right) = if dir == "LR" {
            (s.right(), r.left())
        } else {
            (r.right(), s.left())
        };
        assert!(
            right - left > 200.0,
            "{dir}: label gap only {}",
            right - left
        );
        let q = graph
            .edges
            .iter()
            .find(|e| e.from == "S" && e.to == "REVIEW")
            .unwrap()
            .label_anchor
            .unwrap();
        assert!(
            (left + 90.0..=right - 90.0).contains(&q.x),
            "{dir}: label center {} outside corridor {left}..{right}",
            q.x
        );
    }
}

#[test]
fn no_new_priority_for_cyclic_or_ambiguous_groups_or_vertical_layout() {
    // Outer loop is real; it cannot imply both sides of the frame at once.
    for source in [
        "flowchart LR\nS --> R --> S\nsubgraph R[审查]\nA --> B\nend",
        "flowchart LR\nS --> R --> T\nT --> S\nsubgraph R[审查]\nA --> B\nend",
        "flowchart LR\nS --> R --> T\nsubgraph R[审查]\nA --> B\nend\nsubgraph R[重复ID]\nC --> D\nend",
        "flowchart LR\nS --> R --> T\nsubgraph R[审查]\nA --> B\nend\nsubgraph C[重用成员]\nA --> D\nend",
    ] {
        let graph=layout(source);
        assert!(!follows("LR",node(&graph,"S"),frame(&graph,"R")),"unsafe constraint moved S for {source}");
    }
    for dir in ["TB", "BT"] {
        let graph = layout(&format!(
            "flowchart {dir}\nS --> R --> T\nsubgraph R[审查]\nA --> B\nend"
        ));
        assert!(
            (node(&graph, "S").y - node(&graph, "T").y).abs() < 1e-6,
            "{dir} alignment changed"
        );
    }
}
