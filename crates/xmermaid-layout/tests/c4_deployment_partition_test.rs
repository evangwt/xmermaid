use std::collections::BTreeMap;
use xmermaid_layout::{compute_layout, Bounds, LayoutConfig};
use xmermaid_parser::parse;

fn overlap(a: &Bounds, b: &Bounds) -> f64 {
    ((a.x + a.width).min(b.x + b.width) - a.x.max(b.x)).max(0.0)
        * ((a.y + a.height).min(b.y + b.height) - a.y.max(b.y)).max(0.0)
}

#[test]
fn frozen_deployment_boundaries_never_claim_unrelated_nodes_or_cross_sibling_scopes() {
    let source=include_str!("fixtures/c4-deployment-mermaid1241.mmd");
    let r=compute_layout(&parse(source.trim()).unwrap(), &LayoutConfig::default());
    let s=r.subgraph_boxes.iter().map(|b|(b.id.as_str(), &b.bounds)).collect::<BTreeMap<_,_>>();
    assert_eq!(s.len(),12);
    assert_eq!(r.nodes.len(),6);
    assert_eq!(r.edges.iter().map(|e|(e.from.as_str(), e.to.as_str())).collect::<Vec<_>>(),[
       ("mobile","api"), ("spa","api"), ("web","spa"), ("api","db"), ("api","db2"), ("db","db2"),
    ]);
    let ownership: &[(&str,&[&str])] = &[
       ("mob",&["mobile"]), ("comp",&["spa"]), ("browser",&["spa"]), ("plc",&["api","web","db","db2"]),
       ("dn",&["api"]), ("apache",&["api"]), ("bb2",&["web"]), ("apache2",&["web"]),
       ("bigbankdb01",&["db"]), ("oracle",&["db"]), ("bigbankdb02",&["db2"]), ("oracle2",&["db2"]),
    ];
    for (id, members) in ownership {
       for n in &r.nodes {
         let box_=s[id];
         if members.contains(&n.id.as_str()) {
             assert!(n.bounds.x>box_.x && n.bounds.y>box_.y
                 && n.bounds.x+n.bounds.width<box_.x+box_.width
                 && n.bounds.y+n.bounds.height<box_.y+box_.height, "owner bounds: {id}, {}",n.id);
         } else {
             assert_eq!(overlap(box_, &n.bounds),0.0,"unrelated node: {id}, {}",n.id);
         }
       }
    }
    for row in [&["mob","comp","plc"][..], &["dn","bb2","bigbankdb01","bigbankdb02"][..]] {
       for (i,a) in row.iter().enumerate() { for b in &row[i+1..] {
          assert_eq!(overlap(s[a],s[b]),0.0,"sibling scopes: {a}, {b}");
       }}
    }
}
