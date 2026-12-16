mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, types::{Bounds, Point}};
use xmermaid_parser::parse;

fn polygon(b: Bounds, left: bool) -> [Point;4] {
    let Bounds {x,y,width:w,height:h}=b;
    let a=w*0.15;
    if left {
        [Point{x,y},Point{x:x+w-a,y},Point{x:x+w,y:y+h},Point{x:x+a,y:y+h}]
    } else {
        [Point{x,y},Point{x:x+w,y},Point{x:x+w-a,y:y+h},Point{x:x+a,y:y+h}]
    }
}

fn distance_segment(p: Point, a: Point, b: Point) -> f64 {
    let dx=b.x-a.x; let dy=b.y-a.y;
    let t=(((p.x-a.x)*dx+(p.y-a.y)*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0);
    (p.x-a.x-t*dx).hypot(p.y-a.y-t*dy)
}

#[test]
fn directional_outline_and_ports_are_distinct_in_all_layout_directions() {
    for dir in ["LR","RL","TB","BT"] {
        for (shape,expected,left) in [
            ("lean-l","ParallelogramLeft",true),("lean-left","ParallelogramLeft",true),("out-in","ParallelogramLeft",true),
            ("trap-t","TrapezoidTop",false),("trapezoid-top","TrapezoidTop",false),
            ("inv-trapezoid","TrapezoidTop",false),("manual","TrapezoidTop",false),
        ] {
            let source=format!("flowchart {dir}\nA --> X\nX@{{ shape: {shape}, label: \"验收\" }}\nX --> Z");
            let ast=parse(&source).unwrap_or_else(|e|panic!("{shape}: {e}"));
            let layout=compute_layout(&ast,&config_for_ast(&ast));
            let x=layout.nodes.iter().find(|n|n.id=="X").unwrap();
            assert_eq!(format!("{:?}",x.shape),expected);
            assert_eq!(x.label.as_str(),"验收");
            let vertices=polygon(x.bounds,left);
            assert_ne!(layout.edges[0].source_boundary,layout.edges[0].target_boundary);
            for point in [layout.edges[0].target_boundary.unwrap(),layout.edges[1].source_boundary.unwrap()] {
                let error=(0..4).map(|i|distance_segment(point,vertices[i],vertices[(i+1)%4])).fold(f64::INFINITY,f64::min);
                assert!(error<1e-5,"{dir} {shape}: point {point:?} not on expected contour: {error}");
            }
        }
    }
}

#[test]
fn direction_neighbors_remain_distinct_and_unknown_still_rejects() {
    let ast=parse("flowchart LR\nA@{ shape: lean-r } --> B@{ shape: trap-b }").unwrap();
    let layout=compute_layout(&ast,&config_for_ast(&ast));
    assert_eq!(format!("{:?}",layout.nodes[0].shape),"Parallelogram");
    assert_eq!(format!("{:?}",layout.nodes[1].shape),"Trapezoid");
    for unsupported in ["lean-letter","trap-topper","oddish"] {
        assert!(parse(&format!("flowchart LR\nA@{{ shape: {unsupported} }}")).unwrap_err().to_string().contains("Unsupported expanded shape name"));
    }
}
