mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::{Bounds, EdgeStyle, NodeShape}};
use xmermaid_parser::parse;

fn overlaps(a: Bounds,b: Bounds) -> bool {
    a.x<b.x+b.width-0.1 && a.x+a.width>b.x+0.1 && a.y<b.y+b.height-0.1 && a.y+a.height>b.y+0.1
}
fn contains(a: Bounds,b: Bounds) -> bool {
    b.x>=a.x && b.y>=a.y && b.x+b.width<=a.x+a.width && b.y+b.height<=a.y+a.height
}

#[test]
fn usecase_boundaries_enclose_only_their_declared_members() {
    let source="usecase-beta\ndirection LR\nactor Visitor\nactor Staff\nsystemBoundary Entry\n Visit(\"Check in\")\n Confirm(\"Confirm booking\")\nend\nsystemBoundary Service\n Review(\"Review booking\")\nend\nVisitor --> Visit\nVisit ..> : include Confirm\nVisitor --> Review\nStaff --> Review";
    let ast=parse(source).unwrap();
    let result=compute_layout(&ast,&config_for_ast(&ast));
    assert_eq!(result.subgraph_boxes.len(),2);
    let node=|id:&str| result.nodes.iter().find(|n|n.id==id).unwrap();
    let first=result.subgraph_boxes.iter().find(|b|b.id=="Entry").unwrap().bounds;
    let second=result.subgraph_boxes.iter().find(|b|b.id=="Service").unwrap().bounds;
    assert!(contains(first,node("Visit").bounds) && contains(first,node("Confirm").bounds));
    assert!(contains(second,node("Review").bounds));
    assert!(!overlaps(first,second));
    for actor in ["Visitor","Staff"] {
        assert!(!overlaps(first,node(actor).bounds) && !overlaps(second,node(actor).bounds));
        assert_eq!(node(actor).shape,NodeShape::UsecaseActor);
    }
    assert_eq!(node("Confirm").shape,NodeShape::UsecaseEllipse);
    let include=result.edges.iter().find(|e|e.label.as_deref()==Some("«include»")).unwrap();
    assert_eq!((include.from.as_str(),include.to.as_str()),("Visit","Confirm"));
    assert_eq!(include.style,EdgeStyle::Dotted);
    assert_eq!(include.end_marker.as_deref(),Some("usecase_open"));
}

#[test]
fn usecase_layout_does_not_flip_reversed_solid_edges() {
    for (dir,d) in [("LR",0),("RL",1),("TB",2),("BT",3)] {
        let ast=parse(&format!("usecase-beta\ndirection {dir}\nactor Visitor\nStart\nStart <-- Visitor")).unwrap();
        let result=compute_layout(&ast,&config_for_ast(&ast));
        assert_eq!(result.edges.len(),1);
        let edge=&result.edges[0];
        assert_eq!((edge.from.as_str(),edge.to.as_str()),("Visitor","Start"));
        let source=result.nodes.iter().find(|n|n.id=="Visitor").unwrap().center;
        let target=result.nodes.iter().find(|n|n.id=="Start").unwrap().center;
        let movement=[target.x-source.x,source.x-target.x,target.y-source.y,source.y-target.y][d];
        assert!(movement>10.0);
    }
}
