use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::parse;

#[test]
fn generic_boundary_contains_distinct_horizontal_queue_shapes() {
    let source=r#"C4Context
title Queue boundary
Boundary(store, "Fulfillment", "Service Scope") {
  SystemQueue(a, "Order queue", "Pending work")
  SystemQueue_Ext(b, "External queue", "External work")
  SystemDb(db, "Order store", "Built-in database")
}
Person(c,"Visitor")
Rel(c,a,"submits")
Rel(a,b,"ships")
Rel(b,db,"archives")
"#;
    let actual=compute_layout(&parse(source).expect("documented Boundary and Queue declarations"),&LayoutConfig::default());
    let json=serde_json::to_value(actual).unwrap();
    let nodes=json["nodes"].as_array().unwrap();
    for k in ["a","b"]{
       let n=nodes.iter().find(|x|x["id"]==k).unwrap();
       assert_eq!(n["shape"],"HorizontalCylinder");
    }
    let db=nodes.iter().find(|x|x["id"]=="db").unwrap();
    assert_eq!(db["shape"],"Cylinder");
    assert_eq!(json["subgraph_boxes"][0]["id"],"store");
    assert_eq!(json["subgraph_boxes"][0]["label"],"Fulfillment · [Service Scope]");
    assert_eq!(json["edges"].as_array().unwrap().len(),3);
}

#[test]
fn frozen_context_row_and_element_style_directives_are_rendered() {
    let input=include_str!("c4-context-mermaid1241.mmd");
    let actual=compute_layout(&parse(input).expect("unmodified official context diagram"),&LayoutConfig::default());
    let nodes=&actual.nodes;
    let n=|id:&str| nodes.iter().find(|n|n.id==id).unwrap();
    assert_eq!(nodes.len(),12);
    let style=n("customerA").style.as_ref().unwrap();
    assert_eq!(style.fill.as_deref(),Some("grey"));
    assert_eq!(style.stroke.as_deref(),Some("red"));
    assert_eq!(style.color.as_deref(),Some("red"));
    assert!(n("customerA").bounds.x<n("customerB").bounds.x && n("customerB").bounds.x<n("customerC").bounds.x);
    assert_eq!(n("customerA").bounds.y,n("customerC").bounds.y);
    assert!(n("customerD").bounds.y>n("customerC").bounds.y);
    let s=|id:&str| actual.subgraph_boxes.iter().find(|s|s.id==id).unwrap();
    assert_eq!(actual.subgraph_boxes.len(),4);
    assert!(s("b2").bounds.y+s("b2").bounds.height<s("b3").bounds.y);
    assert_eq!(actual.edges.iter().map(|e| (e.from.as_str(),e.to.as_str())).collect::<Vec<_>>(),
      vec![("customerA","SystemAA"),("SystemAA","SystemE"),("SystemAA","SystemC"),("SystemC","customerA")]);
}

#[test]
fn invalid_row_counts_and_unsupported_styles_are_never_silently_ignored() {
    let base="C4Context\nPerson(a,\"No overrides\")\n";
    for suffix in [
       "UpdateLayoutConfig($c4ShapeInRow=\"0\")",
       "UpdateLayoutConfig($c4BoundaryInRow=\"1.5\")",
       "UpdateLayoutConfig($c4ShapeInRow=\"2\",$c4ShapeInRow=\"4\")",
       "UpdateElementStyle(missing,$fontColor=\"red\")",
       "UpdateElementStyle(a,$fontColor=\"different\")",
       "UpdateElementStyle(a,$shape=\"db\")",
    ] { assert!(parse(&format!("{base}{suffix}")).is_err(),"{suffix}"); }
}
