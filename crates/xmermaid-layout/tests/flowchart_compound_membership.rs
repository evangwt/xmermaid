mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::{Bounds, Point}};
use xmermaid_parser::parse;

fn area(a: Bounds, b: Bounds) -> f64 {
    (a.right().min(b.right()) - a.left().max(b.left())).max(0.0)
        * (a.bottom().min(b.bottom()) - a.top().max(b.top())).max(0.0)
}

fn contains(b: Bounds, p: Point) -> bool {
    p.x >= b.left() && p.x <= b.right() && p.y >= b.top() && p.y <= b.bottom()
}

fn verify(source: &str, groups: &[(&str, &[&str])], siblings: &[(&str, &str)]) {
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    assert!(layout.dimensions.width.is_finite() && layout.dimensions.height.is_finite());
    let mut errors = Vec::new();
    for (id, members) in groups {
        let frame = layout.subgraph_boxes.iter().find(|f| &f.id == id).unwrap().bounds;
        for n in layout.nodes.iter().filter(|n| !n.hidden) {
            if members.contains(&n.id.as_str()) {
                assert!(contains(frame, Point { x: n.bounds.left(), y: n.bounds.top() }));
                assert!(contains(frame, Point { x: n.bounds.right(), y: n.bounds.bottom() }));
            } else if area(frame, n.bounds) > 1e-6 {
                errors.push(format!("{id} visually encloses unrelated {} (intersection {:.2})", n.id, area(frame, n.bounds)));
            }
        }
    }
    for (a, b) in siblings {
        let get = |id: &str| layout.subgraph_boxes.iter().find(|f| f.id == id).unwrap().bounds;
        if area(get(a), get(b)) > 1e-6 { errors.push(format!("sibling frames {a}/{b} overlap")); }
    }
    assert!(errors.is_empty(), "{source}\n{}", errors.join("\n"));
}

#[test]
fn official_client_cache_and_service_gateway_cannot_appear_in_each_others_frame() {
    for direction in ["LR", "RL", "TD", "BT"] {
        let source = format!("flowchart {direction}\nsubgraph Client\nUI[Web app]\nCache[(Local cache)]\nend\nsubgraph Services\nAPI[API gateway]\nAuth[Auth service]\nOrders[Order service]\nend\nsubgraph Storage\nDB[(Orders DB)]\nend\nUI --> API\nUI --> Cache\nAPI --> Auth\nAPI --> Orders\nOrders --> DB\nAuth -. token .-> UI");
        verify(&source, &[("Client", &["UI","Cache"]),("Services",&["API","Auth","Orders"]),("Storage",&["DB"])],
            &[("Client","Services"),("Client","Storage"),("Services","Storage")]);
    }
}

#[test]
fn nested_siblings_and_external_actions_remain_separate_with_group_endpoints() {
    for direction in ["LR", "RL", "TD", "BT"] {
        let source = format!("flowchart {direction}\nsubgraph TOP\n  subgraph B1\n    i1 --> f1\n  end\n  subgraph B2\n    i2 --> f2\n  end\nend\nA --> TOP --> B\nB1 --> B2");
        verify(&source, &[("TOP", &["i1","f1","i2","f2"]),("B1",&["i1","f1"]),("B2",&["i2","f2"])], &[("B1","B2")]);
        let ast = parse(&source).unwrap();
        let layout = compute_layout(&ast, &config_for_ast(&ast));
        for (from,to) in [("A","TOP"),("TOP","B"),("B1","B2")] {
            let e=layout.edges.iter().find(|e| e.from==from && e.to==to).unwrap();
            assert!(e.source_boundary.is_some() && e.target_boundary.is_some());
        }
    }
}

#[test]
fn rectangular_and_paper_outsiders_stay_out_of_review_group() {
    for [doc,docs,lined,tag] in [["rect";4],["doc","docs","lin-doc","tag-doc"]] {
        let source = format!("flowchart LR\nsubgraph R[复核资料]\nA@{{ shape: {doc}, label: \"表单初稿\" }}\nX@{{ shape: {docs}, label: \"同批次复审资料<br/>逻辑变更及原始记录\" }}\nC@{{ shape: {lined}, label: \"校验记录\" }}\nA -->|提交| X\nC -->|结果| X\nend\nS[归档入口] --> A\nS --> C\nX ---> F@{{ shape: {tag}, label: \"签核版本\" }}\nF --> E[送达]\nX -->|退回| C");
        verify(&source, &[("R", &["A","X","C"])], &[]);
    }
}

#[test]
fn a_valid_uncontested_group_with_no_conflict_keeps_layout() {
    // This source separates all three ranks without needing compound repair.
    let source="flowchart LR\nS[Start] --> A[Case] --> Z[End]\nsubgraph R\nA\nend";
    verify(source, &[("R", &["A"])], &[]);
}

